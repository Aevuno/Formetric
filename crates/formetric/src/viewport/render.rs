//! Rendu 3D logiciel 100 % Rust, intégré au painter egui.
//!
//! Pipeline : projection perspective → clipping plan proche → tri en profondeur
//! (algorithme du peintre) → maillage egui unique (triangles + quads pour les
//! arêtes, la grille, les points). Éclairage : clé chaude, appoint froid,
//! ambiance hémisphérique, rim teal. Export SVG de la vue courante.

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Rounding, Shape, Stroke,
};

use formetric_core::mesh::{decimate, face_normal};
use formetric_core::model::Geometry;

use crate::theme::*;
use crate::widgets::pill;

pub const FOV: f32 = std::f32::consts::FRAC_PI_4; // 45°

#[derive(Clone, Copy, Debug)]
pub struct Cam {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target: [f32; 3],
}

impl Default for Cam {
    fn default() -> Self {
        Self {
            yaw: 0.95,
            pitch: 0.52,
            dist: 10.0,
            target: [0.0; 3],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ViewMode {
    Solid,
    Edges,
    Wire,
    Xray,
}

pub enum DisplayKind {
    Mesh {
        pos: Vec<[f32; 3]>,
        tris: Vec<[u32; 3]>,
        normals: Vec<[f32; 3]>,
        feature_edges: Vec<(u32, u32, u8)>, // kind: 1 pli, 2 frontière
        all_edges: Vec<(u32, u32)>,
        cull: bool,
    },
    Points {
        pts: Vec<[f32; 3]>,
        z_range: (f32, f32),
        total: u64,
    },
}

pub struct DisplayData {
    pub kind: DisplayKind,
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub center: [f32; 3],
    pub radius: f32,
    pub tri_count: usize,
    pub total_tris: u64,
    pub simplified: bool,
}

pub fn prepare(geo: &Geometry, budget: usize) -> DisplayData {
    match geo {
        Geometry::Mesh(mesh) => {
            let total = mesh.triangles.len() as u64;
            let (m, simplified) = decimate(mesh, budget);
            let adj = m.adjacency();
            let cull = adj.boundary == 0 && adj.non_manifold == 0;
            let mut normals = Vec::with_capacity(m.triangles.len());
            for t in &m.triangles {
                normals.push(face_normal(
                    m.positions[t[0] as usize],
                    m.positions[t[1] as usize],
                    m.positions[t[2] as usize],
                ));
            }
            let mut feature_edges = Vec::new();
            let mut all_edges = Vec::with_capacity(adj.edges.len());
            for e in &adj.edges {
                all_edges.push((e.a, e.b));
                if e.boundary {
                    feature_edges.push((e.a, e.b, 2));
                } else if e.crease {
                    feature_edges.push((e.a, e.b, 1));
                }
            }
            let (mn, mx) = m.bounds().unwrap_or((
                formetric_core::math::V3::new(0.0, 0.0, 0.0),
                formetric_core::math::V3::new(1.0, 1.0, 1.0),
            ));
            let min = [mn.x as f32, mn.y as f32, mn.z as f32];
            let max = [mx.x as f32, mx.y as f32, mx.z as f32];
            let center = [
                (min[0] + max[0]) * 0.5,
                (min[1] + max[1]) * 0.5,
                (min[2] + max[2]) * 0.5,
            ];
            let radius =
                ((max[0] - min[0]).powi(2) + (max[1] - min[1]).powi(2) + (max[2] - min[2]).powi(2))
                    .sqrt()
                    * 0.5;
            DisplayData {
                kind: DisplayKind::Mesh {
                    pos: m.positions,
                    tris: m.triangles,
                    normals,
                    feature_edges,
                    all_edges,
                    cull,
                },
                min,
                max,
                center,
                radius: radius.max(1e-3),
                tri_count: 0, // rempli ci-dessous
                total_tris: total,
                simplified,
            }
            .with_tri_count()
        }
        Geometry::Step(step) => {
            let (mn, mx) = step.bounds.unwrap_or((
                formetric_core::math::V3::new(0.0, 0.0, 0.0),
                formetric_core::math::V3::new(1.0, 1.0, 1.0),
            ));
            let min = [mn.x as f32, mn.y as f32, mn.z as f32];
            let max = [mx.x as f32, mx.y as f32, mx.z as f32];
            let center = [
                (min[0] + max[0]) * 0.5,
                (min[1] + max[1]) * 0.5,
                (min[2] + max[2]) * 0.5,
            ];
            let radius =
                ((max[0] - min[0]).powi(2) + (max[1] - min[1]).powi(2) + (max[2] - min[2]).powi(2))
                    .sqrt()
                    * 0.5;
            let total = step.points.len();
            let stride = (total / 8000).max(1);
            let pts: Vec<[f32; 3]> = step
                .points
                .iter()
                .step_by(stride)
                .map(|p| [p[0] as f32, p[1] as f32, p[2] as f32])
                .collect();
            DisplayData {
                kind: DisplayKind::Points {
                    pts,
                    z_range: (min[2], max[2]),
                    total: step.point_count_total,
                },
                min,
                max,
                center,
                radius: radius.max(1e-3),
                tri_count: 0,
                total_tris: 0,
                simplified: stride > 1,
            }
        }
    }
}

impl DisplayData {
    fn with_tri_count(mut self) -> Self {
        if let DisplayKind::Mesh { tris, .. } = &self.kind {
            self.tri_count = tris.len();
        }
        self
    }
}

// ---------------------------------------------------------------------------
// Caméra et projection
// ---------------------------------------------------------------------------

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale3(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm3(a: [f32; 3]) -> [f32; 3] {
    let l = dot3(a, a).sqrt();
    if l > 1e-12 {
        scale3(a, 1.0 / l)
    } else {
        [0.0, 0.0, 1.0]
    }
}

pub struct Basis {
    pub eye: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub fwd: [f32; 3],
    f: f32,
    cx: f32,
    cy: f32,
    near: f32,
}

impl Basis {
    pub fn new(cam: &Cam, rect: Rect) -> Self {
        let (sp, cp) = cam.pitch.sin_cos();
        let (sy, cyw) = cam.yaw.sin_cos();
        let dir = [cp * cyw, cp * sy, sp];
        let eye = add3(cam.target, scale3(dir, cam.dist));
        let fwd = norm3(sub3(cam.target, eye));
        let right = norm3(cross3(fwd, [0.0, 0.0, 1.0]));
        let up = cross3(right, fwd);
        Self {
            eye,
            right,
            up,
            fwd,
            f: rect.height() * 0.5 / (FOV * 0.5).tan(),
            cx: rect.center().x,
            cy: rect.center().y,
            near: (cam.dist * 0.02).max(1e-3),
        }
    }
    fn to_cam(&self, p: [f32; 3]) -> [f32; 3] {
        let r = sub3(p, self.eye);
        [dot3(r, self.right), dot3(r, self.up), dot3(r, self.fwd)]
    }
    fn proj_cam(&self, pc: [f32; 3]) -> Option<(Pos2, f32)> {
        if pc[2] < self.near {
            return None;
        }
        Some((
            pos2(
                self.cx + pc[0] * self.f / pc[2],
                self.cy - pc[1] * self.f / pc[2],
            ),
            pc[2],
        ))
    }
    pub fn project(&self, p: [f32; 3]) -> Option<(Pos2, f32)> {
        self.proj_cam(self.to_cam(p))
    }
}

pub fn fit_dist(radius: f32) -> f32 {
    radius / (FOV * 0.5).tan() * 1.22 + radius * 0.15
}

// ---------------------------------------------------------------------------
// Primitives triées en profondeur
// ---------------------------------------------------------------------------

enum Prim {
    Tri { d: f32, p: [Pos2; 3], c: Color32 },
    Quad { d: f32, p: [Pos2; 4], c: Color32 },
}

impl Prim {
    fn depth(&self) -> f32 {
        match self {
            Prim::Tri { d, .. } | Prim::Quad { d, .. } => *d,
        }
    }
}

struct DimAnn {
    a: Pos2,
    b: Pos2,
    off_a: Pos2,
    off_b: Pos2,
    label_pos: Pos2,
    label: String,
}

struct AxisTip {
    pos: Pos2,
    label: &'static str,
    c: Color32,
}

pub struct RenderOpts {
    pub mode: ViewMode,
    pub grid: bool,
    pub axes: bool,
    pub dims: bool,
    pub light_az: f32, // degrés
    pub intensity: f32,
    pub dim_labels: Option<[String; 3]>,
}

impl Default for RenderOpts {
    fn default() -> Self {
        Self {
            mode: ViewMode::Edges,
            grid: true,
            axes: true,
            dims: false,
            light_az: 35.0,
            intensity: 1.0,
            dim_labels: None,
        }
    }
}

fn clip_line(a: [f32; 3], b: [f32; 3], near: f32) -> Option<([f32; 3], [f32; 3])> {
    let (za, zb) = (a[2], b[2]);
    if za < near && zb < near {
        return None;
    }
    if za >= near && zb >= near {
        return Some((a, b));
    }
    let t = (near - za) / (zb - za);
    let m = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, near];
    if za < near {
        Some((m, b))
    } else {
        Some((a, m))
    }
}

fn clip_tri(v: [[f32; 3]; 3], near: f32) -> Vec<[f32; 3]> {
    let mut out: Vec<[f32; 3]> = Vec::with_capacity(4);
    for i in 0..3 {
        let a = v[i];
        let b = v[(i + 1) % 3];
        let ain = a[2] >= near;
        let bin = b[2] >= near;
        if ain {
            out.push(a);
        }
        if ain != bin {
            let t = (near - a[2]) / (b[2] - a[2]);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, near]);
        }
    }
    out
}

fn quad_line(a: Pos2, b: Pos2, w: f32, c: Color32, d: f32) -> Prim {
    let dir = b - a;
    let len = dir.length().max(1e-6);
    let n = vec2(-dir.y, dir.x) / len * (w * 0.5);
    Prim::Quad {
        d,
        p: [a + n, b + n, b - n, a - n],
        c,
    }
}

fn shade(n: [f32; 3], view: [f32; 3], o: &RenderOpts) -> Color32 {
    let az = o.light_az.to_radians();
    let el = 0.62f32;
    let key = [az.cos() * el.cos(), az.sin() * el.cos(), el.sin()];
    let fill_az = az + 2.6;
    let fill = [fill_az.cos() * 0.94, fill_az.sin() * 0.94, 0.34];
    let kd = dot3(n, key).max(0.0) * o.intensity;
    let fd = dot3(n, fill).max(0.0) * 0.35;
    let hemi = 0.5 + 0.5 * n[2];
    let amb = [
        0.16 + (0.30 - 0.16) * hemi,
        0.15 + (0.34 - 0.15) * hemi,
        0.18 + (0.42 - 0.18) * hemi,
    ];
    let rim = (1.0 - dot3(n, view).abs()).powi(2) * 0.30;
    let albedo = [0.60f32, 0.66, 0.75];
    let r = albedo[0] * (amb[0] + kd * 1.00 + fd * 0.55) + rim * 0.18;
    let g = albedo[1] * (amb[1] + kd * 0.96 + fd * 0.65) + rim * 0.85;
    let b = albedo[2] * (amb[2] + kd * 0.90 + fd * 0.90) + rim * 0.78;
    let cv = |x: f32| (x.clamp(0.0, 1.0).powf(0.85) * 255.0) as u8;
    Color32::from_rgb(cv(r), cv(g), cv(b))
}

fn nice_step(raw: f32) -> f32 {
    let p = 10f32.powf(raw.log10().floor());
    let m = raw / p;
    let f = if m < 1.5 {
        1.0
    } else if m < 3.5 {
        2.0
    } else if m < 7.5 {
        5.0
    } else {
        10.0
    };
    f * p
}

fn build(
    cam: &Cam,
    rect: Rect,
    data: &DisplayData,
    o: &RenderOpts,
) -> (Vec<Prim>, Vec<DimAnn>, Vec<AxisTip>) {
    let b = Basis::new(cam, rect);
    let r = data.radius;
    let mut prims: Vec<Prim> = Vec::with_capacity(data.tri_count + 4096);
    let mut dims = Vec::new();
    let mut tips = Vec::new();

    let push_world_line =
        |prims: &mut Vec<Prim>, a: [f32; 3], bb: [f32; 3], w: f32, c: Color32, bias: f32| {
            if let Some((ca, cb)) = clip_line(b.to_cam(a), b.to_cam(bb), b.near) {
                if let (Some((pa, za)), Some((pb, zb))) = (b.proj_cam(ca), b.proj_cam(cb)) {
                    prims.push(quad_line(pa, pb, w, c, (za + zb) * 0.5 - bias));
                }
            }
        };

    // Ombre au sol (éventail doux).
    {
        let gz = data.min[2] - r * 0.02;
        let center = [data.center[0], data.center[1], gz];
        if let Some((pc, dc)) = b.project(center) {
            let n = 40;
            let mut ring = Vec::with_capacity(n);
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                let wp = [
                    center[0] + r * 0.95 * a.cos(),
                    center[1] + r * 0.95 * a.sin(),
                    gz,
                ];
                ring.push(b.project(wp).map(|(p, _)| p).unwrap_or(pc));
            }
            for i in 0..n {
                prims.push(Prim::Tri {
                    d: dc + r * 2.0,
                    p: [pc, ring[i], ring[(i + 1) % n]],
                    c: Color32::from_black_alpha(0),
                });
            }
            // centre sombre via petit disque de triangles
            for i in 0..n {
                let mid_a = ring[i].lerp(pc, 0.55);
                let mid_b = ring[(i + 1) % n].lerp(pc, 0.55);
                prims.push(Prim::Tri {
                    d: dc + r * 1.9,
                    p: [pc, mid_a, mid_b],
                    c: Color32::from_black_alpha(70),
                });
            }
        }
    }

