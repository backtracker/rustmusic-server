//! Les morceaux de la bibliothèque dans la file du lecteur (carte son, AirPlay) : une piste
//! CUE y devient son fichier et sa plage, une piste SACD son image et son numéro. L'interface,
//! elle, ne connaît que les chemins de la bibliothèque.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use karbon::error::{AppError, AppResult};
use karbon_audio::decoder::TrackRange;
use karbon_audio::library::TrackRef;
use karbon_audio::player::QueueItem;
use serde_json::json;
use sqlx::SqlitePool;

use crate::core::cue::virtual_path;
use crate::repository::library::library_access_repository::LibraryAccessRepository;
use crate::service::library::cue_bounds;
use crate::utils::files::track_path::{library_path, track_ref};

/// Les chemins de bibliothèque des morceaux demandés, dans l'ordre ; 404 si l'un d'eux n'est pas
/// à ce compte.
pub async fn library_paths(pool: &SqlitePool, user_id: &str, track_ids: &[String]) -> AppResult<Vec<PathBuf>> {
    let paths = LibraryAccessRepository::track_paths_for_user(pool, &json!(track_ids).to_string(), user_id).await?;
    paths
        .into_iter()
        .map(|path| path.map(PathBuf::from).ok_or_else(|| AppError::NotFound("Morceau introuvable.".into())))
        .collect()
}

/// Pistes CUE données au lecteur : leur chemin de bibliothèque, d'après leur fichier et leur plage.
fn cue_tracks() -> &'static Mutex<HashMap<(PathBuf, TrackRange), PathBuf>> {
    static TRACKS: OnceLock<Mutex<HashMap<(PathBuf, TrackRange), PathBuf>>> = OnceLock::new();
    TRACKS.get_or_init(Mutex::default)
}

/// Ce que le lecteur doit lire pour `path`. Sans bornes connues, la piste garde son chemin
/// virtuel : le lecteur la refuse et passe à la suivante, au lieu de jouer tout l'album.
pub async fn player_track(path: &str) -> TrackRef {
    let Some((file, _)) = virtual_path::parse(path) else { return track_ref(path) };
    match cue_bounds::load(path).await {
        Ok(bounds) => {
            let (file, range) = (PathBuf::from(file), TrackRange::from(bounds));
            cue_tracks().lock().unwrap_or_else(PoisonError::into_inner).insert((file.clone(), range), PathBuf::from(path));
            TrackRef::with_range(file, range)
        }
        Err(e) => {
            tracing::warn!("🎵 Piste CUE non lue : {e}");
            TrackRef::from(Path::new(path))
        }
    }
}

pub async fn player_tracks(paths: impl IntoIterator<Item = impl AsRef<Path>>) -> Vec<TrackRef> {
    let mut tracks = Vec::new();
    for path in paths {
        tracks.push(player_track(&path.as_ref().to_string_lossy()).await);
    }
    tracks
}

/// Le chemin de bibliothèque d'une entrée de la file.
pub fn library_path_of(item: &QueueItem) -> PathBuf {
    match item.range {
        Some(range) => {
            let known = cue_tracks().lock().unwrap_or_else(PoisonError::into_inner).get(&(item.path.clone(), range)).cloned();
            known.unwrap_or_else(|| item.path.clone())
        }
        None => PathBuf::from(library_path(&item.path.to_string_lossy(), item.track)),
    }
}

#[cfg(test)]
#[path = "player_tracks_tests.rs"]
mod tests;

#[cfg(test)]
mod library_path_tests {
    use super::*;
    use crate::test_support::TestServer;

    #[tokio::test]
    async fn tracks_keep_the_asked_order_and_stay_in_the_account() {
        let server = TestServer::with_admin().await;
        server.add_user("user-2", "lea", "lea@exemple.com", None).await;
        let pool = server.state.db.pool();
        for (library, user) in [(1, "user-1"), (2, "user-2")] {
            let profil = server.add_profil(user, "P").await;
            sqlx::query("INSERT INTO library (id, profil_id, name) VALUES (?, ?, 'B')").bind(library).bind(profil).execute(pool).await.unwrap();
        }
        //Plus de dix morceaux : l'ordre des positions n'est pas celui du texte (« 10 » avant « 2 »)
        for n in 0..12 {
            let library = if n == 11 { 2 } else { 1 };
            sqlx::query("INSERT INTO library_files (id, library_id, path, filename, extension, size) VALUES ('f' || ?1, ?2, '/m/' || ?1 || '.flac', 'x', 'flac', 1)")
                .bind(n)
                .bind(library)
                .execute(pool)
                .await
                .unwrap();
            sqlx::query("INSERT INTO library_tracks (id, library_id, file_id, title, title_normalized) VALUES ('t' || ?1, ?2, 'f' || ?1, 't', 't')")
                .bind(n)
                .bind(library)
                .execute(pool)
                .await
                .unwrap();
        }
        let mut ids: Vec<String> = (0..11).rev().map(|n| format!("t{n}")).collect();
        ids.push("t10".into());
        let expected: Vec<PathBuf> = ids.iter().map(|id| PathBuf::from(format!("/m/{}.flac", &id[1..]))).collect();
        assert_eq!(library_paths(pool, "user-1", &ids).await.unwrap(), expected);

        let foreign = library_paths(pool, "user-1", &["t1".into(), "t11".into()]).await;
        assert!(matches!(foreign, Err(AppError::NotFound(_))), "le morceau d'un autre compte");
        server.cleanup().await;
    }
}
