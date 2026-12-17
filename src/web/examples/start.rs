struct App;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        ui.label("Hello");
    }
}

#[cfg(target_arch = "wasm32")]
pub fn start() {
    eggshell_ui::web::start(
        "eggshell_canvas",
        eframe::WebOptions::default(),
        Box::new(|_| Ok(Box::new(App))),
    );
}
