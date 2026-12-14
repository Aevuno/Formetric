//! Viewport 3D interactif : orbite amortie, zoom molette, panoramique,
//! barre d'outils permanente (modes, grille, axes, cotes, lumière, presets).

pub mod render;

use eframe::egui::{
    self, pos2, vec2, Align2, FontId, PointerButton, Rect, Response, Rounding, Sense, Stroke, Ui,
};

use formetric_core::model::LoadedModel;
use formetric_core::report::dim_display;

use crate::icons::Icon;
use crate::theme::*;
use crate::widgets::{self, BtnKind};
use render::{fit_dist, Cam, DisplayData, RenderOpts, ViewMode};

pub struct ViewportState {
    pub cur: Cam,
    pub goal: Cam,
    pub mode: ViewMode,
    pub grid: bool,
    pub axes: bool,
    pub dims: bool,
    pub auto_rotate: bool,
    pub light_az: f32,
    pub intensity: f32,
    pub center: [f32; 3],
    pub radius: f32,
    pub has_model: bool,
    pub fps: f32,
}

impl Default for ViewportState {
    fn default() -> Self {
        Self {
            cur: Cam::default(),
            goal: Cam::default(),
            mode: ViewMode::Edges,
            grid: true,
            axes: true,
            dims: true,
            auto_rotate: true,
            light_az: 35.0,
            intensity: 1.0,
            center: [0.0; 3],
            radius: 1.0,
            has_model: false,
            fps: 60.0,
        }
    }
}

impl ViewportState {
    pub fn set_model(&mut self, data: &DisplayData, s: &formetric_core::settings::Settings) {
        self.center = data.center;
        self.radius = data.radius;
        self.has_model = true;
        self.goal = Cam {
            yaw: 0.95,
            pitch: 0.52,
            dist: fit_dist(data.radius),
            target: data.center,
        };
        // Entrée en scène animée : la caméra « swingue » vers sa position.
        self.cur = Cam {
            yaw: self.goal.yaw - 0.7,
            dist: self.goal.dist * 1.5,
            ..self.goal
        };
        self.mode = ViewMode::Edges;
        self.grid = s.show_grid;
        self.axes = s.show_axes;
        self.dims = s.show_dims;
        self.auto_rotate = s.auto_rotate;
    }

    pub fn fit(&mut self) {
        self.goal.target = self.center;
        self.goal.dist = fit_dist(self.radius);
    }

    pub fn reset(&mut self) {
        self.goal = Cam {
            yaw: 0.95,
            pitch: 0.52,
            dist: fit_dist(self.radius),
            target: self.center,
        };
    }

    pub fn preset(&mut self, i: usize) {
        let (y, p) = match i {
            1 => (-std::f32::consts::FRAC_PI_2, 0.0),  // Face
            2 => (-std::f32::consts::FRAC_PI_2, 1.52), // Dessus
            3 => (0.0, 0.0),                           // Droite
            _ => (0.95, 0.52),                         // Iso
        };
        self.goal.yaw = y;
        self.goal.pitch = p;
    }

    fn tick(&mut self, dt: f32, dragging: bool) {
        if self.auto_rotate && !dragging && self.has_model {
            self.goal.yaw += dt * 0.22;
        }
        let tau = std::f32::consts::TAU;
        self.goal.yaw = self.goal.yaw.rem_euclid(tau);
        self.cur.yaw = self.cur.yaw.rem_euclid(tau);
        let k = 1.0 - (-dt * 10.0).exp();
        let mut dy = self.goal.yaw - self.cur.yaw;
        if dy > std::f32::consts::PI {
            dy -= tau;
        }
        if dy < -std::f32::consts::PI {
            dy += tau;
        }
        self.cur.yaw += dy * k;
        self.cur.pitch += (self.goal.pitch - self.cur.pitch) * k;
        self.cur.dist += (self.goal.dist - self.cur.dist) * k;
        for i in 0..3 {
            self.cur.target[i] += (self.goal.target[i] - self.cur.target[i]) * k;
        }
    }

