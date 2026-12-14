//! Génération de rapports : Markdown, JSON, résumé texte. 100 % Rust.

use crate::analysis::{Analysis, Measure, Status};
use crate::model::{Format, Geometry, LoadedModel};
use crate::units::{self, Unit};

fn status_fr(s: Status) -> &'static str {
    s.label_fr()
}

fn measure_line(m: &Measure, unit_suffix: &str) -> String {
    match m.value {
        Some(v) => format!(
            "{} {} — **{}**",
            units::fmt_num(v, 2),
            unit_suffix,
            status_fr(m.status)
        ),
        None => format!("— — **{}**", status_fr(m.status)),
    }
}

fn date_now() -> String {
    chrono::Local::now().format("%d/%m/%Y à %H:%M").to_string()
}

pub fn markdown(model: &LoadedModel) -> String {
    let a = &model.analysis;
    let u = a.unit;
    let mut s = String::new();
    s.push_str(&format!("# Rapport d'analyse — {}\n\n", model.info.name));
    s.push_str(&format!(
        "Généré le {} par **Formetric v{}** (moteur 100 % Rust).\n\n",
        date_now(),
        env!("CARGO_PKG_VERSION")
    ));
    s.push_str("## Fichier\n\n| Propriété | Valeur |\n|---|---|\n");
    s.push_str(&format!("| Nom | {} |\n", model.info.name));
    s.push_str(&format!("| Chemin | `{}` |\n", model.info.path.display()));
    s.push_str(&format!("| Format | {} |\n", model.info.format.label()));
    s.push_str(&format!(
        "| Taille | {} |\n",
        units::fmt_size(model.info.size)
    ));
    let unit_note = if a.unit_is_assumed {
        format!(
            "{} (supposée — le format ne définit pas d'unité)",
            u.name_fr()
        )
    } else {
        u.name_fr().to_string()
    };
    s.push_str(&format!("| Unité | {} |\n\n", unit_note));

    s.push_str("## Dimensions\n\n| Mesure | Valeur | Fiabilité |\n|---|---|---|\n");
    for (label, m) in [
        ("Longueur (X)", &a.dims[0]),
        ("Largeur (Y)", &a.dims[1]),
        ("Hauteur (Z)", &a.dims[2]),
    ] {
        s.push_str(&format!("| {} | {} |\n", label, measure_line(m, u.label())));
    }
    s.push_str(&format!(
        "| Volume | {} |\n",
        measure_line(&a.volume, &u.cube_label())
    ));
    s.push_str(&format!(
        "| Surface | {} |\n",
        measure_line(&a.surface, &u.square_label())
    ));
    s.push_str(&format!(
        "| Pièces / composantes | {} |\n\n",
        measure_line(&a.parts, "")
    ));

    s.push_str("## Notes de fiabilité\n\n");
    for (label, m) in [
        ("Longueur", &a.dims[0]),
        ("Largeur", &a.dims[1]),
        ("Hauteur", &a.dims[2]),
        ("Volume", &a.volume),
        ("Surface", &a.surface),
        ("Pièces", &a.parts),
    ] {
        s.push_str(&format!("- **{}** : {}\n", label, m.note));
    }
    s.push('\n');

    match &model.geometry {
        Geometry::Mesh(mesh) => {
            s.push_str("## Composition du maillage\n\n");
            s.push_str(&format!("- Triangles : {}\n", a.triangles.unwrap_or(0)));
            s.push_str(&format!(
                "- Sommets (après soudure) : {}\n",
                a.vertices.unwrap_or(0)
            ));
            s.push_str(&format!(
                "- Maillage fermé : {}\n",
                match a.watertight {
                    Some(true) => "oui",
                    Some(false) => "non",
                    None => "inconnu",
                }
            ));
            if let Some(b) = a.boundary_edges {
                s.push_str(&format!("- Arêtes libres : {}\n", b));
            }
            if let Some(c) = a.components {
                s.push_str(&format!("- Composantes connexes : {}\n", c));
            }
            let _ = mesh;
            s.push('\n');
        }
        Geometry::Step(step) => {
            s.push_str("## Structure du fichier STEP\n\n");
            s.push_str(&format!("- Schéma : {}\n", step.schema_label));
            if let Some(n) = &step.file_name {
                s.push_str(&format!("- Nom interne : {}\n", n));
            }
            if !step.authors.is_empty() {
                s.push_str(&format!("- Auteur(s) : {}\n", step.authors.join(", ")));
            }
            s.push_str(&format!("- Solides : {}\n- Faces : {}\n- Arêtes (courbes) : {}\n- Points de contrôle : {}\n- Entités totales : {}\n",
                step.solids, step.faces, step.edge_curves, step.point_count_total, step.total_entities));
            if !step.products.is_empty() {
                s.push_str(&format!("- Produits : {}\n", step.products.join(", ")));
            }
            if let Some(t) = step.tolerance {
                s.push_str(&format!("- Tolérance déclarée : {} {}\n", t, u.label()));
            }
            s.push_str("\n> Périmètre V1 : l'enveloppe est estimée depuis les points de contrôle ; volume et surface nécessiteront le noyau B-rep (V2).\n\n");
        }
    }

    if !a.warnings.is_empty() {
        s.push_str("## Avertissements\n\n");
        for w in &a.warnings {
            s.push_str(&format!("- {}\n", w));
        }
        s.push('\n');
    }

    s.push_str("## Méthode\n\n");
    s.push_str("- Dimensions : boîte englobante alignée sur les axes X / Y / Z du fichier.\n");
    s.push_str(
        "- Volume : somme des tétraèdres signés (exact pour un maillage fermé et cohérent).\n",
    );
    s.push_str("- Surface : somme des aires de facettes.\n");
    s.push_str("- STL : format sans unité ; l'unité affichée est une supposition configurable dans les Paramètres.\n");
    s
}

