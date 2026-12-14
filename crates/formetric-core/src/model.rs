//! Modèle chargé : informations fichier + géométrie + analyse.
//! Point d'entrée unique `load()` utilisé par l'application (thread d'import).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::analysis::{analyze_mesh, analyze_step, Analysis};
use crate::error::{Error, Result};
use crate::formats::{
    step::{self, StepData},
    stl,
};
use crate::mesh::Mesh;
use crate::units::Unit;
use crate::{MAX_FILE_BYTES, MAX_TRIANGLES};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Format {
    Stl,
    Step,
}

impl Format {
    pub fn label(self) -> &'static str {
        match self {
            Format::Stl => "STL",
            Format::Step => "STEP",
        }
    }
    pub fn from_ext(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "stl" => Some(Format::Stl),
            "step" | "stp" => Some(Format::Step),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct FileInfo {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub format: Format,
    pub modified: Option<i64>,
}

#[derive(Debug)]
pub enum Geometry {
    Mesh(Mesh),
    Step(Box<StepData>),
}

#[derive(Debug)]
pub struct LoadedModel {
    pub info: FileInfo,
    pub geometry: Geometry,
    pub analysis: Analysis,
    pub ascii_stl: bool,
    pub import_warnings: Vec<String>,
}

/// Charge, parse et analyse un fichier. `progress(fraction, étape)` renvoie
/// `false` pour annuler.
pub fn load(
    path: &Path,
    assumed_unit: Unit,
    weld_rel: f64,
    progress: &mut dyn FnMut(f32, &str) -> bool,
) -> Result<LoadedModel> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let format = Format::from_ext(ext).ok_or_else(|| {
        Error::Unsupported(if ext.is_empty() {
            "sans extension".into()
        } else {
            format!(".{}", ext)
        })
    })?;

    let meta = std::fs::metadata(path)?;
    if meta.len() > MAX_FILE_BYTES {
        return Err(Error::TooLarge {
            size_mo: meta.len() / (1024 * 1024),
            max_mo: MAX_FILE_BYTES / (1024 * 1024),
        });
    }
    if !progress(0.02, "Lecture du fichier…") {
        return Err(Error::Cancelled);
    }
    let bytes = std::fs::read(path)?;
    if !progress(0.06, "Lecture du fichier…") {
        return Err(Error::Cancelled);
    }

    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("fichier")
        .to_string();
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64);
    let info = FileInfo {
        name,
        path: path.to_path_buf(),
        size: meta.len(),
        format,
        modified,
    };

    let (geometry, analysis, ascii_stl, mut warnings) = match format {
        Format::Stl => {
            let mut cb = |p: f32| progress(0.06 + p * 0.72, "Lecture des triangles…");
            let out = stl::parse(&bytes, weld_rel, &mut cb)?;
            if out.mesh.triangles.len() > MAX_TRIANGLES {
                return Err(Error::Format(format!(
                    "Le maillage dépasse {} triangles après lecture.",
                    MAX_TRIANGLES
                )));
            }
            if !progress(0.82, "Calcul des mesures…") {
                return Err(Error::Cancelled);
            }
            let analysis = analyze_mesh(&out.mesh, assumed_unit, true);
            (Geometry::Mesh(out.mesh), analysis, out.ascii, out.warnings)
        }
        Format::Step => {
            let mut cb = |p: f32| progress(0.06 + p * 0.72, "Lecture des entités STEP…");
            let data = step::parse(&bytes, &mut cb)?;
            if !progress(0.82, "Calcul des mesures…") {
                return Err(Error::Cancelled);
            }
            let analysis = analyze_step(&data);
            let w = data.warnings.clone();
            (Geometry::Step(Box::new(data)), analysis, false, w)
        }
    };
    warnings.extend(analysis.warnings.clone());
    progress(0.92, "Finalisation…");
    Ok(LoadedModel {
        info,
        geometry,
        analysis,
        ascii_stl,
        import_warnings: warnings,
    })
}