    // Grille au sol.
    if o.grid {
        let gz = data.min[2] - r * 0.02;
        let step = nice_step(r * 2.0 / 8.0);
        let ext = r * 2.2;
        let x0 = (data.center[0] - ext).floor();
        let x1 = (data.center[0] + ext).ceil();
        let y0 = (data.center[1] - ext).floor();
        let y1 = (data.center[1] + ext).ceil();
        let mut x = (x0 / step).floor() * step;
        while x <= x1 {
            let c = if (x - data.center[0]).abs() < step * 0.01 {
                alpha(TEAL, 55)
            } else {
                alpha(BORDER, 110)
            };
            push_world_line(&mut prims, [x, y0, gz], [x, y1, gz], 1.0, c, 0.0);
            x += step;
        }
        let mut y = (y0 / step).floor() * step;
        while y <= y1 {
            let c = if (y - data.center[1]).abs() < step * 0.01 {
                alpha(TEAL, 55)
            } else {
                alpha(BORDER, 110)
            };
            push_world_line(&mut prims, [x0, y, gz], [x1, y, gz], 1.0, c, 0.0);
            y += step;
        }
    }

    match &data.kind {
        DisplayKind::Mesh {
            pos,
            tris,
            normals,
            feature_edges,
            all_edges,
            cull,
        } => {
            let bias = r * 0.002;
            for (ti, t) in tris.iter().enumerate() {
                let (wa, wb, wc) = (pos[t[0] as usize], pos[t[1] as usize], pos[t[2] as usize]);
                let mut n = normals[ti];
                let center = scale3(add3(add3(wa, wb), wc), 1.0 / 3.0);
                let view = norm3(sub3(b.eye, center));
                let facing = dot3(n, view);
                if *cull && facing <= 0.0 {
                    continue;
                }
                if facing < 0.0 {
                    n = scale3(n, -1.0);
                }
                let cv = [b.to_cam(wa), b.to_cam(wb), b.to_cam(wc)];
                if cv[0][2] < b.near && cv[1][2] < b.near && cv[2][2] < b.near {
                    continue;
                }
                let clipped = clip_tri(cv, b.near);
                if clipped.len() < 3 {
                    continue;
                }
                let color = match o.mode {
                    ViewMode::Solid | ViewMode::Edges => shade(n, view, o),
                    ViewMode::Wire => alpha(TEAL, 10),
                    ViewMode::Xray => alpha(BLUE, 22),
                };
                let pts: Vec<(Pos2, f32)> = clipped.iter().filter_map(|p| b.proj_cam(*p)).collect();
                if pts.len() < 3 {
                    continue;
                }
                let d = pts.iter().map(|(_, z)| z).sum::<f32>() / pts.len() as f32;
                for k in 1..pts.len() - 1 {
                    prims.push(Prim::Tri {
                        d,
                        p: [pts[0].0, pts[k].0, pts[k + 1].0],
                        c: color,
                    });
                }
            }
            let edge_color = |kind: u8| -> (Color32, f32) {
                match o.mode {
                    ViewMode::Solid => (Color32::TRANSPARENT, 0.0),
                    ViewMode::Edges => {
                        if kind == 2 {
                            (alpha(AMBER, 230), 1.5)
                        } else {
                            (Color32::from_rgba_unmultiplied(10, 14, 22, 210), 1.1)
                        }
                    }
                    ViewMode::Wire | ViewMode::Xray => {
                        if kind == 2 {
                            (alpha(AMBER, 240), 1.5)
                        } else {
                            (alpha(TEAL, 200), 1.1)
                        }
                    }
                }
            };
            if o.mode != ViewMode::Solid {
                for &(a, bb, kind) in feature_edges {
                    let (c, w) = edge_color(kind);
                    push_world_line(&mut prims, pos[a as usize], pos[bb as usize], w, c, bias);
                }
            }
            if o.mode == ViewMode::Wire && all_edges.len() <= 40_000 {
                for &(a, bb) in all_edges {
                    push_world_line(
                        &mut prims,
                        pos[a as usize],
                        pos[bb as usize],
                        0.8,
                        alpha(TEAL, 90),
                        bias,
                    );
                }
            }
        }
        DisplayKind::Points { pts, z_range, .. } => {
            let zr = (z_range.1 - z_range.0).max(1e-6);
            for p in pts {
                if let Some((sp, z)) = b.project(*p) {
                    let t = ((p[2] - z_range.0) / zr).clamp(0.0, 1.0);
                    let c = if t < 0.5 {
                        mix(TEAL, BLUE, t * 2.0)
                    } else {
                        mix(BLUE, VIOLET, (t - 0.5) * 2.0)
                    };
                    let s = (rect.height() * 0.004 * (cam.dist / z)).clamp(1.2, 4.0);
                    prims.push(Prim::Quad {
                        d: z,
                        p: [
                            sp + vec2(-s, -s),
                            sp + vec2(s, -s),
                            sp + vec2(s, s),
                            sp + vec2(-s, s),
                        ],
                        c: alpha(c, 220),
                    });
                }
            }
        }
    }

