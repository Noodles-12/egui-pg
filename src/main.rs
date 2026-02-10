use eframe::egui;

mod counter;
use counter::Counter;

struct JoalaApp {
    counter: Counter,
}

impl Default for JoalaApp {
    fn default() -> Self {
        Self {
            counter: Counter::new(),
        }
    }
}

impl eframe::App for JoalaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            self.counter.ui(ui);
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Test Counter Joala", 
        options, 
        Box::new(|_cc| Ok(Box::new(JoalaApp::default()))),
    )
}