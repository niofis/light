use crate::prism_app::PrismApp;

mod prism_app;
mod render;
mod req_res_channel;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([200.0, 240.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Prism",
        options,
        Box::new(|cc| {
            let app = PrismApp::new(cc);

            Ok(Box::new(app))
        }),
    )
}
