//! Réglages persistés localement (JSON).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::units::Unit;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    /// Unité supposée pour les STL (le format ne transporte pas d'unité).
    pub assumed_unit: Unit,
    pub auto_rotate: bool,
    pub animations: bool,
    /// Budget de triangles pour l'affichage (les analyses restent complètes).
    pub display_budget: u32,
    /// Exposant de la tolérance de soudure relative (10^exp × diamètre).
    pub weld_rel_exp: i32,
    pub show_grid: bool,
    pub show_axes: bool,
    pub show_dims: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            assumed_unit: Unit::Mm,
            auto_rotate: true,
            animations: true,
            display_budget: 45_000,
            weld_rel_exp: -6,
            show_grid: true,
            show_axes: true,
            show_dims: true,
        }
    }
}

impl Settings {
    pub fn weld_rel(&self) -> f64 {
        10f64.powi(self.weld_rel_exp.clamp(-9, -3))
    }

    pub fn load_default() -> (Settings, Option<String>) {
        Self::load_at(crate::history::data_dir().join("settings.json"))
    }

    pub fn load_at(path: PathBuf) -> (Settings, Option<String>) {
        if !path.exists() {
            return (Settings::default(), None);
        }
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str::<Settings>(&s).map_err(|e| e.to_string()))
        {
            Ok(s) => (s, None),
            Err(e) => (
                Settings::default(),
                Some(format!("Réglages illisibles ({}), valeurs par défaut.", e)),
            ),
        }
    }

    pub fn save(&self) -> std::result::Result<(), String> {
        let path = crate::history::data_dir().join("settings.json");
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        Ok(())
    }
}