    // Boîte englobante en pointillés + cotes.
    if o.dims {
        let mn = data.min;
        let mx = data.max;
        let corners = [
            [mn[0], mn[1], mn[2]],
            [mx[0], mn[1], mn[2]],
            [mx[0], mx[1], mn[2]],
            [mn[0], mx[1], mn[2]],
            [mn[0], mn[1], mx[2]],
            [mx[0], mn[1], mx[2]],
            [mx[0], mx[1], mx[2]],
            [mn[0], mx[1], mx[2]],
        ];
        let edges = [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ];
        for (i, j) in edges {
            let a = corners[i];
            let bb = corners[j];
            let len = (sub3(bb, a)).iter().map(|v| v * v).sum::<f32>().sqrt();
            let dash = (r * 0.035).max(len / 60.0);
            let n = ((len / (dash * 2.0)).ceil() as usize).clamp(1, 40);
            for k in 0..n {
                let t0 = k as f32 / n as f32;
                let t1 = (k as f32 + 0.5) / n as f32;
                let pa = add3(a, scale3(sub3(bb, a), t0));
                let pb = add3(a, scale3(sub3(bb, a), t1));
                push_world_line(&mut prims, pa, pb, 1.0, alpha(TEXT_3, 85), r * 0.001);
            }
        }
        if let Some(labels) = &o.dim_labels {
            let center_proj = b
                .project(data.center)
                .map(|(p, _)| p)
                .unwrap_or(rect.center());
            let dim_edges = [
                (corners[0], corners[1]),
                (corners[1], corners[2]),
                (corners[2], corners[6]),
            ];
            for (k, (a, bb)) in dim_edges.iter().enumerate() {
                if let (Some((pa, _)), Some((pb, _))) = (b.project(*a), b.project(*bb)) {
                    let dir = pb - pa;
                    let len = dir.length().max(1e-6);
                    let dir = dir / len;
                    let perp = vec2(-dir.y, dir.x);
                    let mid = pa + (pb - pa) * 0.5;
                    let sign = if perp.dot(mid - center_proj) >= 0.0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let off = perp * sign * 30.0;
                    dims.push(DimAnn {
                        a: pa,
                        b: pb,
                        off_a: pa + off,
                        off_b: pb + off,
                        label_pos: mid + off + perp * sign * 14.0,
                        label: labels[k].clone(),
                    });
                }
            }
        }
    }

