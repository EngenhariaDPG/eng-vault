#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod kaizen;
mod project;
mod ui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "EngVault — Engenharia com rastreabilidade",
        options,
        Box::new(|cc| Ok(Box::new(ui::EngVaultApp::new(cc)))),
    )
}
