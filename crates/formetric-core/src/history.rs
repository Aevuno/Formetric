//! Historique local des analyses (JSON, écriture atomique, 100 % sur la machine).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::analysis::Reliability;
use crate::model::{Format, LoadedModel};
use crate::units::Unit;

const MAX_ENTRIES: usize = 100;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub path: String,
    pub name: String,
    pub format: Format,
    pub size: u64,
    pub imported_at: i64,
    pub unit: Unit,
    pub unit_is_assumed: bool,
    pub dims: Option<[f64; 3]>,
    pub volume: Option<f64>,
    pub triangles: Option<u64>,
    pub parts: Option<f64>,
    pub reliability: Reliability,
}

#[derive(Serialize, Deserialize)]
struct HistoryFile {
    version: u32,
    entries: Vec<HistoryEntry>,
}

#[derive(Debug)]
pub struct History {
    pub entries: Vec<HistoryEntry>,
    pub path: PathBuf,
}

/// Dossier de données local : %LOCALAPPDATA%\Formetric sous Windows.
pub fn data_dir() -> PathBuf {
    let base = dirs_data_local().unwrap_or_else(std::env::temp_dir);
    let dir = base.join("Formetric");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn dirs_data_local() -> Option<PathBuf> {
    // Implémenté sans dépendance supplémentaire côté core : variables
    // d'environnement standard, avec repli sur le dossier temporaire.
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    }
}

impl History {
    pub fn load_default() -> (History, Option<String>) {
        History::load_at(data_dir().join("history.json"))
    }

    pub fn load_at(path: PathBuf) -> (History, Option<String>) {
        if !path.exists() {
            return (
                History {
                    entries: vec![],
                    path,
                },
                None,
            );
        }
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str::<HistoryFile>(&s).map_err(|e| e.to_string()))
        {
            Ok(f) => (
                History {
                    entries: f.entries,
                    path,
                },
                None,
            ),
            Err(e) => (
                History {
                    entries: vec![],
                    path,
                },
                Some(format!(
                    "Historique illisible ({}). Un historique neuf a été créé.",
                    e
                )),
            ),
        }
    }

    pub fn save(&self) -> std::result::Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let f = HistoryFile {
            version: 1,
            entries: self.entries.clone(),
        };
        let json = serde_json::to_string_pretty(&f).map_err(|e| e.to_string())?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Enregistre (ou met à jour) l'analyse du modèle, en tête de liste.
    pub fn record(&mut self, model: &LoadedModel) -> HistoryEntry {
        let a = &model.analysis;
        let dims = match (&a.dims[0].value, &a.dims[1].value, &a.dims[2].value) {
            (Some(x), Some(y), Some(z)) => Some([*x, *y, *z]),
            _ => None,
        };
        let now = chrono::Local::now().timestamp();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path_str = model.info.path.to_string_lossy().to_string();
        self.entries.retain(|e| e.path != path_str);
        let entry = HistoryEntry {
            id: format!("a{}", nanos),
            path: path_str,
            name: model.info.name.clone(),
            format: model.info.format,
            size: model.info.size,
            imported_at: now,
            unit: a.unit,
            unit_is_assumed: a.unit_is_assumed,
            dims,
            volume: a.volume.value,
            triangles: a.triangles,
            parts: a.parts.value,
            reliability: a.reliability,
        };
        self.entries.insert(0, entry.clone());
        self.entries.truncate(MAX_ENTRIES);
        entry
    }

    pub fn remove(&mut self, id: &str) -> Option<HistoryEntry> {
        let pos = self.entries.iter().position(|e| e.id == id)?;
        Some(self.entries.remove(pos))
    }

    /// Réinsertion (action « Annuler »), en respectant l'ordre chronologique.
    pub fn restore(&mut self, entry: HistoryEntry) {
        self.entries.retain(|e| e.id != entry.id);
        let pos = self
            .entries
            .iter()
            .position(|e| e.imported_at < entry.imported_at)
            .unwrap_or(self.entries.len());
        self.entries.insert(pos, entry);
        self.entries.truncate(MAX_ENTRIES);
    }

    pub fn clear(&mut self) -> usize {
        let n = self.entries.len();
        self.entries.clear();
        n
    }
}

/// Chemin d'un fichier de démonstration, écrit sur disque au premier usage
/// (permet la réouverture depuis l'historique comme un vrai fichier).
pub fn write_if_missing(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, bytes)?;
    }
    Ok(())
}
