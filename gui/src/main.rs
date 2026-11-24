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
            ui.horizontal(|ui| {
                let response = ui.text_edit_singleline(&mut self.input);
                let enter_pressed =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if ui.button("Send").clicked() || enter_pressed {
                    response.request_focus();
                }
            });
        });
        egui::CentralPanel::default_margins().show(ui, |ui| {
            ui.heading("Voxite");
            egui::scroll_area::ScrollArea::vertical()
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for string in &self.messages {
                        ui.label(string);
                    }
                })
        });
    }
}
