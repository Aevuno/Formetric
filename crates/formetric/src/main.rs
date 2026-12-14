//! Point d'entrée de l'application de bureau Formetric.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod icons;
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
            .with_icon(std::sync::Arc::new(app_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "Formetric",
        options,
        Box::new(|cc| Ok(Box::new(app::AnalyzerApp::new(cc)))),
    )
}

/// Icône de fenêtre générée par rasterisation (aucun asset externe).
fn app_icon() -> egui::IconData {
    const S: usize = 64;
    let mut rgba = vec![0u8; S * S * 4];
    let in_quad = |x: f32, y: f32, q: &[(f32, f32); 4]| {
        let mut sign = 0.0;
        for i in 0..4 {
            let (ax, ay) = q[i];
            let (bx, by) = q[(i + 1) % 4];
            let c = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
            if c.abs() < 1e-6 {
                continue;
            }
            if sign == 0.0 {
                sign = c.signum();
            } else if c.signum() != sign {
                return false;
            }
        }
        true
    };
    let top = [(32.0, 8.0), (54.0, 20.0), (32.0, 32.0), (10.0, 20.0)];
    let left = [(10.0, 20.0), (32.0, 32.0), (32.0, 56.0), (10.0, 44.0)];
    let right = [(32.0, 32.0), (54.0, 20.0), (54.0, 44.0), (32.0, 56.0)];
    for py in 0..S {
        for px in 0..S {
            let x = px as f32 + 0.5;
            let y = py as f32 + 0.5;
            // fond : carré arrondi sombre
            let r = 14.0f32;
            let cx = x.clamp(r, S as f32 - r);
            let cy = y.clamp(r, S as f32 - r);
            let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            let inside_bg = x >= 0.0
                && x <= S as f32
                && y >= 0.0
                && y <= S as f32
                && (d <= r || (x >= r && x <= S as f32 - r) || (y >= r && y <= S as f32 - r));
            let mut col = [0u8; 4];
            if inside_bg {
                col = [14, 18, 28, 255];
            }
            if in_quad(x, y, &left) {
                col = [24, 140, 128, 255];
            }
            if in_quad(x, y, &right) {
                col = [70, 110, 220, 255];
            }
            if in_quad(x, y, &top) {
                col = [47, 214, 195, 255];
            }
            let o = (py * S + px) * 4;
            rgba[o..o + 4].copy_from_slice(&col);
        }
    }
    egui::IconData {
        rgba,
        width: S as u32,
        height: S as u32,
    }
}
