//! Historique : recherche, tri, réouverture, suppression avec annulation.

use eframe::egui::{self, vec2, Frame, Margin, RichText, Rounding, Stroke, Ui};

use formetric_core::units;

use crate::app::{AnalyzerApp, ConfirmKind, SortMode, ToastKind};
use crate::icons::{self, Icon};
use crate::theme::*;
use crate::widgets::{self, BtnKind};

pub fn show(app: &mut AnalyzerApp, ui: &mut Ui) {
    let mut open: Option<String> = None;
    let mut remove: Option<String> = None;
    let mut clear = false;
    let mut cancel_confirm = false;
    let mut ask_clear = false;

    crate::app::scroll(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
        let avail_w = ui.available_width();

        // ---- Barre d'outils ----
        widgets::card(ui, |ui| {
            ui.set_min_width(avail_w - 40.0);
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::hover());
                icons::paint(ui.painter(), ir, Icon::Search, TEXT_3, 1.7);
                ui.add(
                    egui::TextEdit::singleline(&mut app.search)
                        .hint_text("Rechercher un fichier…")
                        .desired_width(240.0)
                        .frame(false),
                );
                ui.add_space(12.0);
                egui::ComboBox::from_id_source("hist_sort")
                    .selected_text(match app.sort {
                        SortMode::Recent => "Plus récentes",
                        SortMode::Oldest => "Plus anciennes",
                        SortMode::Name => "Nom (A → Z)",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut app.sort, SortMode::Recent, "Plus récentes");
                        ui.selectable_value(&mut app.sort, SortMode::Oldest, "Plus anciennes");
                        ui.selectable_value(&mut app.sort, SortMode::Name, "Nom (A → Z)");
                    });
                ui.label(
                    RichText::new(format!("{} analyse(s)", app.history.entries.len()))
                        .size(12.0)
                        .color(TEXT_3),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !app.history.entries.is_empty()
                        && widgets::button(ui, "Tout effacer", Some(Icon::Trash), BtnKind::Danger)
                            .clicked()
                    {
                        ask_clear = true;
                    }
                });
            });
        });

        // ---- Confirmation inline ----
        if app.confirm == Some(ConfirmKind::ClearHistory) {
            Frame::none()
                .fill(alpha(RED, 14))
                .stroke(Stroke::new(1.0_f32, alpha(RED, 80)))
                .rounding(Rounding::same(12.0))
                .inner_margin(Margin::symmetric(14.0, 10.0))
                .show(ui, |ui| {
                    ui.set_min_width(avail_w - 40.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!(
                            "Supprimer définitivement les {} analyses de l'historique ? (Les fichiers d'origine ne sont pas touchés.)",
                            app.history.entries.len())).size(13.0).color(TEXT));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::button(ui, "Annuler", None, BtnKind::Ghost).clicked() { cancel_confirm = true; }
                            if widgets::button(ui, "Supprimer", Some(Icon::Trash), BtnKind::Danger).clicked() { clear = true; }
                        });
                    });
                });
        }

        // ---- Liste ----
        let q = app.search.to_ascii_lowercase();
        let mut entries: Vec<_> = app
            .history
            .entries
            .iter()
            .filter(|e| {
                q.is_empty()
                    || e.name.to_ascii_lowercase().contains(&q)
                    || e.path.to_ascii_lowercase().contains(&q)
            })
            .cloned()
            .collect();
        match app.sort {
            SortMode::Recent => entries.sort_by_key(|e| std::cmp::Reverse(e.imported_at)),
            SortMode::Oldest => entries.sort_by_key(|e| e.imported_at),
            SortMode::Name => entries.sort_by_key(|e| e.name.to_ascii_lowercase()),
        }

        if entries.is_empty() {
            if app.history.entries.is_empty() {
                widgets::empty_state(ui, Icon::History, "Votre historique est vide",
                    "Les fichiers analysés apparaîtront ici, conservés uniquement sur cet ordinateur.");
            } else {
                widgets::empty_state(
                    ui,
                    Icon::Search,
                    "Aucun résultat",
                    &format!("Aucune analyse ne correspond à « {} ».", app.search),
                );
            }
        }

        let show_dims = avail_w > 900.0;
        for e in entries {
            let exists = std::path::Path::new(&e.path).exists();
            widgets::card(ui, |ui| {
                ui.set_min_width(avail_w - 40.0);
                ui.horizontal(|ui| {
                    let fc = format_color(e.format);
                    icons::tile(
                        ui,
                        40.0,
                        if e.format == formetric_core::Format::Stl {
                            Icon::Cube
                        } else {
                            Icon::File
                        },
                        fc,
                    );
                    ui.vertical(|ui| {
                        ui.set_max_width(if show_dims { 300.0 } else { 220.0 });
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(widgets::ellipsize(&e.name, 30))
                                    .size(13.5)
                                    .strong()
                                    .color(TEXT),
                            );
                            widgets::chip(ui, e.format.label(), fc, false);
                            if !exists {
                                widgets::chip(ui, "Introuvable", RED, true);
                            }
                        });
                        ui.label(
                            RichText::new(widgets::ellipsize(&e.path, 52))
                                .size(11.0)
                                .color(TEXT_3),
                        );
                    });
                    if show_dims {
                        ui.vertical(|ui| {
                            ui.set_min_width(190.0);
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
                                .unwrap_or_else(|| "dimensions indisponibles".into());
                            ui.label(RichText::new(dims).monospace().size(11.5).color(TEXT_2));
                            if let Some(v) = e.volume {
                                ui.label(
                                    RichText::new(units::volume_strings(v, e.unit).0)
                                        .monospace()
                                        .size(11.0)
                                        .color(TEXT_3),
                                );
                            }
                        });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::icon_button(
                            ui,
                            Icon::Trash,
                            "Retirer de l'historique (annulable)",
                            false,
                        )
                        .clicked()
                        {
                            remove = Some(e.id.clone());
                        }
                        if widgets::button(ui, "Ouvrir", Some(Icon::ArrowRight), BtnKind::Secondary)
                            .clicked()
                        {
                            open = Some(e.path.clone());
                        }
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(crate::app::friendly_date(e.imported_at))
                                    .size(11.5)
                                    .color(TEXT_2),
                            );
                            ui.label(
                                RichText::new(units::fmt_size(e.size))
                                    .size(10.5)
                                    .color(TEXT_3),
                            );
                        });
                    });
                });
            });
        }
    });

    if ask_clear {
        app.confirm = Some(ConfirmKind::ClearHistory);
    }
    if cancel_confirm {
        app.confirm = None;
    }
    if clear {
        let n = app.history.clear();
        app.save_history();
        app.confirm = None;
        app.toast(
            ToastKind::Success,
            format!("{} analyse(s) supprimée(s) de l'historique.", n),
        );
    }
    if let Some(id) = remove {
        app.remove_history(&id);
    }
    if let Some(path) = open {
        let p = std::path::PathBuf::from(path);
        if p.exists() {
            app.start_import(p);
            app.go(crate::app::Page::Import);
        } else {
            app.toast(
                ToastKind::Warn,
                "Fichier introuvable sur le disque — il a peut-être été déplacé ou supprimé.",
            );
        }
    }
}
