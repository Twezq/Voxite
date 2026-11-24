use eframe::egui;

fn main() -> eframe::Result {
    eframe::run_native(
        "Voxite",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(VoxiteApp::default()))),
    )
}

#[derive(Default)]
struct VoxiteApp {
    messages: Vec<String>,
    input: String,
}

impl eframe::App for VoxiteApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::bottom("input_bar").show(ui, |ui| {
            self.input_bar(ui);
        });
        egui::CentralPanel::default_margins().show(ui, |ui| {
            self.message_list(ui);
        });
    }
}

impl VoxiteApp {
    fn send(&mut self) {
        if !self.input.trim().is_empty() {
            self.messages.push(self.input.clone());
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
