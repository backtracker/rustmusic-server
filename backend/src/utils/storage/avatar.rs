//! Les images d'avatar des profils, dans le dossier de données.

use std::path::PathBuf;

use crate::utils::storage::data_path;

pub fn avatars_dir() -> PathBuf {
    data_path("avatars")
}

/// Supprime un fichier d'avatar (sans erreur s'il a déjà disparu).
pub fn remove_avatar_file(avatar: Option<&str>) {
    if let Some(name) = avatar {
        let _ = std::fs::remove_file(avatars_dir().join(name));
    }
}
