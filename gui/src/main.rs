use connection::Client;
use eframe::egui;
use protocol::ServerMessage;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

fn main() -> eframe::Result {
    let runtime = tokio::runtime::Runtime::new().expect("Failed to start tokio");
    let _guard = runtime.enter();

    let username = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "Guest".to_string());
    let password = std::env::args().nth(2).unwrap_or_default();

    eframe::run_native(
        "Voxite",
        eframe::NativeOptions::default(),
        Box::new(move |cc| Ok(Box::new(VoxiteApp::new(cc, username, password)))),
    )
}

struct VoxiteApp {
    messages: Vec<String>,
    input: String,
    outgoing: UnboundedSender<String>,
    incoming: UnboundedReceiver<ServerMessage>,
}

impl eframe::App for VoxiteApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        while let Ok(message) = self.incoming.try_recv() {
            self.messages.push(Self::format_message(message));
        }
        egui::Panel::bottom("input_bar").show(ui, |ui| {
            self.input_bar(ui);
        });
        egui::CentralPanel::default_margins().show(ui, |ui| {
            self.message_list(ui);
        });
    }
}

impl VoxiteApp {
    fn new(cc: &eframe::CreationContext<'_>, username: String, password: String) -> Self {
        let (outgoing_tx, mut outgoing_rx) = unbounded_channel::<String>();
        let (incoming_tx, incoming_rx) = unbounded_channel::<ServerMessage>();
        let ctx = cc.egui_ctx.clone();

        tokio::spawn(async move {
            let (mut client, mut inbox) = Client::connect("127.0.0.1:7878").await;
            client.login(&username, &password).await;

            tokio::spawn(async move {
                while let Some(message) = inbox.next_message().await {
                    if incoming_tx.send(message).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });

            while let Some(text) = outgoing_rx.recv().await {
                client.send_message(&text).await;
            }
        });

        Self {
            messages: Vec::new(),
            input: String::new(),
            outgoing: outgoing_tx,
            incoming: incoming_rx,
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
            ServerMessage::Error { message } => {
                format!("[ERROR] {message}")
            }
            ServerMessage::LoggedIn { username } => {
                format!("Logged in as {username}")
            }
        }
    }

    fn send(&mut self) {
        if !self.input.trim().is_empty() {
            let _ = self.outgoing.send(self.input.clone().trim().to_string());
            self.input.clear();
        }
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
