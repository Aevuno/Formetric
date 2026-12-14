//! Palette et style : thème sombre « atelier de mesure », accents teal / bleu /
//! violet, sémantique verte (exacte), ambre (approximation), rouge (erreur).

use eframe::egui::{self, Color32, FontFamily, FontId, Margin, Rounding, Stroke, TextStyle};

pub const BG: Color32 = Color32::from_rgb(10, 13, 19);
pub const BG_RAISED: Color32 = Color32::from_rgb(14, 18, 25);
pub const SIDEBAR_BG: Color32 = Color32::from_rgb(12, 16, 24);
pub const SURFACE: Color32 = Color32::from_rgb(19, 24, 36);
pub const SURFACE_2: Color32 = Color32::from_rgb(24, 32, 49);
pub const OVERLAY: Color32 = Color32::from_rgb(30, 39, 57);
pub const BORDER: Color32 = Color32::from_rgb(38, 48, 74);
pub const BORDER_SOFT: Color32 = Color32::from_rgb(28, 36, 54);
pub const TEXT: Color32 = Color32::from_rgb(233, 237, 246);
pub const TEXT_2: Color32 = Color32::from_rgb(167, 177, 199);
pub const TEXT_3: Color32 = Color32::from_rgb(107, 118, 144);
pub const TEAL: Color32 = Color32::from_rgb(47, 214, 195);
pub const TEAL_DIM: Color32 = Color32::from_rgb(27, 143, 133);
pub const BLUE: Color32 = Color32::from_rgb(91, 140, 255);
pub const VIOLET: Color32 = Color32::from_rgb(157, 123, 255);
pub const AMBER: Color32 = Color32::from_rgb(255, 180, 84);
pub const RED: Color32 = Color32::from_rgb(255, 99, 99);
pub const GREEN: Color32 = Color32::from_rgb(67, 209, 124);
pub const AXIS_X: Color32 = Color32::from_rgb(255, 122, 122);
pub const AXIS_Y: Color32 = Color32::from_rgb(111, 224, 138);
pub const AXIS_Z: Color32 = Color32::from_rgb(111, 168, 255);

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        l(a.r(), b.r()),
        l(a.g(), b.g()),
        l(a.b(), b.b()),
        l(a.a(), b.a()),
    )
}

pub fn status_color(s: formetric_core::Status) -> Color32 {
    match s {
        formetric_core::Status::Exact => GREEN,
        formetric_core::Status::Approx => AMBER,
        formetric_core::Status::Unavailable => TEXT_3,
    }
}

pub fn format_color(f: formetric_core::Format) -> Color32 {
    match f {
        formetric_core::Format::Stl => TEAL,
        formetric_core::Format::Step => VIOLET,
    }
}

pub fn apply(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.extreme_bg_color = BG_RAISED;
    v.faint_bg_color = SURFACE;
    v.hyperlink_color = TEAL;
    v.warn_fg_color = AMBER;
    v.error_fg_color = RED;
    v.selection.bg_fill = alpha(TEAL, 70);
    v.selection.stroke = Stroke::new(1.0_f32, TEAL);
    v.window_rounding = Rounding::same(14.0);
    v.menu_rounding = Rounding::same(10.0);
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 10.0),
        blur: 30.0,
        color: Color32::from_black_alpha(120),
        ..v.window_shadow
    };
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = SURFACE;
    w.noninteractive.weak_bg_fill = SURFACE;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SOFT);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_2);
    w.noninteractive.rounding = Rounding::same(10.0);
    w.inactive.bg_fill = SURFACE_2;
    w.inactive.weak_bg_fill = SURFACE_2;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.inactive.rounding = Rounding::same(10.0);
    w.hovered.bg_fill = OVERLAY;
    w.hovered.weak_bg_fill = OVERLAY;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(58, 74, 110));
    w.hovered.fg_stroke = Stroke::new(1.5_f32, TEXT);
    w.hovered.rounding = Rounding::same(10.0);
    w.active.bg_fill = Color32::from_rgb(34, 48, 74);
    w.active.weak_bg_fill = Color32::from_rgb(34, 48, 74);
    w.active.bg_stroke = Stroke::new(1.0_f32, TEAL);
    w.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.active.rounding = Rounding::same(10.0);
    w.open.bg_fill = OVERLAY;
    w.open.weak_bg_fill = OVERLAY;
    w.open.bg_stroke = Stroke::new(1.0_f32, BORDER);
    w.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.open.rounding = Rounding::same(10.0);
    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10.0, 10.0);
        s.spacing.button_padding = egui::vec2(14.0, 7.0);
        s.spacing.interact_size = egui::vec2(40.0, 28.0);
        s.spacing.window_margin = Margin::same(16.0);
        // Barres de défilement dans la palette de l'application.
        s.spacing.scroll.bar_width = 9.0;
        s.spacing.scroll.dormant_background_opacity = 0.24;
        s.spacing.scroll.dormant_handle_opacity = 0.55;
        s.spacing.scroll.active_background_opacity = 0.35;
        s.spacing.scroll.active_handle_opacity = 0.85;
        s.text_styles
            .insert(TextStyle::Body, FontId::new(14.5, FontFamily::Proportional));
        s.text_styles.insert(
            TextStyle::Button,
            FontId::new(14.0, FontFamily::Proportional),
        );
        s.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.5, FontFamily::Proportional),
        );
        s.text_styles.insert(
            TextStyle::Heading,
            FontId::new(24.0, FontFamily::Proportional),
        );
        s.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        );
    });
}
