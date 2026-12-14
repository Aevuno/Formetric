//! Composants d'interface réutilisables : cartes, boutons, chips, interrupteurs,
//! segments, cartes de mesure, états vides, dégradés.

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Frame, Margin, Pos2, Rect, Response, Rounding,
    Sense, Stroke, Ui,
};

use formetric_core::Status;

use crate::icons::{self, Icon};
use crate::theme::*;

pub fn card_frame() -> Frame {
    Frame::none()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0_f32, BORDER_SOFT))
        .rounding(Rounding::same(14.0))
        .inner_margin(Margin::same(18.0))
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_frame().show(ui, |ui| add(ui)).inner
}

pub fn overline(ui: &mut Ui, text: &str) {
    ui.label(
        egui::RichText::new(text.to_uppercase())
            .size(11.0)
            .color(TEXT_3)
            .strong(),
    );
}

/// Ligne décorative en dégradé teal → bleu → violet.
pub fn gradient_line(p: &egui::Painter, rect: Rect, height: f32) {
    let n = 48;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let c = if t < 0.5 {
            mix(TEAL, BLUE, t * 2.0)
        } else {
            mix(BLUE, VIOLET, (t - 0.5) * 2.0)
        };
        let x0 = rect.left() + rect.width() * t;
        let x1 = rect.left() + rect.width() * (t + 1.0 / n as f32) + 0.5;
        p.rect_filled(
            Rect::from_min_max(pos2(x0, rect.top()), pos2(x1, rect.top() + height)),
            Rounding::ZERO,
            c,
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum BtnKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(ui: &mut Ui, label: &str, icon: Option<Icon>, kind: BtnKind) -> Response {
    let font = FontId::proportional(13.5);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, TEXT);
    let icon_w = if icon.is_some() { 22.0 } else { 0.0 };
    let pad = if kind == BtnKind::Ghost { 10.0 } else { 16.0 };
    let h = if kind == BtnKind::Ghost { 30.0 } else { 36.0 };
    let size = vec2(galley.size().x + icon_w + pad * 2.0, h);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover = resp.hovered();
    let down = resp.is_pointer_button_down_on();
    let (bg, fg, stroke) = match kind {
        BtnKind::Primary => (
            if down {
                mix(TEAL, Color32::BLACK, 0.15)
            } else if hover {
                mix(TEAL, Color32::WHITE, 0.10)
            } else {
                TEAL
            },
            Color32::from_rgb(6, 32, 28),
            Stroke::NONE,
        ),
        BtnKind::Secondary => (
            if down {
                OVERLAY
            } else if hover {
                mix(SURFACE_2, OVERLAY, 0.7)
            } else {
                SURFACE_2
            },
            TEXT,
            Stroke::new(
                1.0_f32,
                if hover {
                    mix(BORDER, TEAL, 0.4)
                } else {
                    BORDER
                },
            ),
        ),
        BtnKind::Ghost => (
            if down {
                alpha(TEXT, 22)
            } else if hover {
                alpha(TEXT, 12)
            } else {
                Color32::TRANSPARENT
            },
            if hover { TEXT } else { TEXT_2 },
            Stroke::NONE,
        ),
        BtnKind::Danger => (
            alpha(
                RED,
                if down {
                    55
                } else if hover {
                    40
                } else {
                    22
                },
            ),
            RED,
            Stroke::new(1.0_f32, alpha(RED, 90)),
        ),
    };
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(10.0), bg);
    if stroke.width > 0.0 {
        p.rect_stroke(rect, Rounding::same(10.0), stroke);
    }
    let mut x = rect.left() + pad;
    if let Some(ic) = icon {
        icons::paint(
            p,
            Rect::from_min_size(pos2(x, rect.center().y - 8.0), vec2(16.0, 16.0)),
            ic,
            fg,
            1.8,
        );
        x += icon_w;
    }
    p.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, fg);
    resp
}

pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    let hover = resp.hovered();
    let bg = if active {
        alpha(TEAL, 30)
    } else if hover {
        alpha(TEXT, 12)
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active {
        TEAL
    } else if hover {
        TEXT
    } else {
        TEXT_2
    };
    ui.painter().rect_filled(rect, Rounding::same(8.0), bg);
    if active {
        ui.painter().rect_stroke(
            rect,
            Rounding::same(8.0),
            Stroke::new(1.0_f32, alpha(TEAL, 100)),
        );
    }
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), vec2(16.0, 16.0)),
        icon,
        fg,
        1.8,
    );
    resp.on_hover_text(tip)
}

pub fn chip(ui: &mut Ui, text: &str, color: Color32, dot: bool) -> Response {
    let font = FontId::proportional(11.5);
    let g = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let w = g.size().x + 18.0 + if dot { 12.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(11.0), alpha(color, 26));
    p.rect_stroke(
        rect,
        Rounding::same(11.0),
        Stroke::new(1.0_f32, alpha(color, 70)),
    );
    let mut x = rect.left() + 9.0;
    if dot {
        p.circle_filled(pos2(x + 3.0, rect.center().y), 3.0, color);
        x += 12.0;
    }
    p.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, color);
    resp
}

#[allow(dead_code)] // Composant réutilisable pour les vues qui condensent l'état d'une mesure.
pub fn status_chip(ui: &mut Ui, status: Status) -> Response {
    chip(ui, status.label_fr(), status_color(status), true)
}

pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let track = vec2(34.0, 18.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(13.0), TEXT_2);
    let size = vec2(track.x + 8.0 + galley.size().x, 24.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
    }
    let t = ui
        .ctx()
        .animate_value_with_time(resp.id, if *on { 1.0 } else { 0.0 }, 0.15);
    let p = ui.painter();
    let tr = Rect::from_min_size(pos2(rect.left(), rect.center().y - track.y / 2.0), track);
    p.rect_filled(tr, Rounding::same(9.0), mix(SURFACE_2, alpha(TEAL, 210), t));
    let kx = tr.left() + 9.0 + t * (track.x - 18.0);
    p.circle_filled(pos2(kx, tr.center().y), 7.0, mix(TEXT_3, Color32::WHITE, t));
    p.galley(
        pos2(tr.right() + 8.0, rect.center().y - galley.size().y / 2.0),
        galley,
        if *on { TEXT } else { TEXT_2 },
    );
    resp
}

/// Contrôle segmenté. Renvoie true si la sélection a changé.
pub fn segmented(ui: &mut Ui, options: &[&str], current: &mut usize) -> bool {
    let mut changed = false;
    let font = FontId::proportional(12.5);
    let pad = 12.0;
    let h = 30.0;
    let widths: Vec<f32> = options
        .iter()
        .map(|o| {
            ui.painter()
                .layout_no_wrap(o.to_string(), font.clone(), TEXT)
                .size()
                .x
                + pad * 2.0
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 4.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, h), Sense::hover());
    ui.painter()
        .rect_filled(rect, Rounding::same(9.0), BG_RAISED);
    ui.painter()
        .rect_stroke(rect, Rounding::same(9.0), Stroke::new(1.0_f32, BORDER_SOFT));
    let mut x = rect.left() + 2.0;
    for (i, o) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, rect.top() + 2.0), vec2(widths[i], h - 4.0));
        let id = ui.id().with(("seg", *o));
        let resp = ui.interact(r, id, Sense::click());
        if resp.clicked() && *current != i {
            *current = i;
            changed = true;
        }
        let active = *current == i;
        if active {
            ui.painter().rect_filled(r, Rounding::same(7.0), OVERLAY);
            ui.painter().rect_stroke(
                r,
                Rounding::same(7.0),
                Stroke::new(1.0_f32, alpha(TEAL, 120)),
            );
        } else if resp.hovered() {
            ui.painter()
                .rect_filled(r, Rounding::same(7.0), alpha(TEXT, 8));
        }
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            *o,
            font.clone(),
            if active { TEAL } else { TEXT_2 },
        );
        x += widths[i];
    }
    changed
}

