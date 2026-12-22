#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([430.0, 900.0])
            .with_title("HoloStore"),
        ..Default::default()
    };
    let dir = holostore_native::desktop_data_dir();
    eframe::run_native(
        "HoloStore",
        options,
        Box::new(move |cc| Ok(Box::new(holostore_native::App::new(cc, dir.clone())))),
    )
}
