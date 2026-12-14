//! Paramètres : réglages simples visibles, options avancées repliées, à propos.

use eframe::egui::{self, vec2, Frame, Margin, RichText, Rounding, Stroke, Ui};

use formetric_core::history::data_dir;
use formetric_core::settings::Settings;
use formetric_core::Unit;

use crate::app::{AnalyzerApp, ConfirmKind, ToastKind};
use crate::icons::Icon;
use crate::theme::*;
use crate::widgets::{self, BtnKind};

pub fn show(app: &mut AnalyzerApp, ui: &mut Ui) {
    let mut open_folder = false;
    let mut ask_reset = false;
    let mut do_reset = false;
    let mut cancel = false;
    let before = app.settings.clone();

    crate::app::scroll(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
        let avail_w = ui.available_width();

        // ---- Général ----
        widgets::card(ui, |ui| {
            ui.set_min_width(avail_w - 40.0);
            widgets::overline(ui, "Général");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Unité supposée pour les fichiers STL").size(13.5).color(TEXT));
                    ui.label(RichText::new("Le format STL ne définit pas d'unité ; toutes les valeurs STL sont affichées dans cette unité.").size(11.5).color(TEXT_3));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_source("unit")
                        .selected_text(format!("{} ({})", app.settings.assumed_unit.name_fr(), app.settings.assumed_unit.label()))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut app.settings.assumed_unit, Unit::Mm, "Millimètres (mm)");
                            ui.selectable_value(&mut app.settings.assumed_unit, Unit::Cm, "Centimètres (cm)");
                            ui.selectable_value(&mut app.settings.assumed_unit, Unit::M, "Mètres (m)");
                            ui.selectable_value(&mut app.settings.assumed_unit, Unit::Inch, "Pouces (po)");
                        });
                });
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                widgets::switch(
                    ui,
                    &mut app.settings.animations,
                    "Animations de l'interface",
                );
                ui.add_space(24.0);
                widgets::switch(
                    ui,
                    &mut app.settings.auto_rotate,
                    "Rotation automatique à l'ouverture d'un modèle",
                );
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Qualité d'affichage 3D").size(13.5).color(TEXT));
                    ui.label(RichText::new("Budget de triangles à l'écran. Les analyses utilisent toujours le maillage complet.").size(11.5).color(TEXT_3));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut budget = app.settings.display_budget;
                    egui::ComboBox::from_id_source("budget")
                        .selected_text(match budget {
                            15_000 => "Fluide (15 000 triangles)",
                            120_000 => "Détaillé (120 000 triangles)",
                            _ => "Équilibré (45 000 triangles)",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut budget, 15_000, "Fluide (15 000 triangles)");
                            ui.selectable_value(&mut budget, 45_000, "Équilibré (45 000 triangles)");
                            ui.selectable_value(&mut budget, 120_000, "Détaillé (120 000 triangles)");
                        });
                    app.settings.display_budget = budget;
                });
            });
        });

        // ---- Données ----
        widgets::card(ui, |ui| {
            ui.set_min_width(avail_w - 40.0);
            widgets::overline(ui, "Données locales");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Dossier des données").size(13.5).color(TEXT));
                    ui.label(RichText::new(data_dir().to_string_lossy()).size(11.5).monospace().color(TEXT_3));
                    ui.label(RichText::new("Historique, réglages et modèles de démonstration. Rien n'est envoyé sur Internet.").size(11.5).color(TEXT_3));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, "Ouvrir", Some(Icon::Folder), BtnKind::Secondary).clicked() {
                        open_folder = true;
                    }
                });
            });
        });

        // ---- Avancé (replié) ----
        egui::CollapsingHeader::new(RichText::new("Options avancées").size(13.5).color(TEXT_2))
            .default_open(false)
            .show(ui, |ui| {
                widgets::card(ui, |ui| {
                    ui.set_min_width(avail_w - 60.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Tolérance de soudure des sommets").size(13.0).color(TEXT));
                            ui.label(RichText::new("Distance relative (× diamètre du modèle) sous laquelle deux sommets sont considérés identiques. S'applique aux prochains imports.").size(11.5).color(TEXT_3));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            egui::ComboBox::from_id_source("weld")
                                .selected_text(format!("1e{}", app.settings.weld_rel_exp))
                                .show_ui(ui, |ui| {
                                    for e in [-4, -5, -6, -7] {
                                        ui.selectable_value(&mut app.settings.weld_rel_exp, e, format!("1e{}{}", e, if e == -6 { " (recommandé)" } else { "" }));
                                    }
                                });
                        });
                    });
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Réinitialiser l'application").size(13.0).color(TEXT));
                            ui.label(RichText::new("Efface l'historique et les réglages. Les fichiers d'origine ne sont pas touchés.").size(11.5).color(TEXT_3));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::button(ui, "Réinitialiser…", Some(Icon::Trash), BtnKind::Danger).clicked() {
                                ask_reset = true;
                            }
                        });
                    });
                    if app.confirm == Some(ConfirmKind::ResetApp) {
                        ui.add_space(8.0);
                        Frame::none()
                            .fill(alpha(RED, 14))
                            .stroke(Stroke::new(1.0_f32, alpha(RED, 80)))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(Margin::symmetric(12.0, 8.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Confirmer la réinitialisation complète ?").size(12.5).color(TEXT));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if widgets::button(ui, "Annuler", None, BtnKind::Ghost).clicked() { cancel = true; }
                                        if widgets::button(ui, "Confirmer", Some(Icon::Trash), BtnKind::Danger).clicked() { do_reset = true; }
                                    });
                                });
                            });
                    }
                });
            });

        // ---- À propos ----
        widgets::card(ui, |ui| {
            ui.set_min_width(avail_w - 40.0);
            widgets::overline(ui, "À propos");
            ui.add_space(8.0);
            widgets::info_row(ui, "Version", concat!("v", env!("CARGO_PKG_VERSION")));
            widgets::info_row(ui, "Moteur", "100 % Rust (formetric-core)");
            widgets::info_row(ui, "Interface", "egui / eframe (Rust)");
            widgets::info_row(ui, "Formats", "STL complet · STEP structure (V1)");
            ui.add_space(8.0);
            ui.label(RichText::new(
                "Seules interfaces natives : l'API graphique de l'OS (OpenGL via le pilote GPU) et le fenêtrage Win32, accessibles depuis des bindings Rust. Aucun moteur C/C++, aucun Python, aucun JavaScript.",
            ).size(11.5).color(TEXT_2));
        });
    });

    // Persistance des changements
    let changed = app.settings.assumed_unit != before.assumed_unit
        || app.settings.animations != before.animations
        || app.settings.auto_rotate != before.auto_rotate
        || app.settings.display_budget != before.display_budget
        || app.settings.weld_rel_exp != before.weld_rel_exp;
    if changed {
        app.save_settings();
        if app.settings.display_budget != before.display_budget {
            app.rebuild_display();
        }
        if app.settings.weld_rel_exp != before.weld_rel_exp {
            app.toast(
                ToastKind::Info,
                "La tolérance de soudure s'appliquera au prochain import.",
            );
        }
    }
    if open_folder && AnalyzerApp::open_folder(&data_dir()).is_err() {
        app.toast(ToastKind::Warn, "Impossible d'ouvrir le dossier.");
    }
    if ask_reset {
        app.confirm = Some(ConfirmKind::ResetApp);
    }
    if cancel {
        app.confirm = None;
    }
    if do_reset {
        app.history.clear();
        app.save_history();
        app.settings = Settings::default();
        app.save_settings();
        app.model = None;
        app.display = None;
        app.confirm = None;
        app.toast(ToastKind::Success, "Application réinitialisée.");
    }
    let _ = Icon::Info;
}
