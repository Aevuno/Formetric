//! Résultats : cartes de mesure avec fiabilité, structure STEP, avertissements,
//! exports, explications pédagogiques (repliées par défaut).

use eframe::egui::{self, vec2, Frame, Margin, RichText, Rounding, Stroke, Ui};

use formetric_core::model::Geometry;
use formetric_core::{units, Reliability, Status};

use crate::app::{AnalyzerApp, Page};
use crate::icons::{self, Icon};
use crate::theme::*;
use crate::widgets::{self, BtnKind};

pub fn show(app: &mut AnalyzerApp, ui: &mut Ui) {
    if app.model.is_none() {
        let mut import = false;
        widgets::empty_state(
            ui,
            Icon::Ruler,
            "Aucune analyse à afficher",
            "Importez d'abord un fichier 3D — les mesures apparaîtront ici, avec leur fiabilité.",
        );
        ui.vertical_centered(|ui| {
            if widgets::button(
                ui,
                "Importer un fichier",
                Some(Icon::Upload),
                BtnKind::Primary,
            )
            .clicked()
            {
                import = true;
            }
        });
        if import {
            app.go(Page::Import);
        }
        return;
    }

    let mut export_md = false;
    let mut export_js = false;
    let mut copy = false;
    let anim = app.settings.animations;
    let t_raw = if anim {
        ((app.clock - app.measure_anim) / 0.7).clamp(0.0, 1.0) as f32
    } else {
        1.0
    };
    let ease = 1.0 - (1.0 - t_raw).powi(3);

    crate::app::scroll(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
        let avail_w = ui.available_width();
        let m = app.model.as_ref().unwrap();
        let a = &m.analysis;
        let u = a.unit;

        // ---- En-tête ----
        ui.horizontal(|ui| {
            icons::tile(ui, 40.0, Icon::Cube, format_color(m.info.format));
            ui.vertical(|ui| {
                ui.label(RichText::new(&m.info.name).size(16.0).strong().color(TEXT));
                ui.horizontal(|ui| {
                    widgets::chip(
                        ui,
                        m.info.format.label(),
                        format_color(m.info.format),
                        false,
                    );
                    widgets::chip(
                        ui,
                        &format!(
                            "Unités : {}{}",
                            u.name_fr(),
                            if a.unit_is_assumed {
                                " (supposées)"
                            } else {
                                ""
                            }
                        ),
                        TEXT_3,
                        false,
                    );
                });
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::button(
                    ui,
                    "Rapport (.md)",
                    Some(Icon::Download),
                    BtnKind::Secondary,
                )
                .clicked()
                {
                    export_md = true;
                }
                if widgets::button(ui, "JSON", Some(Icon::Download), BtnKind::Ghost).clicked() {
                    export_js = true;
                }
                if widgets::button(ui, "Copier le résumé", Some(Icon::Copy), BtnKind::Ghost)
                    .clicked()
                {
                    copy = true;
                }
            });
        });

        // ---- Bannière de fiabilité ----
        let (rel_col, rel_icon, rel_msg) = match a.reliability {
            Reliability::High => (GREEN, Icon::Check,
                "Mesures fiables — le maillage est fermé et cohérent."),
            Reliability::Medium => (AMBER, Icon::Info,
                "Certaines mesures sont des estimations — le détail est indiqué sur chaque carte."),
            Reliability::Low => (RED, Icon::Alert,
                "Mesures limitées — ce fichier ne permet pas de calculs complets (voir les explications)."),
        };
        Frame::none()
            .fill(alpha(rel_col, 14))
            .stroke(Stroke::new(1.0_f32, alpha(rel_col, 80)))
            .rounding(Rounding::same(12.0))
            .inner_margin(Margin::symmetric(14.0, 10.0))
            .show(ui, |ui| {
                ui.set_min_width(avail_w - 40.0);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
                    icons::paint(ui.painter(), r, rel_icon, rel_col, 1.8);
                    ui.label(RichText::new(rel_msg).size(13.0).color(TEXT));
                });
            });

        // ---- Dimensions ----
        let cols = if avail_w > 900.0 {
            3
        } else if avail_w > 560.0 {
            2
        } else {
            1
        };
        let cw = (avail_w - (cols as f32 - 1.0) * 12.0) / cols as f32;
        let dim_cards: [(&str, &str, usize); 3] = [
            ("Longueur", "axe X", 0),
            ("Largeur", "axe Y", 1),
            ("Hauteur", "axe Z", 2),
        ];
        for row in dim_cards.chunks(cols) {
            ui.horizontal(|ui| {
                for (label, sub, i) in row {
                    let meas = &a.dims[*i];
                    let value = match meas.value {
                        Some(v) => {
                            let animated = v * ease as f64;
                            let prefix = if meas.status == Status::Approx {
                                "≈ "
                            } else {
                                ""
                            };
                            format!("{}{}", prefix, units::smart_len(animated, u))
                        }
                        None => "—".into(),
                    };
                    widgets::measure_card(
                        ui,
                        cw,
                        label,
                        sub,
                        &value,
                        meas.status,
                        &meas.note,
                        24.0,
                    );
                }
            });
        }

        // ---- Volume / surface / pièces ----
        let vol_str = match a.volume.value {
            Some(v) => units::volume_strings(v * ease as f64, u).0,
            None => "—".into(),
        };
        let vol_sub = a
            .volume
            .value
            .and_then(|v| units::volume_strings(v, u).1)
            .unwrap_or_else(|| "voir la note de fiabilité".into());
        let surf_str = match a.surface.value {
            Some(v) => units::area_strings(v * ease as f64, u).0,
            None => "—".into(),
        };
        let surf_sub = a
            .surface
            .value
            .and_then(|v| units::area_strings(v, u).1)
            .unwrap_or_else(|| "voir la note de fiabilité".into());
        let parts_str = a
            .parts
            .value
            .map(|v| units::fmt_num(v * ease as f64, 0))
            .unwrap_or_else(|| "—".into());
        let row2 = [
            (
                "Volume",
                vol_sub.as_str(),
                vol_str.as_str(),
                &a.volume,
                20.0,
            ),
            (
                "Surface",
                surf_sub.as_str(),
                surf_str.as_str(),
                &a.surface,
                20.0,
            ),
            (
                "Pièces",
                "morceaux séparés",
                parts_str.as_str(),
                &a.parts,
                24.0,
            ),
        ];
        for row in row2.chunks(cols) {
            ui.horizontal(|ui| {
                for (label, sub, value, meas, size) in row {
                    widgets::measure_card(
                        ui,
                        cw,
                        label,
                        sub,
                        value,
                        meas.status,
                        &meas.note,
                        *size,
                    );
                }
            });
        }

        // ---- Composition / structure ----
        ui.horizontal_top(|ui| {
            let half = (avail_w - 12.0) / 2.0;
            widgets::card(ui, |ui| {
                ui.set_min_width(half - 40.0);
                widgets::overline(ui, "Composition");
                ui.add_space(8.0);
                match &m.geometry {
                    Geometry::Mesh(_) => {
                        widgets::info_row(ui, "Triangles", &a.triangles.map(|n| units::fmt_num(n as f64, 0)).unwrap_or_else(|| "—".into()));
                        widgets::info_row(ui, "Sommets (soudés)", &a.vertices.map(|n| units::fmt_num(n as f64, 0)).unwrap_or_else(|| "—".into()));
                        widgets::info_row(ui, "Maillage fermé", &match a.watertight {
                            Some(true) => "oui ✓".into(),
                            Some(false) => format!("non — {} arête(s) libre(s)", a.boundary_edges.unwrap_or(0)),
                            None => "—".into(),
                        });
                        widgets::info_row(ui, "Composantes", &a.components.map(|n| units::fmt_num(n as f64, 0)).unwrap_or_else(|| "—".into()));
                        ui.add_space(6.0);
                        ui.label(RichText::new(
                            if a.watertight == Some(true) {
                                "Le maillage est fermé : le volume est fiable."
                            } else {
                                "Un maillage « fermé » n'a aucun trou : c'est la condition pour un volume fiable."
                            }).size(11.5).color(TEXT_2));
                    }
                    Geometry::Step(s) => {
                        widgets::info_row(ui, "Solides", &units::fmt_num(s.solids as f64, 0));
                        widgets::info_row(ui, "Faces", &units::fmt_num(s.faces as f64, 0));
                        widgets::info_row(ui, "Arêtes (courbes)", &units::fmt_num(s.edge_curves as f64, 0));
                        widgets::info_row(ui, "Points de contrôle", &units::fmt_num(s.point_count_total as f64, 0));
                        widgets::info_row(ui, "Entités totales", &units::fmt_num(s.total_entities as f64, 0));
                        if let Some(tol) = s.tolerance {
                            widgets::info_row(ui, "Tolérance", &format!("{} {}", tol, u.label()));
                        }
                    }
                }
            });
            widgets::card(ui, |ui| {
                ui.set_min_width(half - 40.0);
                match &m.geometry {
                    Geometry::Step(s) => {
                        widgets::overline(ui, "Fichier STEP");
                        ui.add_space(8.0);
                        widgets::info_row(ui, "Schéma", &s.schema_label);
                        if let Some(n) = &s.file_name { widgets::info_row(ui, "Nom interne", &widgets::ellipsize(n, 24)); }
                        if !s.authors.is_empty() { widgets::info_row(ui, "Auteur", &widgets::ellipsize(&s.authors.join(", "), 24)); }
                        if let Some(t) = &s.timestamp { widgets::info_row(ui, "Date fichier", &widgets::ellipsize(t, 20)); }
                        ui.add_space(8.0);
                        if !s.products.is_empty() {
                            ui.label(RichText::new("Produits :").size(12.0).color(TEXT_3));
                            ui.horizontal_wrapped(|ui| {
                                for p in s.products.iter().take(10) {
                                    widgets::chip(ui, &widgets::ellipsize(p, 20), VIOLET, false);
                                }
                                if s.products.len() > 10 {
                                    widgets::chip(ui, &format!("+{}", s.products.len() - 10), TEXT_3, false);
                                }
                            });
                        }
                    }
                    Geometry::Mesh(_) => {
                        widgets::overline(ui, "Fichier");
                        ui.add_space(8.0);
                        widgets::info_row(ui, "Format", &format!("STL {}", if m.ascii_stl { "ASCII" } else { "binaire" }));
                        widgets::info_row(ui, "Taille", &units::fmt_size(m.info.size));
                        widgets::info_row(ui, "Chemin", &widgets::ellipsize(&m.info.path.to_string_lossy(), 30));
                        if let Some(ts) = m.info.modified {
                            widgets::info_row(ui, "Modifié le", &crate::app::friendly_date(ts));
                        }
                    }
                }
            });
        });

        // ---- Avertissements ----
        if !a.warnings.is_empty() {
            Frame::none()
                .fill(alpha(AMBER, 12))
                .stroke(Stroke::new(1.0_f32, alpha(AMBER, 70)))
                .rounding(Rounding::same(12.0))
                .inner_margin(Margin::same(14.0))
                .show(ui, |ui| {
                    ui.set_min_width(avail_w - 40.0);
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::hover());
                        icons::paint(ui.painter(), r, Icon::Alert, AMBER, 1.8);
                        ui.label(RichText::new("À savoir").size(13.0).strong().color(TEXT));
                    });
                    ui.add_space(4.0);
                    for w in &a.warnings {
                        ui.label(RichText::new(format!("•  {}", w)).size(12.0).color(TEXT_2));
                    }
                });
        }

        // ---- Explications (avancé, replié par défaut) ----
        egui::CollapsingHeader::new(RichText::new("Comprendre ces résultats").size(13.5).color(TEXT_2))
            .default_open(false)
            .show(ui, |ui| {
                widgets::card(ui, |ui| {
                    ui.set_min_width(avail_w - 60.0);
                    for (t, d) in [
                        ("Pourquoi « Longueur / Largeur / Hauteur » ?",
                         "Ce sont les dimensions de la boîte qui contient tout le modèle, alignée sur les axes X, Y et Z du fichier. Si la pièce est inclinée dans le fichier, la boîte peut être plus grande que la pièce."),
                        ("D'où vient le volume ?",
                         "Il est calculé en additionnant des tétraèdres signés formés par chaque facette et l'origine. Cette méthode est exacte quand le maillage est fermé (aucun trou) et cohérent (facettes orientées vers l'extérieur)."),
                        ("Pourquoi l'unité est « supposée » pour un STL ?",
                         "Le format STL ne transporte aucune unité : un fichier peut être en millimètres ou en pouces sans le dire. Vous pouvez changer l'unité supposée dans les Paramètres."),
                        ("Que lit-on dans un STEP (V1) ?",
                         "La structure du fichier : unités, produits, solides, faces, et les points de contrôle. L'enveloppe est estimée à partir de ces points : les courbes peuvent déborder légèrement, d'où le statut « Approximation ». Le calcul du volume et de la surface nécessitera le noyau géométrique B-rep prévu en V2."),
                        ("Exacte, Approximation, Indisponible ?",
                         "Exacte : calculée directement sur la géométrie du fichier. Approximation : estimation proche, mais la valeur réelle peut différer. Indisponible : le fichier ne permet pas un calcul fiable dans cette version — rien n'est inventé."),
                    ] {
                        ui.label(RichText::new(t).size(13.0).strong().color(TEXT));
                        ui.label(RichText::new(d).size(12.0).color(TEXT_2));
                        ui.add_space(8.0);
                    }
                });
            });
    });

    if export_md {
        app.export_report();
    }
    if export_js {
        app.export_json();
    }
    if copy {
        app.copy_summary(ui.ctx());
    }
}
