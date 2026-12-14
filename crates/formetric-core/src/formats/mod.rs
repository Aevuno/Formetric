//! Lecteurs de formats 3D, 100 % Rust.
//!
//! - [`stl`] : géométrie complète (ASCII et binaire).
//! - [`step`] : structure ISO 10303-21 (en-tête, unités, produits, topologie,
//!   points de contrôle). L'évaluation B-rep (maillage des surfaces) est prévue
//!   pour la V2 via un noyau géométrique Rust (voir README).

pub mod step;
pub mod stl;