    // Axes au coin de la boîte englobante.
    if o.axes {
        let origin = data.min;
        let len = r * 0.55;
        let axes = [
            ([len, 0.0, 0.0], AXIS_X, "X"),
            ([0.0, len, 0.0], AXIS_Y, "Y"),
            ([0.0, 0.0, len], AXIS_Z, "Z"),
        ];
        for (d, c, label) in axes {
            let tip = add3(origin, d);
            push_world_line(&mut prims, origin, tip, 2.0, c, r * 0.004);
            if let Some((p, _)) = b.project(tip) {
                let dir = b
                    .project(add3(tip, scale3(d, 0.08)))
                    .map(|(q, _)| q)
                    .unwrap_or(p + vec2(8.0, 0.0));
                let dd = (dir - p).normalized_or(vec2(8.0, 0.0));
                tips.push(AxisTip {
                    pos: p + dd * 12.0,
                    label,
                    c,
                });
            }
        }
    }

    (prims, dims, tips)
}

trait NormOr {
    fn normalized_or(self, fallback: egui::Vec2) -> egui::Vec2;
}
impl NormOr for egui::Vec2 {
    fn normalized_or(self, fallback: egui::Vec2) -> egui::Vec2 {
        if self.length() > 1e-6 {
            self.normalized()
        } else {
            fallback.normalized()
        }
    }
}

