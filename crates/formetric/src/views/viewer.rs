//! Page Visualisation : viewport plein cadre + panneau d'informations modèle.

use eframe::egui::{self, vec2, RichText, Ui};

use formetric_core::report::dim_display;
use formetric_core::units;

use crate::app::{AnalyzerApp, Page};
use crate::icons::Icon;
use crate::theme::*;
use crate::viewport::{self, ViewAction};
use crate::widgets::{self, BtnKind};

pub fn show(app: &mut AnalyzerApp, ui: &mut Ui) {
    if app.model.is_none() {
        let mut import = false;
        let mut demo = false;
        widgets::empty_state(ui, Icon::Cube, "Aucun modèle chargé",
            "Importez un fichier 3D ou chargez l'engrenage de démonstration pour découvrir la visualisation.");
        ui.vertical_centered(|ui| {
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 330.0) / 2.0);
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
                if widgets::button(ui, "Charger la démo", Some(Icon::Play), BtnKind::Secondary)
                    .clicked()
                {
                    demo = true;
                }
            });
        });
        if import {
            app.go(Page::Import);
        }
        if demo {
            app.load_demo(formetric_core::demo::DemoKind::Gear);
        }
        return;
    }

    let avail = ui.available_size();
    let right_w = if avail.x > 980.0 { 300.0 } else { 0.0 };
    let gap = if right_w > 0.0 { 16.0 } else { 0.0 };
    let mut actions: Vec<ViewAction> = Vec::new();
    let mut nav: Option<Page> = None;
    let mut export_md = false;
    let mut export_js = false;

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(avail.x - right_w - gap, avail.y),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                actions = viewport::show(
                    ui,
                    &mut app.viewport,
                    app.display.as_ref(),
                    app.model.as_ref(),
                );
            },
        );
        if right_w > 0.0 {
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                vec2(right_w, avail.y),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let m = app.model.as_ref().unwrap();
                            let a = &m.analysis;
                            widgets::card(ui, |ui| {
                                ui.set_min_width(right_w - 40.0);
                                widgets::overline(ui, "Modèle");
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(widgets::ellipsize(&m.info.name, 26))
                                        .size(14.0)
                                        .strong()
                                        .color(TEXT),
                                );
                                ui.add_space(4.0);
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
                                            "{}{}",
                                            a.unit.label(),
                                            if a.unit_is_assumed { " supposé" } else { "" }
                                        ),
                                        TEXT_3,
                                        false,
                                    );
                                });
                                ui.add_space(10.0);
                                widgets::info_row(ui, "Taille", &units::fmt_size(m.info.size));
                                if let Some(t) = a.triangles {
                                    widgets::info_row(
                                        ui,
                                        "Triangles",
                                        &units::fmt_num(t as f64, 0),
                                    );
                                }
                                if let Some(v) = a.vertices {
                                    widgets::info_row(ui, "Sommets", &units::fmt_num(v as f64, 0));
                                }
                                if let Some(p) = a.parts.value {
                                    widgets::info_row(ui, "Pièces", &units::fmt_num(p, 0));
                                }
                            });
                            ui.add_space(12.0);
                            widgets::card(ui, |ui| {
                                ui.set_min_width(right_w - 40.0);
                                widgets::overline(ui, "Encombrement");
                                ui.add_space(8.0);
                                for (label, m2) in [
                                    ("Longueur", &a.dims[0]),
                                    ("Largeur", &a.dims[1]),
                                    ("Hauteur", &a.dims[2]),
                                ] {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(label).size(12.0).color(TEXT_3));
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(dim_display(m2, a.unit))
                                                        .monospace()
                                                        .size(13.0)
                                                        .color(TEXT),
                                                );
                                            },
                                        );
                                    });
                                    ui.add_space(2.0);
                                }
                                ui.add_space(8.0);
                                if widgets::button(
                                    ui,
                                    "Analyse complète",
                                    Some(Icon::Ruler),
                                    BtnKind::Secondary,
                                )
                                .clicked()
                                {
                                    nav = Some(Page::Analysis);
                                }
                            });
                            ui.add_space(12.0);
                            widgets::card(ui, |ui| {
                                ui.set_min_width(right_w - 40.0);
                                widgets::overline(ui, "Exports");
                                ui.add_space(8.0);
                                if widgets::button(
                                    ui,
                                    "Rapport (.md)",
                                    Some(Icon::Download),
                                    BtnKind::Ghost,
                                )
                                .clicked()
                                {
                                    export_md = true;
                                }
                                if widgets::button(
                                    ui,
                                    "Données (.json)",
                                    Some(Icon::Download),
                                    BtnKind::Ghost,
                                )
                                .clicked()
                                {
                                    export_js = true;
                                }
                            });
                        });
                },
            );
        }
    });

    for a in actions {
        match a {
            ViewAction::ExportSvg => app.export_svg(),
        }
    }
    if let Some(p) = nav {
        app.go(p);
    }
    if export_md {
        app.export_report();
    }
    if export_js {
        app.export_json();
    }
}
