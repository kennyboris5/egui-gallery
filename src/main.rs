mod app;
mod meta;
mod views;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 920.0])
            .with_min_inner_size([1024.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native(
        "egui 组件能力",
        options,
        Box::new(|_cc| Ok(Box::<app::Gallery>::default())),
    )
}