fn emit_mesh(p: &Painter, rect: Rect, mut prims: Vec<Prim>) {
    prims.sort_unstable_by(|a, b| b.depth().total_cmp(&a.depth()));
    let mut mesh = egui::Mesh::default();
    mesh.vertices.reserve(prims.len() * 4);
    mesh.indices.reserve(prims.len() * 6);
    for prim in prims {
        let base = mesh.vertices.len() as u32;
        match prim {
            Prim::Tri { p, c, .. } => {
                for pos in p {
                    mesh.vertices.push(egui::epaint::Vertex {
                        pos,
                        uv: Pos2::ZERO,
                        color: c,
                    });
                }
                mesh.indices.extend_from_slice(&[base, base + 1, base + 2]);
            }
            Prim::Quad { p, c, .. } => {
                for pos in p {
                    mesh.vertices.push(egui::epaint::Vertex {
                        pos,
                        uv: Pos2::ZERO,
                        color: c,
                    });
                }
                mesh.indices.extend_from_slice(&[
                    base,
                    base + 1,
                    base + 2,
                    base,
                    base + 2,
                    base + 3,
                ]);
            }
        }
    }
    p.with_clip_rect(rect).add(Shape::mesh(mesh));
}

fn paint_bg(p: &Painter, rect: Rect) {
    let n = 48;
    let top = Color32::from_rgb(11, 16, 28);
    let bottom = Color32::from_rgb(13, 21, 38);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let y0 = rect.top() + rect.height() * t;
        let y1 = rect.top() + rect.height() * (t + 1.0 / n as f32) + 0.5;
        p.rect_filled(
            Rect::from_min_max(pos2(rect.left(), y0), pos2(rect.right(), y1)),
            Rounding::ZERO,
            mix(top, bottom, t),
        );
    }
    // Halo teal diffus derrière le modèle.
    let gc = rect.center() - vec2(0.0, rect.height() * 0.08);
    for k in (0..18).rev() {
        let rr = rect.height() * 0.65 * (k as f32 + 1.0) / 18.0;
        p.circle_filled(gc, rr, alpha(TEAL, 2));
    }
    // Grille de points écran (texture d'atelier).
    let step = 26.0;
    let mut y = rect.top() + 13.0;
    while y < rect.bottom() {
        let mut x = rect.left() + 13.0;
        while x < rect.right() {
            p.rect_filled(
                Rect::from_min_size(pos2(x, y), vec2(1.2, 1.2)),
                Rounding::ZERO,
                alpha(TEXT_3, 16),
            );
            x += step;
        }
        y += step;
    }
}

