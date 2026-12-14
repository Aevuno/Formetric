//! Accueil : héros avec aperçu 3D vivant, analyses récentes, accès rapides.

use eframe::egui::{
    self, vec2, Align2, FontId, Frame, Margin, Rect, RichText, Rounding, Sense, Stroke, Ui,
};

use formetric_core::demo::DemoKind;
use formetric_core::units;

use crate::app::{AnalyzerApp, Page};
use crate::icons::{self, Icon};
use crate::theme::*;
use crate::viewport::render::{self, Cam, RenderOpts, ViewMode};
use crate::widgets::{self, BtnKind};

pub fn show(app: &mut AnalyzerApp, ui: &mut Ui) {
    let mut nav: Option<Page> = None;
    let mut demo = false;
    let mut open_path: Option<std::path::PathBuf> = None;

    crate::app::scroll(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
        let avail_w = ui.available_width();

        // ---------------- Héros ----------------
        Frame::none()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
            .rounding(Rounding::same(18.0))
            .inner_margin(Margin::same(24.0))
            .show(ui, |ui| {
                let top = ui.max_rect();
                widgets::gradient_line(ui.painter(), Rect::from_min_size(top.left_top() + vec2(18.0, 0.0), vec2(top.width() - 36.0, 3.0)), 3.0);
                ui.add_space(8.0);
                let wide = avail_w > 860.0;
                let scene_w = 360.0;
                let left_w = if wide { (avail_w - scene_w - 60.0).max(320.0) } else { avail_w - 48.0 };
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(vec2(left_w, 250.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        widgets::overline(ui, "Analyse 3D · 100 % Rust · 100 % local");
                        ui.add_space(8.0);
                        ui.label(RichText::new("Importez. Explorez.\nComprenez.").size(30.0).strong().color(TEXT));
                        ui.add_space(10.0);
                        ui.set_max_width(left_w - 10.0);
                        ui.label(RichText::new(
                            "Mesurez vos modèles STEP et STL sans logiciel de CAO ni connaissances techniques : dimensions, volume, surface et fiabilité de chaque mesure, expliquées simplement.",
                        ).size(14.0).color(TEXT_2));
                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            if widgets::button(ui, "Démarrer une analyse", Some(Icon::Upload), BtnKind::Primary).clicked() {
                                nav = Some(Page::Import);
                            }
                            if widgets::button(ui, "Essayer la démo", Some(Icon::Play), BtnKind::Secondary).clicked() {
                                demo = true;
                            }
                        });
                        ui.add_space(14.0);
                        ui.horizontal_wrapped(|ui| {
                            widgets::chip(ui, "STL — mesures complètes", TEAL, true);
                            widgets::chip(ui, "STEP — structure & enveloppe", VIOLET, true);
                            widgets::chip(ui, "Données 100 % locales", GREEN, true);
                        });
                    });
                    if wide {
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            let (rect, resp) = ui.allocate_exact_size(vec2(scene_w, 226.0), Sense::click());
                            let yaw = (app.clock as f32) * 0.35;
                            let cam = Cam {
                                yaw, pitch: 0.5,
                                dist: render::fit_dist(app.hero.radius),
                                target: app.hero.center,
                            };
                            let opts = RenderOpts {
                                mode: ViewMode::Edges, grid: true, axes: false, dims: false,
                                light_az: 35.0, intensity: 1.0, dim_labels: None,
                            };
                            render::render_scene(ui.painter(), rect, &cam, Some(&app.hero), &opts);
                            ui.painter().rect_stroke(rect, Rounding::same(12.0),
                                Stroke::new(1.0_f32, if resp.hovered() { alpha(TEAL, 140) } else { BORDER }));
                            if resp.hovered() {
                                ui.painter().rect_filled(rect, Rounding::same(12.0), alpha(TEAL, 8));
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() { demo = true; }
                            ui.label(RichText::new("Engrenage de démonstration — cliquez pour l'explorer")
                                .size(11.0).color(TEXT_3));
                        });
                    }
                });
            });

        // ---------------- Statistiques ----------------
        ui.horizontal(|ui| {
            let w = (avail_w - 24.0) / 3.0;
            for (value, label, color) in [
                (
                    format!("{}", app.history.entries.len()),
                    "analyses enregistrées",
                    TEAL,
                ),
                ("2".to_string(), "formats pris en charge (STL · STEP)", BLUE),
                ("100 %".to_string(), "Rust, sans moteur externe", VIOLET),
            ] {
                widgets::card(ui, |ui| {
                    ui.set_min_width(w - 40.0);
                    ui.label(RichText::new(&value).size(24.0).monospace().color(color));
                    ui.label(RichText::new(label).size(12.0).color(TEXT_2));
                });
            }
        });

        // ---------------- Analyses récentes ----------------
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            widgets::overline(ui, "Analyses récentes");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::button(
                    ui,
                    "Tout l'historique",
                    Some(Icon::ArrowRight),
                    BtnKind::Ghost,
                )
                .clicked()
                {
                    nav = Some(Page::History);
                }
            });
        });
        if app.history.entries.is_empty() {
            widgets::card(ui, |ui| {
                ui.horizontal(|ui| {
                    icons::tile(ui, 40.0, Icon::Sparkle, TEAL);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Aucune analyse pour le moment").size(14.0).color(TEXT));
                        ui.label(RichText::new("Importez un fichier, ou découvrez le logiciel avec l'engrenage de démonstration.").size(12.0).color(TEXT_2));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(ui, "Charger la démo", Some(Icon::Play), BtnKind::Secondary).clicked() {
                            demo = true;
                        }
                    });
                });
            });
        } else {
            ui.horizontal(|ui| {
                let entries: Vec<_> = app.history.entries.iter().take(3).cloned().collect();
                let w = (avail_w - 24.0) / 3.0;
                for e in entries {
                    let (rect, resp) = ui.allocate_exact_size(vec2(w, 96.0), Sense::click());
                    if resp.clicked() {
                        open_path = Some(std::path::PathBuf::from(&e.path));
                    }
                    let p = ui.painter();
                    p.rect_filled(
                        rect,
                        Rounding::same(14.0),
                        if resp.hovered() { SURFACE_2 } else { SURFACE },
                    );
                    p.rect_stroke(
                        rect,
                        Rounding::same(14.0),
                        Stroke::new(1.0_f32, if resp.hovered() { BORDER } else { BORDER_SOFT }),
                    );
                    let fc = format_color(e.format);
                    icons::paint(
                        p,
                        Rect::from_min_size(rect.left_top() + vec2(14.0, 14.0), vec2(18.0, 18.0)),
                        Icon::Cube,
                        fc,
                        1.7,
                    );
                    p.text(
                        rect.left_top() + vec2(42.0, 14.0),
                        Align2::LEFT_TOP,
                        widgets::ellipsize(&e.name, 22),
                        FontId::proportional(13.0),
                        TEXT,
                    );
                    p.text(
                        rect.left_top() + vec2(42.0, 33.0),
                        Align2::LEFT_TOP,
                        crate::app::friendly_date(e.imported_at),
                        FontId::proportional(11.0),
                        TEXT_3,
                    );
                    let dims = e
                        .dims
                        .map(|d| {
                            format!(
                                "{} × {} × {} {}",
                                units::fmt_num(d[0], 0),
                                units::fmt_num(d[1], 0),
                                units::fmt_num(d[2], 0),
                                e.unit.label()
                            )
                        })
                        .unwrap_or_else(|| "Dimensions indisponibles".into());
                    p.text(
                        rect.left_bottom() + vec2(14.0, -16.0),
                        Align2::LEFT_BOTTOM,
                        dims,
                        FontId::monospace(11.5),
                        TEXT_2,
                    );
                }
            });
        }

        // ---------------- Accès rapide ----------------
        ui.add_space(6.0);
        widgets::overline(ui, "Accès rapide");
        let cards: [(Page, Icon, &str, &str); 4] = [
            (
                Page::Import,
                Icon::Upload,
                "Importer un fichier",
                "Glissez-déposez un STL ou un STEP, avec progression et messages clairs.",
            ),
            (
                Page::Viewer,
                Icon::Cube,
                "Visualisation 3D",
                "Rotation, zoom, modes d'affichage, cotes et axes.",
            ),
            (
                Page::Analysis,
                Icon::Ruler,
                "Analyse dimensionnelle",
                "Dimensions, volume, surface — chaque mesure indique sa fiabilité.",
            ),
            (
                Page::History,
                Icon::History,
                "Historique",
                "Retrouvez et rouvrez vos fichiers précédemment analysés.",
            ),
        ];
        ui.horizontal(|ui| {
            let w = (avail_w - 36.0) / 4.0;
            for (page, icon, title, desc) in cards {
                let (rect, resp) = ui.allocate_exact_size(vec2(w, 128.0), Sense::click());
                if resp.clicked() {
                    nav = Some(page);
                }
                let p = ui.painter();
                p.rect_filled(
                    rect,
                    Rounding::same(14.0),
                    if resp.hovered() { SURFACE_2 } else { SURFACE },
                );
                p.rect_stroke(
                    rect,
                    Rounding::same(14.0),
                    Stroke::new(
                        1.0_f32,
                        if resp.hovered() {
                            alpha(TEAL, 90)
                        } else {
                            BORDER_SOFT
                        },
                    ),
                );
                icons::paint(
                    p,
                    Rect::from_min_size(rect.left_top() + vec2(16.0, 16.0), vec2(22.0, 22.0)),
                    icon,
                    TEAL,
                    1.7,
                );
                p.text(
                    rect.left_top() + vec2(16.0, 50.0),
                    Align2::LEFT_TOP,
                    title,
                    FontId::proportional(13.5),
                    TEXT,
                );
                let g = p.layout(
                    desc.to_string(),
                    FontId::proportional(11.5),
                    TEXT_2,
                    w - 32.0,
                );
                p.galley(rect.left_top() + vec2(16.0, 72.0), g, TEXT_2);
                if resp.hovered() {
                    icons::paint(
                        p,
                        Rect::from_min_size(rect.right_top() + vec2(-30.0, 16.0), vec2(14.0, 14.0)),
                        Icon::ArrowRight,
                        TEAL,
                        1.8,
                    );
                }
            }
        });

        // ---------------- Comment ça marche ----------------
        ui.add_space(6.0);
        widgets::overline(ui, "Comment ça marche");
        ui.horizontal(|ui| {
            let w = (avail_w - 24.0) / 3.0;
            for (n, title, desc) in [
                ("1", "Importez", "Glissez un fichier .stl, .step ou .stp — ou essayez la démo. Rien n'est envoyé sur Internet."),
                ("2", "Explorez", "Tournez, zoomez, observez votre pièce sous tous les angles, avec cotes et axes."),
                ("3", "Comprenez", "Dimensions, volume, surface : chaque mesure indique si elle est exacte, approximative ou indisponible."),
            ] {
                widgets::card(ui, |ui| {
                    ui.set_min_width(w - 40.0);
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 14.0, alpha(TEAL, 26));
                        ui.painter().circle_stroke(r.center(), 14.0, Stroke::new(1.0_f32, alpha(TEAL, 90)));
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, n, FontId::monospace(13.0), TEAL);
                        ui.label(RichText::new(title).size(14.0).strong().color(TEXT));
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new(desc).size(12.0).color(TEXT_2));
                });
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
            icons::paint(ui.painter(), r, Icon::Info, TEXT_3, 1.7);
            ui.label(
                RichText::new("Vos fichiers ne quittent jamais cet ordinateur.")
                    .size(11.5)
                    .color(TEXT_3),
            );
        });
    });

    if demo {
        app.load_demo(DemoKind::Gear);
    }
    if let Some(p) = nav {
        app.go(p);
    }
    if let Some(p) = open_path {
        if p.exists() {
            app.start_import(p);
            app.go(Page::Import);
        } else {
            app.toast(
                crate::app::ToastKind::Warn,
                "Fichier introuvable sur le disque — il a peut-être été déplacé.",
            );
        }
    }
}
