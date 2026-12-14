//! Erreurs du moteur, avec messages en français et conseils pour l'utilisateur.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Erreur de lecture du fichier : {0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Format(String),

    #[error("Format non pris en charge : « {0} ». Formats acceptés : .stl, .step, .stp")]
    Unsupported(String),

    #[error("Fichier trop volumineux : {size_mo} Mo (maximum {max_mo} Mo).")]
    TooLarge { size_mo: u64, max_mo: u64 },

    #[error("Import annulé.")]
    Cancelled,
}

impl Error {
    /// Conseil simple, sans jargon, affiché sous le message d'erreur.
    pub fn conseil(&self) -> &'static str {
        match self {
            Error::Io(_) => {
                "Vérifiez que le fichier existe, qu'il n'est pas ouvert ailleurs et que vous avez le droit de le lire."
            }
            Error::Format(_) => {
                "Le fichier semble incomplet ou non conforme. Réexportez-le depuis votre logiciel de CAO, puis réessayez."
            }
            Error::Unsupported(_) => {
                "Exportez votre modèle au format STL (maillage) ou STEP (.step / .stp) depuis votre logiciel de CAO."
            }
            Error::TooLarge { .. } => {
                "Réduisez la finesse du maillage à l'export (moins de triangles), ou découpez le modèle."
            }
            Error::Cancelled => "Vous pouvez relancer l'import quand vous le souhaitez.",
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