fn draw_dims(p: &Painter, dims: &[DimAnn]) {
    for d in dims {
        let ext = Stroke::new(1.0_f32, alpha(TEXT_3, 110));
        p.line_segment([d.a, d.off_a], ext);
        p.line_segment([d.b, d.off_b], ext);
        let main = Stroke::new(1.2_f32, TEXT_2);
        p.line_segment([d.off_a, d.off_b], main);
        let dir = (d.off_b - d.off_a).normalized_or(vec2(1.0, 0.0));
        let perp = vec2(-dir.y, dir.x) * 4.0;
        p.line_segment([d.off_a - perp, d.off_a + perp], main);
        p.line_segment([d.off_b - perp, d.off_b + perp], main);
        pill(p, d.label_pos, &d.label, FontId::monospace(11.0), TEXT);
    }
}

fn draw_gizmo(p: &Painter, rect: Rect, cam: &Cam) {
    let b = Basis::new(
        cam,
        Rect::from_min_size(rect.min, vec2(rect.width(), rect.height())),
    );
    let center = rect.left_bottom() + vec2(46.0, -46.0);
    let axes = [
        ([1.0, 0.0, 0.0], AXIS_X, "X"),
        ([0.0, 1.0, 0.0], AXIS_Y, "Y"),
        ([0.0, 0.0, 1.0], AXIS_Z, "Z"),
    ];
    let mut order: Vec<(f32, usize)> = axes
        .iter()
        .enumerate()
        .map(|(i, (d, _, _))| (dot3(*d, b.fwd), i))
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    p.circle_filled(center, 34.0, alpha(BG, 140));
    p.circle_stroke(center, 34.0, Stroke::new(1.0_f32, alpha(BORDER, 120)));
    for (_, i) in order {
        let (d, c, label) = axes[i];
        let v = vec2(dot3(d, b.right), -dot3(d, b.up)) * 24.0;
        p.line_segment([center, center + v], Stroke::new(2.0_f32, c));
        p.circle_filled(center + v, 7.0, BG);
        p.circle_stroke(center + v, 7.0, Stroke::new(1.2_f32, c));
        p.text(
            center + v,
            Align2::CENTER_CENTER,
            label,
            FontId::monospace(9.0),
            c,
        );
    }
}