/// Carte de mesure « instrument » : libellé, valeur monospace, statut, note au survol.
#[allow(clippy::too_many_arguments)]
pub fn measure_card(
    ui: &mut Ui,
    w: f32,
    label: &str,
    sub: &str,
    value: &str,
    status: Status,
    note: &str,
    value_size: f32,
) {
    let h = 128.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(14.0), SURFACE);
    p.rect_stroke(
        rect,
        Rounding::same(14.0),
        Stroke::new(1.0_f32, if resp.hovered() { BORDER } else { BORDER_SOFT }),
    );
    // Coins « réticule » en haut à gauche.
    let tick = alpha(TEAL, 110);
    let c = rect.left_top() + vec2(8.0, 8.0);
    p.line_segment([c, c + vec2(10.0, 0.0)], Stroke::new(1.5_f32, tick));
    p.line_segment([c, c + vec2(0.0, 10.0)], Stroke::new(1.5_f32, tick));
    p.text(
        pos2(rect.left() + 24.0, rect.top() + 14.0),
        Align2::LEFT_TOP,
        label.to_uppercase(),
        FontId::proportional(11.0),
        TEXT_3,
    );
    p.text(
        pos2(rect.left() + 24.0, rect.top() + 30.0),
        Align2::LEFT_TOP,
        sub,
        FontId::proportional(11.0),
        alpha(TEXT_3, 190),
    );
    p.text(
        pos2(rect.left() + 16.0, rect.top() + 54.0),
        Align2::LEFT_TOP,
        value,
        FontId::monospace(value_size),
        TEXT,
    );
    let col = status_color(status);
    p.circle_filled(pos2(rect.left() + 20.0, rect.bottom() - 18.0), 3.5, col);
    p.text(
        pos2(rect.left() + 30.0, rect.bottom() - 18.0),
        Align2::LEFT_CENTER,
        status.label_fr(),
        FontId::proportional(11.5),
        col,
    );
    let r = resp.on_hover_text(note);
    let _ = r;
}

pub fn info_row(ui: &mut Ui, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(key).size(12.5).color(TEXT_3));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(value)
                    .size(12.5)
                    .color(TEXT)
                    .monospace(),
            );
        });
    });
}

pub fn empty_state(ui: &mut Ui, icon: Icon, title: &str, sub: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(48.0);
        let (rect, _) = ui.allocate_exact_size(vec2(84.0, 84.0), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 42.0, alpha(TEAL, 18));
        ui.painter()
            .circle_stroke(rect.center(), 42.0, Stroke::new(1.0_f32, alpha(TEAL, 60)));
        icons::paint(
            ui.painter(),
            Rect::from_center_size(rect.center(), vec2(36.0, 36.0)),
            icon,
            TEAL,
            1.6,
        );
        ui.add_space(16.0);
        ui.label(egui::RichText::new(title).size(18.0).color(TEXT));
        ui.add_space(6.0);
        ui.label(egui::RichText::new(sub).size(13.0).color(TEXT_2));
        ui.add_space(20.0);
    });
}

/// Rectangle en pointillés (zone de dépôt), avec décalage animable.
pub fn dashed_rect(p: &egui::Painter, rect: Rect, color: Color32, width: f32, offset: f32) {
    let dash = 8.0;
    let gap = 6.0;
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        let len = (b - a).length();
        let dir = (b - a) / len.max(1e-6);
        let mut d = -offset.rem_euclid(dash + gap);
        while d < len {
            let s = d.max(0.0);
            let e = (d + dash).min(len);
            if e > s {
                p.line_segment([a + dir * s, a + dir * e], Stroke::new(width, color));
            }
            d += dash + gap;
        }
    }
}

pub fn ellipsize(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let t: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{}…", t)
    }
}

pub fn pill(p: &egui::Painter, center: Pos2, text: &str, font: FontId, fg: Color32) {
    let g = p.layout_no_wrap(text.to_owned(), font, fg);
    let size = g.size() + vec2(14.0, 6.0);
    let rect = Rect::from_center_size(center, size);
    p.rect_filled(rect, Rounding::same(7.0), alpha(BG, 225));
    p.rect_stroke(
        rect,
        Rounding::same(7.0),
        Stroke::new(1.0_f32, alpha(BORDER, 160)),
    );
    p.galley(rect.center() - g.size() / 2.0, g, fg);
}
