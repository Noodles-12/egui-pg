use eframe::egui::Ui;

pub struct Counter {
    value: i32,
}

impl Counter {
    pub fn new() -> Self {
        Self { value: 0 }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button("-").clicked() {
                self.value -= 1;
            }

            ui.label(self.value.to_string());

            if ui.button("+").clicked() {
                self.value += 1;
            }
        });
    }
}