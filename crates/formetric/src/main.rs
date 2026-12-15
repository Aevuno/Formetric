//! Point d'entrée de l'application de bureau Formetric.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod icons;
mod logo;
mod theme;
mod viewport;
mod views;
mod widgets;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1320.0, 860.0])
            .with_min_inner_size([980.0, 640.0])
            .with_title("Formetric")
            .with_app_id("formetric")
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: logo::rgba(64),
                width: 64,
                height: 64,
            })),
        ..Default::default()
    };
    eframe::run_native(
        "Formetric",
        options,
        Box::new(|cc| {
            let mut app = app::AnalyzerApp::new(cc);
            if let Some(path) = std::env::args_os().nth(1).map(std::path::PathBuf::from) {
                if path.is_file() {
                    app.start_import(path);
                    app.go(app::Page::Import);
                }
            }
            Ok(Box::new(app))
        }),
    )
}
