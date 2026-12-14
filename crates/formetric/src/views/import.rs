//! Importation : glisser-déposer, parcours, progression réelle, erreurs utiles.

use eframe::egui::{
    self, vec2, Align2, FontId, Frame, Margin, Rect, RichText, Rounding, Sense, Stroke, Ui,
};

use formetric_core::demo::DemoKind;
use formetric_core::units;

use crate::app::{AnalyzerApp, Page, ToastKind};
use crate::icons::{self, Icon};
use crate::theme::*;
use crate::widgets::{self, BtnKind};

pub fn show(app: &mut AnalyzerApp, ui: &mut Ui) {
    let mut browse = false;
    let mut cancel = false;
    let mut demo: Option<DemoKind> = None;
    let mut nav: Option<Page> = None;
    let mut retry: Option<std::path::PathBuf> = None;

    crate::app::scroll(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
        let avail_w = ui.available_width();

        // ---- Zone de dépôt / progression ----
        if let Some(job) = &app.job {
            widgets::card(ui, |ui| {
                ui.set_min_width(avail_w - 40.0);
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(22.0).color(TEAL));
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(widgets::ellipsize(
                                job.path
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("fichier"),
                                48,
                            ))
                            .size(15.0)
                            .strong()
                            .color(TEXT),
                        );
                        ui.label(RichText::new(&job.stage).size(12.0).color(TEXT_2));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(ui, "Annuler", Some(Icon::X), BtnKind::Danger).clicked()
                        {
                            cancel = true;
                        }
                        ui.label(
                            RichText::new(format!("{:.0} %", job.progress * 100.0))
                                .monospace()
                                .size(18.0)
                                .color(TEAL),
                        );
                    });
                });
                ui.add_space(12.0);
                ui.add(
                    egui::ProgressBar::new(job.progress)
                        .desired_width(avail_w - 80.0)
                        .fill(TEAL)
                        .text(job.stage.clone()),
                );
            });
        } else {
            let hovered_files = ui.input(|i| !i.raw.hovered_files.is_empty());
            let h = 240.0;
            let (rect, resp) = ui.allocate_exact_size(vec2(avail_w, h), Sense::click());
            if resp.clicked() {
                browse = true;
            }
            let p = ui.painter();
            let bg = if hovered_files {
                alpha(TEAL, 16)
            } else if resp.hovered() {
                SURFACE_2
            } else {
                SURFACE
            };
            p.rect_filled(rect, Rounding::same(16.0), bg);
            let border = if hovered_files {
                TEAL
            } else if resp.hovered() {
                mix(BORDER, TEAL, 0.4)
            } else {
                BORDER
            };
            let offset = if hovered_files {
                (app.clock as f32) * 24.0
            } else {
                0.0
            };
            widgets::dashed_rect(
                p,
                rect.shrink(6.0),
                border,
                if hovered_files { 2.0 } else { 1.4 },
                offset,
            );
            let icon_rect =
                Rect::from_center_size(rect.center() - vec2(0.0, 52.0), vec2(40.0, 40.0));
            icons::paint(
                p,
                icon_rect,
                Icon::Upload,
                if hovered_files { TEAL } else { TEXT_2 },
                1.6,
            );
            p.text(
                rect.center() - vec2(0.0, 6.0),
                Align2::CENTER_CENTER,
                if hovered_files {
                    "Déposez pour importer"
                } else {
                    "Glissez-déposez votre fichier ici"
                },
                FontId::proportional(17.0),
                if hovered_files { TEAL } else { TEXT },
            );
            p.text(
                rect.center() + vec2(0.0, 18.0),
                Align2::CENTER_CENTER,
                "Formats acceptés : .stl · .step · .stp — 512 Mo maximum",
                FontId::proportional(12.0),
                TEXT_3,
            );
            // Bouton parcourir (au-dessus de la zone, hit-test prioritaire).
            let btn_w = 220.0;
            let br = Rect::from_center_size(rect.center() + vec2(0.0, 58.0), vec2(btn_w, 36.0));
            let bresp = ui.interact(br, ui.id().with("browse_btn"), Sense::click());
            if bresp.clicked() {
                browse = true;
            }
            p.rect_filled(
                br,
                Rounding::same(10.0),
                if bresp.hovered() { OVERLAY } else { SURFACE_2 },
            );
            p.rect_stroke(
                br,
                Rounding::same(10.0),
                Stroke::new(1.0_f32, if bresp.hovered() { TEAL_DIM } else { BORDER }),
            );
            icons::paint(
                p,
                Rect::from_min_size(br.left_center() + vec2(16.0, -8.0), vec2(16.0, 16.0)),
                Icon::Folder,
                TEXT,
                1.7,
            );
            p.text(
                br.center() + vec2(10.0, 0.0),
                Align2::CENTER_CENTER,
                "Parcourir les fichiers…",
                FontId::proportional(13.0),
                TEXT,
            );
        }

        // ---- Erreur précédente ----
        if let Some((path, msg, conseil)) = app.last_error.clone() {
            Frame::none()
                .fill(alpha(RED, 14))
                .stroke(Stroke::new(1.0_f32, alpha(RED, 80)))
                .rounding(Rounding::same(14.0))
                .inner_margin(Margin::same(16.0))
                .show(ui, |ui| {
                    ui.set_min_width(avail_w - 40.0);
                    ui.horizontal(|ui| {
                        icons::tile(ui, 36.0, Icon::Alert, RED);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&msg).size(13.5).color(TEXT));
                            ui.label(RichText::new(&conseil).size(12.0).color(TEXT_2));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::button(
                                ui,
                                "Réessayer",
                                Some(Icon::Refresh),
                                BtnKind::Secondary,
                            )
                            .clicked()
                            {
                                retry = Some(path.clone());
                            }
                        });
                    });
                });
        }

        // ---- Dernier import ----
        if let Some(m) = &app.model {
            widgets::card(ui, |ui| {
                ui.set_min_width(avail_w - 40.0);
                ui.horizontal(|ui| {
                    widgets::overline(ui, "Dernier fichier importé");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(ui, "Voir en 3D", Some(Icon::Cube), BtnKind::Secondary)
                            .clicked()
                        {
                            nav = Some(Page::Viewer);
                        }
                        if widgets::button(ui, "Analyse", Some(Icon::Ruler), BtnKind::Ghost)
                            .clicked()
                        {
                            nav = Some(Page::Analysis);
                        }
                    });
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    icons::tile(ui, 44.0, Icon::Cube, format_color(m.info.format));
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&m.info.name).size(14.5).strong().color(TEXT));
                            widgets::chip(
                                ui,
                                m.info.format.label(),
                                format_color(m.info.format),
                                false,
                            );
                            if m.ascii_stl {
                                widgets::chip(ui, "ASCII", TEXT_3, false);
                            }
                        });
                        ui.label(
                            RichText::new(m.info.path.to_string_lossy())
                                .size(11.0)
                                .color(TEXT_3),
                        );
                    });
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    widgets::info_row(ui, "Taille", &units::fmt_size(m.info.size));
                });
                ui.columns(3, |cols| {
                    let a = &m.analysis;
                    widgets::info_row(
                        &mut cols[0],
                        "Triangles",
                        &a.triangles
                            .map(|n| units::fmt_num(n as f64, 0))
                            .unwrap_or_else(|| "—".into()),
                    );
                    widgets::info_row(
                        &mut cols[1],
                        "Unité",
                        &format!(
                            "{}{}",
                            a.unit.label(),
                            if a.unit_is_assumed {
                                " (supposée)"
                            } else {
                                ""
                            }
                        ),
                    );
                    widgets::info_row(
                        &mut cols[2],
                        "Pièces",
                        &a.parts
                            .value
                            .map(|n| units::fmt_num(n, 0))
                            .unwrap_or_else(|| "—".into()),
                    );
                });
            });
        }

        // ---- Formats ----
        ui.add_space(6.0);
        widgets::overline(ui, "Ce que le logiciel lit dans chaque format");
        ui.horizontal(|ui| {
            let w = (avail_w - 12.0) / 2.0;
            widgets::card(ui, |ui| {
                ui.set_min_width(w - 40.0);
                ui.horizontal(|ui| {
                    icons::tile(ui, 34.0, Icon::Cube, TEAL);
                    ui.label(
                        RichText::new("STL — géométrie complète")
                            .size(14.0)
                            .strong()
                            .color(TEXT),
                    );
                });
                ui.add_space(6.0);
                for t in [
                    "Maillage complet (ASCII et binaire).",
                    "Dimensions exactes, surface exacte.",
                    "Volume fiable si le maillage est fermé.",
                    "Nombre de pièces (composantes séparées).",
                ] {
                    ui.label(RichText::new(format!("•  {}", t)).size(12.0).color(TEXT_2));
                }
            });
            widgets::card(ui, |ui| {
                ui.set_min_width(w - 40.0);
                ui.horizontal(|ui| {
                    icons::tile(ui, 34.0, Icon::File, VIOLET);
                    ui.label(
                        RichText::new("STEP — structure (V1)")
                            .size(14.0)
                            .strong()
                            .color(TEXT),
                    );
                });
                ui.add_space(6.0);
                for t in [
                    "Unités, schéma (AP203 / AP214 / AP242), produits.",
                    "Solides, faces, arêtes, auteur, tolérance.",
                    "Enveloppe approximative (points de contrôle).",
                    "Maillage B-rep : prévu en V2 (noyau Rust).",
                ] {
                    ui.label(RichText::new(format!("•  {}", t)).size(12.0).color(TEXT_2));
                }
            });
        });

        // ---- Démos ----
        ui.add_space(6.0);
        widgets::card(ui, |ui| {
            ui.set_min_width(avail_w - 40.0);
            ui.horizontal(|ui| {
                icons::tile(ui, 36.0, Icon::Sparkle, TEAL);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Pas de fichier sous la main ?")
                            .size(14.0)
                            .color(TEXT),
                    );
                    ui.label(
                        RichText::new("Chargez un modèle de démonstration généré par le logiciel.")
                            .size(12.0)
                            .color(TEXT_2),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, "Équerre en L", Some(Icon::Play), BtnKind::Ghost)
                        .clicked()
                    {
                        demo = Some(DemoKind::Bracket);
                    }
                    if widgets::button(ui, "Engrenage", Some(Icon::Play), BtnKind::Secondary)
                        .clicked()
                    {
                        demo = Some(DemoKind::Gear);
                    }
                });
            });
        });
    });

    if browse {
        app.browse();
    }
    if cancel {
        app.cancel_import();
    }
    if let Some(k) = demo {
        app.load_demo(k);
    }
    if let Some(p) = nav {
        app.go(p);
    }
    if let Some(p) = retry {
        app.last_error = None;
        app.start_import(p);
    }
    let _ = ToastKind::Info;
}
