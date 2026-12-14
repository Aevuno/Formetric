//! # formetric-core
//!
//! Moteur métier de **Formetric**, écrit intégralement en Rust.
//! Ce crate ne dépend d'aucune bibliothèque graphique : il est conçu pour être
//! réutilisé tel quel dans une future application web compilée en WebAssembly.
//!
//! Modules principaux :
//! - [`formats`] : lecture STL (ASCII + binaire, géométrie complète) et STEP
//!   (ISO 10303-21 : en-tête, unités, produits, topologie, points de contrôle).
//! - [`mesh`] : maillage indexé, soudure des sommets, adjacence, simplification.
//! - [`analysis`] : mesures dimensionnelles avec statut de fiabilité explicite.
//! - [`history`] / [`settings`] : persistance locale JSON.
//! - [`report`] : rapports Markdown / JSON / résumé texte.
//! - [`demo`] : modèles de démonstration générés proceduralement.

pub mod analysis;
pub mod demo;
pub mod error;
pub mod formats;
pub mod history;
pub mod math;
pub mod mesh;
pub mod model;
pub mod report;
pub mod settings;
pub mod units;

pub use analysis::{Analysis, Measure, Reliability, Status};
pub use error::{Error, Result};
pub use model::{FileInfo, Format, Geometry, LoadedModel};
pub use units::Unit;

/// Taille maximale acceptée pour un fichier importé (512 Mo).
pub const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;
/// Nombre maximal de triangles acceptés dans un STL.
pub const MAX_TRIANGLES: usize = 2_000_000;
