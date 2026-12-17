struct App;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        ui.label("Hello");
    }
}

#[cfg(target_arch = "wasm32")]
pub fn start(canvas: eframe::web_sys::HtmlCanvasElement) {
    use eggshell_ui::web;

    let options = eframe::WebOptions {
        should_prevent_default: Box::new(web::should_prevent_default),
        ..Default::default()
    };
    wasm_bindgen_futures::spawn_local(async move {
        let started = eframe::WebRunner::new()
            .start(
                canvas.clone(),
                options,
                Box::new(move |cc| {
                    web::install(&cc.egui_ctx, &canvas);
                    Ok(Box::new(App))
                }),
            )
            .await;
        if let Err(error) = started {
            log::error!("the app did not start: {error:?}");
        }
    });
}