pub fn json(model: &LoadedModel) -> String {
    let a: &Analysis = &model.analysis;
    let step_json = match &model.geometry {
        Geometry::Step(s) => serde_json::json!({
            "schema": s.schema_label,
            "schema_brut": s.schema_raw,
            "nom_interne": s.file_name,
            "auteurs": s.authors,
            "produits": s.products,
            "solides": s.solids,
            "faces": s.faces,
            "aretes_courbes": s.edge_curves,
            "points_controle": s.point_count_total,
            "entites_totales": s.total_entities,
            "tolerance": s.tolerance,
        }),
        _ => serde_json::Value::Null,
    };
    let v = serde_json::json!({
        "generateur": format!("Formetric v{}", env!("CARGO_PKG_VERSION")),
        "date": date_now(),
        "fichier": {
            "nom": model.info.name,
            "chemin": model.info.path.to_string_lossy(),
            "format": model.info.format.label(),
            "taille_octets": model.info.size,
        },
        "analyse": a,
        "step": step_json,
    });
    serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".into())
}

pub fn summary_text(model: &LoadedModel) -> String {
    let a = &model.analysis;
    let u = a.unit;
    let dim = |m: &Measure| match m.value {
        Some(v) => units::smart_len(v, u),
        None => "indisponible".into(),
    };
    let mut s = format!("{} ({})\n", model.info.name, model.info.format.label());
    s.push_str(&format!(
        "Dimensions : {} × {} × {}\n",
        dim(&a.dims[0]),
        dim(&a.dims[1]),
        dim(&a.dims[2])
    ));
    if let Some(v) = a.volume.value {
        let (p, sec) = units::volume_strings(v, u);
        s.push_str(&format!(
            "Volume : {}{}\n",
            p,
            sec.map(|x| format!(" ({})", x)).unwrap_or_default()
        ));
    }
    if let Some(v) = a.surface.value {
        s.push_str(&format!("Surface : {}\n", units::area_strings(v, u).0));
    }
    if let Some(p) = a.parts.value {
        s.push_str(&format!(
            "Pièces / composantes : {}\n",
            units::fmt_num(p, 0)
        ));
    }
    s.push_str("— Formetric");
    s
}

/// Utilisé par les vues : format d'une dimension avec marqueur d'approximation.
pub fn dim_display(m: &Measure, unit: Unit) -> String {
    match m.value {
        Some(v) => {
            let prefix = if m.status == Status::Approx {
                "≈ "
            } else {
                ""
            };
            format!("{}{}", prefix, units::smart_len(v, unit))
        }
        None => "—".into(),
    }
}

pub fn format_badge(f: Format) -> &'static str {
    f.label()
}
