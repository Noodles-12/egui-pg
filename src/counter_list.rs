use eframe::egui::{Frame, Ui};
use crate::counter::Counter;

pub struct CounterList {
    counters: Vec<Counter>,
}

impl CounterList {
    pub fn new() -> Self {
        Self {
            counters: vec![Counter::new()],
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
    Frame::group(ui.style())
        .show(|ui: &mut Ui| {
            ui.heading("Counters");

            for (i, counter) in self.counters.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("Counter {}", i + 1));
                    counter.ui(ui);
                });
            }

            ui.separator();

            if ui.button("Add counter").clicked() {
                self.counters.push(Counter::new());
            }
        });
}
}