    fn opts(&self, model: Option<&LoadedModel>) -> RenderOpts {
        let dim_labels = model.map(|m| {
            let a = &m.analysis;
            [
                format!("L {}", dim_display(&a.dims[0], a.unit)),
                format!("l {}", dim_display(&a.dims[1], a.unit)),
                format!("H {}", dim_display(&a.dims[2], a.unit)),
            ]
        });
        RenderOpts {
            mode: self.mode,
            grid: self.grid,
            axes: self.axes,
            dims: self.dims,
            light_az: self.light_az,
            intensity: self.intensity,
            dim_labels,
        }
    }
}

pub enum ViewAction {
    ExportSvg,
}

/// Affiche la barre d'outils + le canvas + le pied de page.
/// Renvoie les actions demandées par l'utilisateur.
pub fn show(
    ui: &mut Ui,
    vp: &mut ViewportState,
    data: Option<&DisplayData>,
    model: Option<&LoadedModel>,
) -> Vec<ViewAction> {
    let mut actions = Vec::new();
    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);

    // ---- Barre d'outils, ligne 1 : modes + zoom + cadrage + export ----
    ui.horizontal(|ui| {
        let mut mode_idx = match vp.mode {
            ViewMode::Solid => 0,
            ViewMode::Edges => 1,
            ViewMode::Wire => 2,
            ViewMode::Xray => 3,
        };
        if widgets::segmented(
            ui,
            &["Solide", "Arêtes", "Filaire", "Rayons X"],
            &mut mode_idx,
        ) {
            vp.mode = match mode_idx {
                0 => ViewMode::Solid,
                1 => ViewMode::Edges,
                2 => ViewMode::Wire,
                _ => ViewMode::Xray,
            };
        }
        ui.add_space(6.0);
        if widgets::icon_button(ui, Icon::Minus, "Dézoomer", false).clicked() {
            vp.goal.dist = (vp.goal.dist * 1.25).min(vp.radius * 30.0);
        }
        if widgets::icon_button(ui, Icon::Plus, "Zoomer", false).clicked() {
            vp.goal.dist = (vp.goal.dist * 0.8).max(vp.radius * 0.08);
        }
        if widgets::icon_button(ui, Icon::Frame, "Recadrer sur le modèle (F)", false).clicked() {
            vp.fit();
        }
        if widgets::icon_button(ui, Icon::Refresh, "Réinitialiser la caméra (R)", false).clicked()
        {
            vp.reset();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::button(
                ui,
                "Exporter la vue (SVG)",
                Some(Icon::Download),
                BtnKind::Ghost,
            )
            .clicked()
            {
                actions.push(ViewAction::ExportSvg);
            }
        });
    });

    // ---- Barre d'outils, ligne 2 : affichage + éclairage ----
    ui.horizontal(|ui| {
        widgets::switch(ui, &mut vp.grid, "Grille");
        widgets::switch(ui, &mut vp.axes, "Axes");
        widgets::switch(ui, &mut vp.dims, "Cotes");
        widgets::switch(ui, &mut vp.auto_rotate, "Rotation auto");
        ui.add_space(8.0);
        let (ir, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
        crate::icons::paint(ui.painter(), ir, Icon::Sun, TEXT_3, 1.7);
        ui.add(
            egui::Slider::new(&mut vp.light_az, 0.0..=360.0)
                .show_value(false)
                .text("Lumière"),
        );
        ui.add(
            egui::Slider::new(&mut vp.intensity, 0.4..=1.6)
                .show_value(false)
                .text("Intensité"),
        );
    });
    ui.add_space(2.0);

    // ---- Canvas ----
    let avail = ui.available_size();
    let canvas_h = (avail.y - 28.0).max(240.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(avail.x, canvas_h), Sense::click_and_drag());

    let shift = ui.input(|i| i.modifiers.shift);
    let mut dragging = false;
    let b = render::Basis::new(&vp.goal, rect);
    if resp.dragged_by(PointerButton::Secondary)
        || resp.dragged_by(PointerButton::Middle)
        || (resp.dragged_by(PointerButton::Primary) && shift)
    {
        let d = resp.drag_delta();
        let wpp = vp.goal.dist * (render::FOV * 0.5).tan() * 2.0 / rect.height().max(1.0);
        for i in 0..3 {
            vp.goal.target[i] += (-b.right[i] * d.x + b.up[i] * d.y) * wpp;
        }
        dragging = true;
    } else if resp.dragged_by(PointerButton::Primary) {
        let d = resp.drag_delta();
        vp.goal.yaw -= d.x * 0.008;
        vp.goal.pitch = (vp.goal.pitch + d.y * 0.008).clamp(-1.52, 1.52);
        dragging = true;
    }
    if resp.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll.abs() > 0.0 {
            vp.goal.dist =
                (vp.goal.dist * (-scroll * 0.0012).exp()).clamp(vp.radius * 0.08, vp.radius * 30.0);
        }
        let zoom = ui.input(|i| i.zoom_delta());
        if (zoom - 1.0).abs() > 1e-4 {
            vp.goal.dist = (vp.goal.dist / zoom).clamp(vp.radius * 0.08, vp.radius * 30.0);
        }
        ui.ctx().set_cursor_icon(if dragging {
            egui::CursorIcon::Grabbing
        } else {
            egui::CursorIcon::Grab
        });
    }
    if resp.double_clicked() {
        vp.fit();
    }
    let dt = ui.input(|i| i.stable_dt).min(0.05);
    vp.tick(dt, dragging);
    if dt > 1e-4 {
        vp.fps += (1.0 / dt - vp.fps) * 0.05;
    }

    let opts = vp.opts(model);
    render::render_scene(ui.painter(), rect, &vp.cur, data, &opts);
    ui.painter()
        .rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.0_f32, BORDER));

    // ---- Overlays ----
    let p = ui.painter().with_clip_rect(rect);
    if let Some(m) = model {
        let name = widgets::ellipsize(&m.info.name, 34);
        p.text(
            rect.left_top() + vec2(14.0, 12.0),
            Align2::LEFT_TOP,
            name,
            FontId::proportional(13.0),
            TEXT,
        );
        let counts = match &data.map(|d| &d.kind) {
            Some(render::DisplayKind::Mesh { .. }) => {
                let d = data.unwrap();
                if d.simplified {
                    format!(
                        "{} triangles affichés / {} au total (aperçu simplifié)",
                        formetric_core::units::fmt_num(d.tri_count as f64, 0),
                        formetric_core::units::fmt_num(d.total_tris as f64, 0)
                    )
                } else {
                    format!(
                        "{} triangles",
                        formetric_core::units::fmt_num(d.total_tris as f64, 0)
                    )
                }
            }
            Some(render::DisplayKind::Points { total, .. }) => {
                format!(
                    "{} points de contrôle (aperçu)",
                    formetric_core::units::fmt_num(*total as f64, 0)
                )
            }
            None => String::new(),
        };
        p.text(
            rect.left_top() + vec2(14.0, 32.0),
            Align2::LEFT_TOP,
            counts,
            FontId::monospace(11.0),
            TEXT_3,
        );
        if let Some(render::DisplayKind::Points { total: 0, .. }) = data.map(|d| &d.kind) {
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Aucun point exploitable pour l'aperçu de ce STEP",
                FontId::proportional(13.0),
                TEXT_2,
            );
        }
    }

    // Presets de caméra (haut droite du canvas).
    let presets = ["Iso", "Face", "Dessus", "Droite"];
    let mut px = rect.right() - 12.0;
    for (i, label) in presets.iter().enumerate().rev() {
        let w = 52.0;
        let r = Rect::from_min_size(pos2(px - w, rect.top() + 10.0), vec2(w, 24.0));
        let id = ui.id().with(("preset", i));
        let pr: Response = ui.interact(r, id, Sense::click());
        if pr.clicked() {
            vp.preset(i);
        }
        let bg = if pr.hovered() {
            alpha(TEAL, 30)
        } else {
            alpha(BG, 190)
        };
        p.rect_filled(r, Rounding::same(7.0), bg);
        p.rect_stroke(
            r,
            Rounding::same(7.0),
            Stroke::new(1.0_f32, alpha(BORDER, 150)),
        );
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            *label,
            FontId::proportional(11.0),
            if pr.hovered() { TEAL } else { TEXT_2 },
        );
        px -= w + 6.0;
    }

    // ---- Pied de page : aide + ips ----
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(
            "Glisser : pivoter · Molette : zoom · Clic droit / Maj+glisser : déplacer · Double-clic : recadrer",
        ).size(11.0).color(TEXT_3));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(format!("{:.0} ips", vp.fps))
                .size(11.0).monospace().color(TEXT_3));
        });
    });

    actions
}
