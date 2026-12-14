//! Tests d'intégration du moteur : import réel de fichiers, analyses, historique.

use formetric_core::analysis::Status;
use formetric_core::formats::{step, stl};
use formetric_core::history::History;
use formetric_core::mesh::Mesh;
use formetric_core::model::{self, Format};
use formetric_core::units::Unit;
use formetric_core::{demo, report};

fn cube_soup() -> Vec<[[f32; 3]; 3]> {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../exemples/cube_20mm.stl"
    ))
    .expect("fichier exemple cube_20mm.stl présent");
    let out = stl::parse(&bytes, 1e-6, &mut |_| true).unwrap();
    assert!(out.ascii);
    // re-soupe depuis le maillage pour les variantes
    out.mesh
        .triangles
        .iter()
        .map(|t| {
            [
                out.mesh.positions[t[0] as usize],
                out.mesh.positions[t[1] as usize],
                out.mesh.positions[t[2] as usize],
            ]
        })
        .collect()
}

#[test]
fn cube_exemple_mesures_exactes() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../exemples/cube_20mm.stl"
    ))
    .unwrap();
    let out = stl::parse(&bytes, 1e-6, &mut |_| true).unwrap();
    let a = formetric_core::analysis::analyze_mesh(&out.mesh, Unit::Mm, true);
    assert_eq!(a.dims[0].value, Some(20.0));
    assert_eq!(a.dims[1].value, Some(20.0));
    assert_eq!(a.dims[2].value, Some(20.0));
    assert_eq!(a.volume.status, Status::Exact);
    assert!((a.volume.value.unwrap() - 8000.0).abs() < 1e-6);
    assert!((a.surface.value.unwrap() - 2400.0).abs() < 1e-6);
    assert_eq!(a.watertight, Some(true));
    assert_eq!(a.components, Some(1));
    assert_eq!(a.triangles, Some(12));
}

#[test]
fn cube_ouvert_volume_indisponible() {
    let mut soup = cube_soup();
    soup.pop(); // une facette en moins → maillage ouvert
    let m = Mesh::from_soup(soup, 1e-6, &mut |_| true).unwrap();
    let a = formetric_core::analysis::analyze_mesh(&m, Unit::Mm, true);
    assert_eq!(a.watertight, Some(false));
    assert_eq!(a.volume.status, Status::Unavailable);
    assert!(a.volume.note.contains("ouvert"));
}

#[test]
fn orientation_incoherente_ne_donne_pas_un_volume_exact() {
    let mut soup = cube_soup();
    soup[0].swap(1, 2);
    let mesh = Mesh::from_soup(soup, 1e-6, &mut |_| true).unwrap();
    let analysis = formetric_core::analysis::analyze_mesh(&mesh, Unit::Mm, true);
    assert_eq!(analysis.watertight, Some(true));
    assert_eq!(analysis.volume.status, Status::Unavailable);
    assert_eq!(analysis.non_manifold_edges, Some(0));
    assert!(analysis
        .warnings
        .iter()
        .any(|warning| warning.contains("orientées dans le même sens")));
}

#[test]
fn deux_pieces_distinctes() {
    let mut soup = cube_soup();
    for t in cube_soup() {
        soup.push(t.map(|p| [p[0] + 50.0, p[1], p[2]]));
    }
    let m = Mesh::from_soup(soup, 1e-6, &mut |_| true).unwrap();
    let a = formetric_core::analysis::analyze_mesh(&m, Unit::Mm, true);
    assert_eq!(a.components, Some(2));
    assert_eq!(a.parts.value, Some(2.0));
}

#[test]
fn annulation_propre() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../exemples/cube_20mm.stl"
    ))
    .unwrap();
    let r = stl::parse(&bytes, 1e-6, &mut |_| false);
    assert!(matches!(r, Err(formetric_core::Error::Cancelled)));
}

const STEP_SAMPLE: &str = r#"ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('Exemple de test'),'2;1');
FILE_NAME('cube.step','2026-12-15T10:00:00',('Auteur Test'),('Formetric'),'test','test','');
FILE_SCHEMA(('AUTOMOTIVE_DESIGN'));
ENDSEC;
DATA;
#1=PRODUCT('C1','Cube test','',(#2));
#2=PRODUCT_CONTEXT('',#3,'mechanical');
#3=APPLICATION_CONTEXT('core data');
#10=CARTESIAN_POINT('',(0.,0.,0.));
#11=CARTESIAN_POINT('',(20.,0.,0.));
#12=CARTESIAN_POINT('',(20.,20.,0.));
#13=CARTESIAN_POINT('',(0.,20.,0.));
#14=CARTESIAN_POINT('',(0.,0.,20.));
#15=CARTESIAN_POINT('',(20.,0.,20.));
#16=CARTESIAN_POINT('',(20.,20.,20.));
#17=CARTESIAN_POINT('',(0.,20.,20.));
#20=MANIFOLD_SOLID_BREP('Cube',#21);
#21=CLOSED_SHELL('',(#30,#31,#32,#33,#34,#35));
#30=ADVANCED_FACE('',(#40),#50,.T.);
#31=ADVANCED_FACE('',(#41),#51,.T.);
#32=ADVANCED_FACE('',(#42),#52,.T.);
#33=ADVANCED_FACE('',(#43),#53,.T.);
#34=ADVANCED_FACE('',(#44),#54,.T.);
#35=ADVANCED_FACE('',(#45),#55,.T.);
#60=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));
#61=UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-06),#60,'distance_accuracy_value','');
ENDSEC;
END-ISO-10303-21;
"#;

