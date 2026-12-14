//! Analyse dimensionnelle avec statut de fiabilité explicite pour chaque mesure.
//! Rien n'est inventé : une mesure est Exacte, Approximative ou Indisponible,
//! toujours accompagnée d'une note compréhensible.

use serde::{Deserialize, Serialize};

use crate::formats::step::StepData;
use crate::math::V3;
use crate::mesh::Mesh;
use crate::units::Unit;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Exact,
    Approx,
    Unavailable,
}

impl Status {
    pub fn label_fr(self) -> &'static str {
        match self {
            Status::Exact => "Exacte",
            Status::Approx => "Approximation",
            Status::Unavailable => "Indisponible",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Measure {
    pub value: Option<f64>,
    pub status: Status,
    pub note: String,
}

impl Measure {
    pub fn exact(v: f64, note: &str) -> Self {
        Self {
            value: Some(v),
            status: Status::Exact,
            note: note.into(),
        }
    }
    pub fn approx(v: f64, note: &str) -> Self {
        Self {
            value: Some(v),
            status: Status::Approx,
            note: note.into(),
        }
    }
    pub fn unavailable(note: &str) -> Self {
        Self {
            value: None,
            status: Status::Unavailable,
            note: note.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reliability {
    High,
    Medium,
    Low,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Analysis {
    /// Longueur (X), largeur (Y), hauteur (Z).
    pub dims: [Measure; 3],
    pub volume: Measure,
    pub surface: Measure,
    pub parts: Measure,
    pub triangles: Option<u64>,
    pub vertices: Option<u64>,
    pub watertight: Option<bool>,
    pub boundary_edges: Option<u64>,
    pub non_manifold_edges: Option<u64>,
    pub components: Option<u64>,
    pub unit: Unit,
    pub unit_is_assumed: bool,
    pub reliability: Reliability,
    pub warnings: Vec<String>,
    pub bbox: Option<[[f64; 3]; 2]>,
}

pub fn analyze_mesh(mesh: &Mesh, unit: Unit, unit_is_assumed: bool) -> Analysis {
    let mut warnings = Vec::new();
    let n_tri = mesh.triangles.len() as u64;
    if n_tri == 0 {
        let m = Measure::unavailable("Le maillage ne contient aucun triangle exploitable.");
        return Analysis {
            dims: [m.clone(), m.clone(), m.clone()],
            volume: m.clone(),
            surface: m.clone(),
            parts: m,
            triangles: Some(0),
            vertices: Some(0),
            watertight: None,
            boundary_edges: None,
            non_manifold_edges: None,
            components: Some(0),
            unit,
            unit_is_assumed,
            reliability: Reliability::Low,
            warnings: vec!["Aucun triangle exploitable dans ce fichier.".into()],
            bbox: None,
        };
    }
    let (mn, mx) = mesh.bounds().unwrap();
    let d = mx.sub(mn);
    let adj = mesh.adjacency();
    let comps = mesh.components() as u64;

    // Volume par tétraèdres signés (théorème de la divergence), en f64.
    let mut vol6 = 0.0f64;
    let mut area = 0.0f64;
    for t in &mesh.triangles {
        let a = V3::from_arr(mesh.positions[t[0] as usize]);
        let b = V3::from_arr(mesh.positions[t[1] as usize]);
        let c = V3::from_arr(mesh.positions[t[2] as usize]);
        // Translate the tetrahedra to the local bounding-box origin. This
        // leaves a closed-mesh volume unchanged and reduces cancellation for
        // parts whose global coordinates are large compared with their size.
        let a = a.sub(mn);
        let b = b.sub(mn);
        let c = c.sub(mn);
        vol6 += a.dot(b.cross(c));
        area += b.sub(a).cross(c.sub(a)).len() * 0.5;
    }
    let mut volume = vol6 / 6.0;
    if volume < 0.0 {
        warnings.push(
            "L'orientation des facettes est inversée dans le fichier ; la valeur du volume a été corrigée.".into(),
        );
        volume = volume.abs();
    }

    let closed = adj.boundary == 0 && adj.non_manifold == 0;
    let edge_count = adj.edges.len().max(1) as f64;
    let boundary_ratio = adj.boundary as f64 / edge_count;

    let vol_measure = if closed && adj.inconsistent == 0 {
        Measure::exact(
            volume,
            "Le maillage est fermé et cohérent : le volume est calculé de façon fiable.",
        )
    } else {
        Measure::unavailable(&format!(
            "Le maillage est ouvert ou orienté de façon incohérente ({} arête(s) libre(s), {} arête(s) non-manifold, {} incohérence(s) d'orientation) : aucun volume n'est présenté.",
            adj.boundary, adj.non_manifold, adj.inconsistent
        ))
    };

    let reliability = if closed && adj.inconsistent == 0 {
        Reliability::High
    } else if adj.non_manifold == 0 && boundary_ratio < 0.02 {
        Reliability::Medium
    } else {
        Reliability::Low
    };

    if adj.inconsistent > 0 && closed {
        warnings.push(format!(
            "{} arête(s) ont des facettes orientées dans le même sens : orientation localement incohérente.",
            adj.inconsistent
        ));
    }
    if adj.non_manifold > 0 {
        warnings.push(format!(
            "{} arête(s) partagée(s) par plus de deux facettes (géométrie non standard).",
            adj.non_manifold
        ));
    }
    if mesh.dropped_degenerate > 0 {
        warnings.push(format!(
            "{} facette(s) dégénérée(s) ignorée(s).",
            mesh.dropped_degenerate
        ));
    }

    let dim_note =
        "Mesurée directement sur la géométrie du fichier (boîte englobante, axes X / Y / Z).";
    Analysis {
        dims: [
            Measure::exact(d.x, dim_note),
            Measure::exact(d.y, dim_note),
            Measure::exact(d.z, dim_note),
        ],
        volume: vol_measure,
        surface: Measure::exact(area, "Somme des facettes : exacte pour ce maillage (une surface CAO lisse peut différer légèrement)."),
        parts: Measure::exact(comps as f64, "Composantes connexes du maillage : morceaux séparés les uns des autres."),
        triangles: Some(n_tri),
        vertices: Some(mesh.positions.len() as u64),
        watertight: Some(closed),
        boundary_edges: Some(adj.boundary as u64),
        non_manifold_edges: Some(adj.non_manifold as u64),
        components: Some(comps),
        unit, unit_is_assumed, reliability, warnings,
        bbox: Some([[mn.x, mn.y, mn.z], [mx.x, mx.y, mx.z]]),
    }
}

pub fn analyze_step(step: &StepData) -> Analysis {
    let mut warnings = step.warnings.clone();
    warnings.push(
        "Import STEP V1 : structure du fichier et enveloppe approximative. Le maillage des surfaces (noyau B-rep) est prévu pour la V2.".into(),
    );
    let dims = match step.bounds {
        Some((mn, mx)) => {
            let d = mx.sub(mn);
            let note = "Enveloppe estimée à partir des points de contrôle du fichier : la taille réelle peut être légèrement inférieure.";
            [
                Measure::approx(d.x, note),
                Measure::approx(d.y, note),
                Measure::approx(d.z, note),
            ]
        }
        None => {
            let note =
                "Aucun point de contrôle exploitable : l'encombrement ne peut pas être estimé.";
            [
                Measure::unavailable(note),
                Measure::unavailable(note),
                Measure::unavailable(note),
            ]
        }
    };
    let parts = if step.assembly_links > 0 {
        Measure::approx(step.assembly_links as f64,
            "Assemblage détecté : nombre de liens d'assemblage entre composants (approximation du nombre de pièces).")
    } else if step.solids > 0 {
        Measure::exact(
            step.solids as f64,
            "Nombre d'entités solides déclarées dans le fichier STEP.",
        )
    } else {
        Measure::unavailable("Aucune entité solide détectée dans ce fichier.")
    };
    let reliability = if step.bounds.is_some() {
        Reliability::Medium
    } else {
        Reliability::Low
    };
    Analysis {
        dims,
        volume: Measure::unavailable(
            "Le volume d'un STEP nécessite le noyau géométrique B-rep (prévu en V2).",
        ),
        surface: Measure::unavailable(
            "La surface d'un STEP nécessite le noyau géométrique B-rep (prévu en V2).",
        ),
        parts,
        triangles: None,
        vertices: if step.vertex_points > 0 {
            Some(step.vertex_points)
        } else {
            None
        },
        watertight: None,
        boundary_edges: None,
        non_manifold_edges: None,
        components: None,
        unit: step.unit,
        unit_is_assumed: step.unit == Unit::Unknown,
        reliability,
        warnings,
        bbox: step.bounds.map(|(a, b)| [[a.x, a.y, a.z], [b.x, b.y, b.z]]),
    }
}
