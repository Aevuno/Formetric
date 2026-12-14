//! Jeu d'icônes vectorielles maison, tracées au painter egui (grille 24×24).
//! Cohérent, sans police d'icônes externe, 100 % Rust.

use eframe::egui::{self, pos2, Color32, Painter, Pos2, Rect, Rounding, Shape, Stroke};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)] // Jeu d'icônes partagé, dont certains glyphes seront utilisés par les vues optionnelles.
pub enum Icon {
    Home,
    Upload,
    Cube,
    Ruler,
    Chart,
    History,
    Settings,
    File,
    Folder,
    Check,
    X,
    Alert,
    Info,
    Trash,
    Search,
    Refresh,
    Frame,
    Grid,
    Axes,
    Rotate,
    Download,
    Play,
    Plus,
    Minus,
    Eye,
    ChevronRight,
    ArrowRight,
    Sparkle,
    Copy,
    Sun,
}

pub fn paint(p: &Painter, rect: Rect, icon: Icon, color: Color32, w: f32) {
    let s = rect.width() / 24.0;
    let pt = |x: f32, y: f32| pos2(rect.left() + x * s, rect.top() + y * s);
    let st = Stroke::new((w * s).max(1.0), color);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(
            pts.iter().map(|&(x, y)| pt(x, y)).collect(),
            st,
        ));
    };
    let circ = |x: f32, y: f32, r: f32| p.circle_stroke(pt(x, y), r * s, st);
    let dot = |x: f32, y: f32, r: f32| p.circle_filled(pt(x, y), r * s, color);
    let arc = |cx: f32, cy: f32, r: f32, a0: f32, a1: f32| {
        let n = 22;
        let pts: Vec<Pos2> = (0..=n)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f32 / n as f32;
                pt(cx + r * a.cos(), cy + r * a.sin())
            })
            .collect();
        p.add(Shape::line(pts, st));
    };
    let boxr = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_stroke(
            Rect::from_min_max(pt(x0, y0), pt(x1, y1)),
            Rounding::same(1.5 * s),
            st,
        );
    };

    match icon {
        Icon::Home => {
            line(&[(3.0, 11.0), (12.0, 4.0), (21.0, 11.0)]);
            line(&[(5.0, 10.0), (5.0, 20.0), (19.0, 20.0), (19.0, 10.0)]);
            line(&[(10.0, 20.0), (10.0, 14.0), (14.0, 14.0), (14.0, 20.0)]);
        }
        Icon::Upload => {
            line(&[(12.0, 15.0), (12.0, 4.0)]);
            line(&[(7.0, 9.0), (12.0, 4.0), (17.0, 9.0)]);
            line(&[(4.0, 15.0), (4.0, 20.0), (20.0, 20.0), (20.0, 15.0)]);
        }
        Icon::Cube => {
            line(&[
                (12.0, 2.0),
                (21.0, 7.0),
                (21.0, 17.0),
                (12.0, 22.0),
                (3.0, 17.0),
                (3.0, 7.0),
                (12.0, 2.0),
            ]);
            line(&[(12.0, 22.0), (12.0, 12.0)]);
            line(&[(3.0, 7.0), (12.0, 12.0), (21.0, 7.0)]);
        }
        Icon::Ruler => {
            line(&[
                (3.0, 16.0),
                (16.0, 3.0),
                (21.0, 8.0),
                (8.0, 21.0),
                (3.0, 16.0),
            ]);
            line(&[(7.0, 12.0), (9.0, 14.0)]);
            line(&[(10.0, 9.0), (12.0, 11.0)]);
            line(&[(13.0, 6.0), (15.0, 8.0)]);
        }
        Icon::Chart => {
            line(&[(4.0, 20.0), (20.0, 20.0)]);
            p.rect_filled(
                Rect::from_min_max(pt(6.0, 12.0), pt(9.0, 19.0)),
                Rounding::same(1.0),
                color,
            );
            p.rect_filled(
                Rect::from_min_max(pt(11.0, 7.0), pt(14.0, 19.0)),
                Rounding::same(1.0),
                color,
            );
            p.rect_filled(
                Rect::from_min_max(pt(16.0, 10.0), pt(19.0, 19.0)),
                Rounding::same(1.0),
                color,
            );
        }
        Icon::History => {
            arc(12.0, 12.0, 8.5, -2.4, 2.9);
            line(&[(4.5, 6.0), (4.2, 10.2), (8.4, 9.6)]);
            line(&[(12.0, 12.0), (12.0, 7.5)]);
            line(&[(12.0, 12.0), (15.5, 13.5)]);
        }
        Icon::Settings => {
            circ(12.0, 12.0, 3.4);
            circ(12.0, 12.0, 6.6);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                line(&[
                    (12.0 + 6.6 * a.cos(), 12.0 + 6.6 * a.sin()),
                    (12.0 + 9.2 * a.cos(), 12.0 + 9.2 * a.sin()),
                ]);
            }
        }
        Icon::File => {
            line(&[
                (6.0, 3.0),
                (14.0, 3.0),
                (19.0, 8.0),
                (19.0, 21.0),
                (6.0, 21.0),
                (6.0, 3.0),
            ]);
            line(&[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)]);
        }
        Icon::Folder => {
            line(&[
                (3.0, 6.0),
                (9.0, 6.0),
                (11.0, 9.0),
                (21.0, 9.0),
                (21.0, 19.0),
                (3.0, 19.0),
                (3.0, 6.0),
            ]);
        }
        Icon::Check => line(&[(4.0, 12.5), (10.0, 18.0), (20.0, 6.0)]),
        Icon::X => {
            line(&[(6.0, 6.0), (18.0, 18.0)]);
            line(&[(18.0, 6.0), (6.0, 18.0)]);
        }
        Icon::Alert => {
            line(&[(12.0, 3.0), (22.0, 20.0), (2.0, 20.0), (12.0, 3.0)]);
            line(&[(12.0, 9.0), (12.0, 14.0)]);
            dot(12.0, 17.0, 1.2);
        }
        Icon::Info => {
            circ(12.0, 12.0, 9.0);
            line(&[(12.0, 11.0), (12.0, 16.5)]);
            dot(12.0, 7.8, 1.2);
        }
        Icon::Trash => {
            line(&[(4.0, 7.0), (20.0, 7.0)]);
            line(&[(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)]);
            line(&[(6.0, 7.0), (7.0, 21.0), (17.0, 21.0), (18.0, 7.0)]);
            line(&[(10.0, 11.0), (10.0, 17.0)]);
            line(&[(14.0, 11.0), (14.0, 17.0)]);
        }
        Icon::Search => {
            circ(10.5, 10.5, 6.5);
            line(&[(15.5, 15.5), (21.0, 21.0)]);
        }
        Icon::Refresh => {
            arc(12.0, 12.0, 8.0, -0.6, 2.6);
            line(&[(19.4, 4.6), (18.6, 8.9), (14.4, 8.0)]);
            arc(12.0, 12.0, 8.0, 2.54, 5.7);
            line(&[(4.6, 19.4), (5.4, 15.1), (9.6, 16.0)]);
        }
        Icon::Frame => {
            line(&[(4.0, 9.0), (4.0, 4.0), (9.0, 4.0)]);
            line(&[(15.0, 4.0), (20.0, 4.0), (20.0, 9.0)]);
            line(&[(20.0, 15.0), (20.0, 20.0), (15.0, 20.0)]);
            line(&[(9.0, 20.0), (4.0, 20.0), (4.0, 15.0)]);
            dot(12.0, 12.0, 1.5);
        }
        Icon::Grid => {
            boxr(4.0, 4.0, 9.5, 9.5);
            boxr(14.5, 4.0, 20.0, 9.5);
            boxr(4.0, 14.5, 9.5, 20.0);
            boxr(14.5, 14.5, 20.0, 20.0);
        }
        Icon::Axes => {
            line(&[(6.0, 18.0), (20.0, 18.0)]);
            line(&[(17.0, 15.5), (20.0, 18.0), (17.0, 20.5)]);
            line(&[(6.0, 18.0), (6.0, 4.0)]);
            line(&[(3.5, 7.0), (6.0, 4.0), (8.5, 7.0)]);
            line(&[(6.0, 18.0), (13.0, 11.0)]);
            line(&[(13.5, 14.5), (13.0, 11.0), (9.5, 11.5)]);
        }
        Icon::Rotate => {
            arc(12.0, 12.0, 8.0, -2.2, 1.7);
            line(&[(17.5, 2.8), (17.0, 6.9), (13.0, 6.2)]);
            dot(12.0, 12.0, 1.6);
        }
        Icon::Download => {
            line(&[(12.0, 4.0), (12.0, 14.0)]);
            line(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]);
            line(&[(4.0, 16.0), (4.0, 20.0), (20.0, 20.0), (20.0, 16.0)]);
        }
        Icon::Play => {
            p.add(Shape::convex_polygon(
                vec![pt(8.0, 5.0), pt(19.0, 12.0), pt(8.0, 19.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Plus => {
            line(&[(12.0, 5.0), (12.0, 19.0)]);
            line(&[(5.0, 12.0), (19.0, 12.0)]);
        }
        Icon::Minus => line(&[(5.0, 12.0), (19.0, 12.0)]),
        Icon::Eye => {
            line(&[
                (2.0, 12.0),
                (7.0, 6.0),
                (17.0, 6.0),
                (22.0, 12.0),
                (17.0, 18.0),
                (7.0, 18.0),
                (2.0, 12.0),
            ]);
            circ(12.0, 12.0, 3.0);
        }
        Icon::ChevronRight => line(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)]),
        Icon::ArrowRight => {
            line(&[(4.0, 12.0), (20.0, 12.0)]);
            line(&[(14.0, 6.0), (20.0, 12.0), (14.0, 18.0)]);
        }
        Icon::Sparkle => {
            line(&[
                (12.0, 2.0),
                (14.0, 10.0),
                (22.0, 12.0),
                (14.0, 14.0),
                (12.0, 22.0),
                (10.0, 14.0),
                (2.0, 12.0),
                (10.0, 10.0),
                (12.0, 2.0),
            ]);
        }
        Icon::Copy => {
            boxr(8.0, 8.0, 20.0, 20.0);
            line(&[
                (16.0, 8.0),
                (16.0, 4.0),
                (4.0, 4.0),
                (4.0, 16.0),
                (8.0, 16.0),
            ]);
        }
        Icon::Sun => {
            circ(12.0, 12.0, 4.0);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                line(&[
                    (12.0 + 6.2 * a.cos(), 12.0 + 6.2 * a.sin()),
                    (12.0 + 9.0 * a.cos(), 12.0 + 9.0 * a.sin()),
                ]);
            }
        }
    }
}

/// Petite tuile carrée avec icône centrée (listes, cartes).
pub fn tile(ui: &mut egui::Ui, size: f32, icon: Icon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, Rounding::same(10.0), crate::theme::alpha(color, 24));
    ui.painter().rect_stroke(
        rect,
        Rounding::same(10.0),
        Stroke::new(1.0_f32, crate::theme::alpha(color, 70)),
    );
    paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), egui::vec2(size * 0.55, size * 0.55)),
        icon,
        color,
        1.7,
    );
}