pub fn render_scene(
    p: &Painter,
    rect: Rect,
    cam: &Cam,
    data: Option<&DisplayData>,
    o: &RenderOpts,
) {
    paint_bg(p, rect);
    let Some(data) = data else { return };
    let (prims, dims, tips) = build(cam, rect, data, o);
    emit_mesh(p, rect, prims);
    let pc = p.with_clip_rect(rect);
    draw_dims(&pc, &dims);
    for t in tips {
        pc.text(
            t.pos,
            Align2::CENTER_CENTER,
            t.label,
            FontId::monospace(11.0),
            t.c,
        );
    }
    if o.axes {
        draw_gizmo(&pc, rect, cam);
    }
}

// ---------------------------------------------------------------------------
// Export SVG de la vue courante
// ---------------------------------------------------------------------------

fn hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

pub fn export_svg(cam: &Cam, data: &DisplayData, o: &RenderOpts, name: &str) -> String {
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0));
    let (mut prims, dims, tips) = build(cam, rect, data, o);
    prims.sort_unstable_by(|a, b| b.depth().total_cmp(&a.depth()));
    let mut s = String::with_capacity(prims.len() * 100 + 2048);
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1200 800\" width=\"1200\" height=\"800\">\n");
    s.push_str("<defs><linearGradient id=\"bg\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">");
    s.push_str(
        "<stop offset=\"0\" stop-color=\"#0b101c\"/><stop offset=\"1\" stop-color=\"#0d1526\"/>",
    );
    s.push_str("</linearGradient></defs>\n");
    s.push_str("<rect width=\"1200\" height=\"800\" fill=\"url(#bg)\"/>\n");
    let pts_str = |pts: &[Pos2]| -> String {
        pts.iter()
            .map(|p| format!("{:.1},{:.1}", p.x, p.y))
            .collect::<Vec<_>>()
            .join(" ")
    };
    for prim in &prims {
        match prim {
            Prim::Tri { p, c, .. } => {
                s.push_str(&format!(
                    "<polygon points=\"{}\" fill=\"{}\" fill-opacity=\"{:.3}\"/>\n",
                    pts_str(p),
                    hex(*c),
                    c.a() as f32 / 255.0
                ));
            }
            Prim::Quad { p, c, .. } => {
                s.push_str(&format!(
                    "<polygon points=\"{}\" fill=\"{}\" fill-opacity=\"{:.3}\"/>\n",
                    pts_str(p),
                    hex(*c),
                    c.a() as f32 / 255.0
                ));
            }
        }
    }
    for d in &dims {
        s.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#a7b1c7\" stroke-width=\"1.2\"/>\n",
            d.off_a.x, d.off_a.y, d.off_b.x, d.off_b.y));
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#e9edf6\" font-family=\"monospace\" font-size=\"13\" text-anchor=\"middle\">{}</text>\n",
            d.label_pos.x, d.label_pos.y, d.label));
    }
    for t in &tips {
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-family=\"monospace\" font-size=\"13\" text-anchor=\"middle\">{}</text>\n",
            t.pos.x, t.pos.y, hex(t.c), t.label));
    }
    s.push_str(&format!(
        "<text x=\"24\" y=\"776\" fill=\"#6b7690\" font-family=\"sans-serif\" font-size=\"13\">Formetric — {} (vue exportée)</text>\n",
        name
    ));
    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_centre() {
        let cam = Cam {
            yaw: 0.8,
            pitch: 0.5,
            dist: 100.0,
            target: [0.0; 3],
        };
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
        let b = Basis::new(&cam, rect);
        let (p, z) = b.project(cam.target).unwrap();
        assert!((p.x - 400.0).abs() < 0.5);
        assert!((p.y - 300.0).abs() < 0.5);
        assert!((z - 100.0).abs() < 0.5);
    }

    #[test]
    fn clipping_plan_proche() {
        let v = [[0.0, 0.0, -1.0], [1.0, 0.0, 2.0], [0.0, 1.0, 2.0]];
        let out = clip_tri(v, 0.1);
        assert_eq!(out.len(), 4);
        assert!(out.iter().all(|p| p[2] >= 0.1 - 1e-6));
        assert!(clip_line([0.0, 0.0, -1.0], [0.0, 0.0, -2.0], 0.1).is_none());
    }

    #[test]
    fn preparation_et_svg() {
        let mesh = formetric_core::demo::mesh(formetric_core::demo::DemoKind::Gear);
        let data = prepare(&Geometry::Mesh(mesh), 45_000);
        assert!(data.tri_count > 0);
        assert!(data.radius > 10.0);
        let cam = Cam {
            dist: fit_dist(data.radius),
            target: data.center,
            ..Default::default()
        };
        let svg = export_svg(&cam, &data, &RenderOpts::default(), "test");
        assert!(svg.contains("<svg"));
        assert!(svg.contains("<polygon"));
        assert!(svg.contains("Formetric"));
    }
}
