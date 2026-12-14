//! Modèles de démonstration générés proceduralement (maillages fermés, valides).

use crate::error::Result;
use crate::formats::stl::write_binary_stl;
use crate::mesh::Mesh;

const TAU: f32 = std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DemoKind {
    Gear,
    Bracket,
}

impl DemoKind {
    pub fn file_name(self) -> &'static str {
        match self {
            DemoKind::Gear => "engrenage_demo.stl",
            DemoKind::Bracket => "equerre_demo.stl",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            DemoKind::Gear => "Engrenage de démonstration",
            DemoKind::Bracket => "Équerre de démonstration",
        }
    }
}

/// Engrenage : couronne dentée avec alésage central. Maillage fermé.
/// Dimensions : Ø extérieur ≈ 88 mm, alésage Ø 28 mm, hauteur 12 mm.
pub fn gear_soup() -> Vec<[[f32; 3]; 3]> {
    let teeth = 14usize;
    let n = teeth * 8;
    let root = 36.0f32;
    let tip = 44.0;
    let hole = 14.0;
    let h = 12.0;
    let rad = |i: usize| {
        let ph = i % 8;
        if (2..=5).contains(&ph) {
            tip
        } else {
            root
        }
    };
    let pt = |i: usize, r: f32, z: f32| {
        let a = (i % n) as f32 / n as f32 * TAU;
        [r * a.cos(), r * a.sin(), z]
    };
    let mut s = Vec::with_capacity(n * 8);
    for i in 0..n {
        let j = (i + 1) % n;
        let (ri, rj) = (rad(i), rad(j));
        let it = pt(i, hole, h);
        let jt = pt(j, hole, h);
        let ot = pt(i, ri, h);
        let otj = pt(j, rj, h);
        let ib = pt(i, hole, 0.0);
        let jb = pt(j, hole, 0.0);
        let ob = pt(i, ri, 0.0);
        let obj = pt(j, rj, 0.0);
        // Dessus (+Z)
        s.push([it, ot, otj]);
        s.push([it, otj, jt]);
        // Dessous (−Z)
        s.push([ib, obj, ob]);
        s.push([ib, jb, obj]);
        // Paroi extérieure (normale sortante)
        s.push([ob, obj, otj]);
        s.push([ob, otj, ot]);
        // Alésage (normale vers l'axe)
        s.push([ib, it, jt]);
        s.push([ib, jt, jb]);
    }
    s
}

/// Équerre en L : base 60 × 20 mm, bras 20 × 60 mm, épaisseur 12 mm.
/// Volume exact attendu : 24 000 mm³. Maillage fermé.
pub fn bracket_soup() -> Vec<[[f32; 3]; 3]> {
    let h = 12.0f32;
    let p = |x: f32, y: f32, z: f32| [x, y, z];
    let mut s = Vec::new();
    // Faces supérieure/inférieure découpées en 3 rectangles compatibles
    // (A1 : 0..20 × 0..20, A2 : 20..60 × 0..20, B : 0..20 × 20..60).
    let rects = [
        (0.0, 0.0, 20.0, 20.0),
        (20.0, 0.0, 60.0, 20.0),
        (0.0, 20.0, 20.0, 60.0),
    ];
    for (x0, y0, x1, y1) in rects {
        // Dessus (+Z)
        s.push([p(x0, y0, h), p(x1, y0, h), p(x1, y1, h)]);
        s.push([p(x0, y0, h), p(x1, y1, h), p(x0, y1, h)]);
        // Dessous (−Z)
        s.push([p(x0, y0, 0.0), p(x1, y1, 0.0), p(x1, y0, 0.0)]);
        s.push([p(x0, y0, 0.0), p(x0, y1, 0.0), p(x1, y1, 0.0)]);
    }
    // Parois du contour en L (CCW vu de dessus → normale sortante).
    let poly = [
        (0.0, 0.0),
        (20.0, 0.0),
        (60.0, 0.0),
        (60.0, 20.0),
        (20.0, 20.0),
        (20.0, 60.0),
        (0.0, 60.0),
        (0.0, 20.0),
    ];
    for i in 0..poly.len() {
        let (ax, ay) = poly[i];
        let (bx, by) = poly[(i + 1) % poly.len()];
        let ab = p(ax, ay, 0.0);
        let bb = p(bx, by, 0.0);
        let at = p(ax, ay, h);
        let bt = p(bx, by, h);
        s.push([ab, bb, bt]);
        s.push([ab, bt, at]);
    }
    s
}

pub fn soup(kind: DemoKind) -> Vec<[[f32; 3]; 3]> {
    match kind {
        DemoKind::Gear => gear_soup(),
        DemoKind::Bracket => bracket_soup(),
    }
}

pub fn mesh(kind: DemoKind) -> Mesh {
    Mesh::from_soup(soup(kind), 1e-6, &mut |_| true).expect("maillage de démonstration valide")
}

/// Écrit le fichier STL de démonstration s'il n'existe pas, renvoie son chemin.
pub fn ensure_file(dir: &std::path::Path, kind: DemoKind) -> Result<std::path::PathBuf> {
    let demo_dir = dir.join("demo");
    let path = demo_dir.join(kind.file_name());
    crate::history::write_if_missing(&path, &write_binary_stl(&soup(kind)))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::analyze_mesh;
    use crate::units::Unit;

    #[test]
    fn engrenage_ferme_et_coherent() {
        let m = mesh(DemoKind::Gear);
        let a = analyze_mesh(&m, Unit::Mm, true);
        assert_eq!(a.watertight, Some(true));
        let v = a.volume.value.unwrap();
        let h = 12.0;
        let vmin = std::f64::consts::PI * (36.0 * 36.0 - 14.0 * 14.0) * h;
        let vmax = std::f64::consts::PI * (44.0 * 44.0 - 14.0 * 14.0) * h;
        assert!(
            v > vmin && v < vmax,
            "volume {} hors bornes [{}, {}]",
            v,
            vmin,
            vmax
        );
    }

    #[test]
    fn equerre_volume_exact() {
        let m = mesh(DemoKind::Bracket);
        let a = analyze_mesh(&m, Unit::Mm, true);
        assert_eq!(a.watertight, Some(true));
        assert!((a.volume.value.unwrap() - 24000.0).abs() < 1e-6);
    }
}
