#![windows_subsystem = "windows"]
// SubPicker - download, pick, sync and export subtitles in MKVToolNix track order
mod app;
mod core;
mod dialogs;
mod pages;
mod services;
mod shot;
mod theme;
mod win;

fn main() -> eframe::Result<()> {
    let start = std::env::args().nth(1);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SubPicker")
            .with_inner_size([1366.0, 846.0])
            .with_min_inner_size([1000.0, 560.0])
            .with_icon(app::load_icon())
            .with_drag_and_drop(true),
        centered: true,
        ..Default::default()
    };
    eframe::run_native("SubPicker", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, start)))))
}
