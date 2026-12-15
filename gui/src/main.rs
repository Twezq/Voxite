mod model;

use connection::Client;
use eframe::egui;
use protocol::ServerMessage;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::model::{Command, Screen};

fn main() -> eframe::Result {
    let runtime = tokio::runtime::Runtime::new().expect("Failed to start tokio");
    let _guard = runtime.enter();

    eframe::run_native(
        "Voxite",
        eframe::NativeOptions::default(),
        Box::new(move |cc| Ok(Box::new(VoxiteApp::new(cc)))),
    )
}

struct VoxiteApp {
    messages: Vec<String>,
    input: String,
    outgoing: UnboundedSender<Command>,
    incoming: UnboundedReceiver<ServerMessage>,
    screen: Screen,
    username: String,
    password: String,
    login_error: Option<String>,
}

impl eframe::App for VoxiteApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        while let Ok(message) = self.incoming.try_recv() {
            match message {
                ServerMessage::LoggedIn { username } => {
                    self.screen = Screen::Chat;
                    self.login_error = None;
                    self.messages.push(format!("Logged in as {username}"));
                }
                ServerMessage::Error { message } if self.screen == Screen::Login => {
                    self.login_error = Some(message);
                }
                other => self.messages.push(Self::format_message(other)),
            }
        }
        match self.screen {
            Screen::Login => self.login_screen(ui),
            Screen::Chat => {
                egui::Panel::bottom("input_bar").show(ui, |ui| {
                    self.input_bar(ui);
                });
                egui::CentralPanel::default_margins().show(ui, |ui| {
                    self.message_list(ui);
                });
            }
        }
    }
}

impl VoxiteApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (outgoing_tx, mut outgoing_rx) = unbounded_channel::<Command>();
        let (incoming_tx, incoming_rx) = unbounded_channel::<ServerMessage>();
        let ctx = cc.egui_ctx.clone();

        tokio::spawn(async move {
            let (mut client, mut inbox) = match Client::connect("127.0.0.1:7878").await {
                Ok(pair) => pair,
                Err(_) => {
                    let _ = incoming_tx.send(ServerMessage::Error {
                        message: "Couldn't connect to the server".to_string(),
                    });
                    ctx.request_repaint();
                    return;
                }
            };

            tokio::spawn(async move {
                while let Some(message) = inbox.next_message().await {
                    if incoming_tx.send(message).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
                let _ = incoming_tx.send(ServerMessage::Error {
                    message: "Disconnected from the server".to_string(),
                });
                ctx.request_repaint();
            });

            while let Some(command) = outgoing_rx.recv().await {
                match command {
                    Command::Login { username, password } => {
                        client.login(&username, &password).await;
                    }
                    Command::Register { username, password } => {
                        client.register(&username, &password).await;
                    }
                    Command::Chat { text } => {
                        client.send_message(&text).await;
                    }
                }
            }
        });

        Self {
            messages: Vec::new(),
            input: String::new(),
            outgoing: outgoing_tx,
            incoming: incoming_rx,
            screen: Screen::Login,
            username: String::new(),
            password: String::new(),
            login_error: None,
        }
    }

    fn format_message(message: ServerMessage) -> String {
        match message {
            ServerMessage::Chat { from, text } => {
                format!("{from}: {text}")
            }
            ServerMessage::UserJoined { name } => {
                format!("{name} joined the chat")
            }
            ServerMessage::UserLeft { name } => {
                format!("{name} left the chat")
            }
            ServerMessage::LoggedIn { username } => {
                format!("Logged in as {username}")
            }
            ServerMessage::Error { message } => {
                format!("[ERROR] {message}")
            }
        }
    }

    fn send(&mut self) {
        if !self.input.trim().is_empty() {
            let _ = self.outgoing.send(Command::Chat {
                text: self.input.clone().trim().to_string(),
            });
            self.input.clear();
        }
    }

    fn login_screen(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default_margins().show(ui, |ui| {
            ui.heading("Welcome to Voxite");
            ui.label("Username");
            ui.text_edit_singleline(&mut self.username);
            ui.label("Password");
            let response = ui.add(egui::TextEdit::singleline(&mut self.password).password(true));
            if let Some(error) = &self.login_error {
                ui.colored_label(egui::Color32::RED, error);
            }

            ui.horizontal(|ui| {
                let enter_pressed =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if ui.button("Login").clicked() || enter_pressed {
                    let message = Command::Login {
                        username: self.username.trim().to_string(),
                        password: self.password.clone(),
                    };
                    let _ = self.outgoing.send(message);
                    self.password.clear();
                }
                if ui.button("Register").clicked() {
                    let message = Command::Register {
                        username: self.username.trim().to_string(),
                        password: self.password.clone(),
                    };
                    let _ = self.outgoing.send(message);
                    self.password.clear();
                }
            });
        });
    }

    fn input_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let response = ui.text_edit_singleline(&mut self.input);
            let enter_pressed =
                response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

            if ui.button("Send").clicked() || enter_pressed {
                self.send();
                response.request_focus();
            }
        });
    }

    fn message_list(&self, ui: &mut egui::Ui) {
        ui.heading("Voxite");
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for string in &self.messages {
                    ui.label(string);
                }
            });
    }
}