#[test]
fn step_structure_unites_et_enveloppe() {
    let d = step::parse(STEP_SAMPLE.as_bytes(), &mut |_| true).unwrap();
    assert_eq!(d.unit, Unit::Mm);
    assert_eq!(d.point_count_total, 8);
    assert_eq!(d.solids, 1);
    assert_eq!(d.faces, 6);
    assert_eq!(d.products, vec!["Cube test".to_string()]);
    assert!(d.schema_label.contains("AP214"));
    assert_eq!(d.file_name.as_deref(), Some("cube.step"));
    assert_eq!(d.tolerance, Some(1e-6));
    let (mn, mx) = d.bounds.unwrap();
    assert_eq!(mx.x - mn.x, 20.0);
    let a = formetric_core::analysis::analyze_step(&d);
    assert_eq!(a.dims[0].status, Status::Approx);
    assert_eq!(a.volume.status, Status::Unavailable);
    assert_eq!(a.parts.value, Some(1.0));
}

#[test]
fn step_pouces() {
    let s = STEP_SAMPLE.replace(
        "#60=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));",
        "#60=CONVERSION_BASED_UNIT('INCH',#62);",
    );
    let d = step::parse(s.as_bytes(), &mut |_| true).unwrap();
    assert_eq!(d.unit, Unit::Inch);
}

#[test]
fn step_non_step_erreur_claire() {
    let e = step::parse(b"ceci n'est pas un fichier step", &mut |_| true).unwrap_err();
    assert!(e.to_string().contains("ISO-10303-21"));
}

#[test]
fn step_tronque_avertissement() {
    let s = STEP_SAMPLE.replace("END-ISO-10303-21;", "");
    let d = step::parse(s.as_bytes(), &mut |_| true).unwrap();
    assert!(d.warnings.iter().any(|w| w.contains("tronqué")));
}

#[test]
fn pipeline_complet_demo_et_rapports() {
    let dir = std::env::temp_dir().join(format!("formetric_it_{}", std::process::id()));
    let path = demo::ensure_file(&dir, demo::DemoKind::Gear).unwrap();
    let model = model::load(&path, Unit::Mm, 1e-6, &mut |_, _| true).unwrap();
    assert_eq!(model.info.format, Format::Stl);
    assert_eq!(model.analysis.watertight, Some(true));
    let md = report::markdown(&model);
    assert!(md.contains("Volume"));
    assert!(md.contains("engrenage_demo.stl"));
    let js = report::json(&model);
    let v: serde_json::Value = serde_json::from_str(&js).unwrap();
    assert_eq!(v["fichier"]["format"], "STL");
    assert!(report::summary_text(&model).contains("Dimensions"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn historique_aller_retour_et_annulation() {
    let dir = std::env::temp_dir().join(format!("formetric_hist_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = demo::ensure_file(&dir, demo::DemoKind::Bracket).unwrap();
    let model = model::load(&path, Unit::Mm, 1e-6, &mut |_, _| true).unwrap();

    let mut h = History::load_at(dir.join("history.json")).0;
    let e = h.record(&model);
    h.save().unwrap();
    let h2 = History::load_at(dir.join("history.json")).0;
    assert_eq!(h2.entries.len(), 1);
    assert_eq!(h2.entries[0].name, "equerre_demo.stl");

    let mut h3 = h2;
    let removed = h3.remove(&e.id).unwrap();
    assert!(h3.entries.is_empty());
    h3.restore(removed);
    assert_eq!(h3.entries.len(), 1);
    assert_eq!(h3.clear(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn simplification_affichage() {
    let m = demo::mesh(demo::DemoKind::Gear);
    let (small, changed) = formetric_core::mesh::decimate(&m, 200);
    assert!(changed);
    assert!(small.triangles.len() < m.triangles.len());
    assert!(!small.triangles.is_empty());
    let (same, changed2) = formetric_core::mesh::decimate(&m, 100_000);
    assert!(!changed2);
    assert_eq!(same.triangles.len(), m.triangles.len());
}

#[test]
fn format_non_supporte() {
    let e = model::load(
        std::path::Path::new("modele.obj"),
        Unit::Mm,
        1e-6,
        &mut |_, _| true,
    )
    .unwrap_err();
    assert!(matches!(e, formetric_core::Error::Unsupported(_)));
}
