//! Pochettes d'albums : image choisie sur le disque, recherche et application d'une pochette Deezer,
//! récupération automatique (un album, ou en lot avec progression).

use sqlx::SqlitePool;
use serde::Serialize;

use crate::app::platform::paths::covers_dir;
use crate::repository::artist::artist_repository::ArtistRepository;
use crate::repository::library::library_album_repository::LibraryAlbumRepository;
use crate::service::library::artist_portrait::{client_deezer, RecoverySummary};
use crate::utils::http::command_reply::CommandError;
use crate::utils::library::image_fetch::{download, first_image, COVER_FETCH};
use crate::utils::library::thumbnail_helper::thumbnail_saver;

// ============================================================================
// CUSTOM COVER
// ============================================================================

/// Enregistre l'image et la pose comme pochette de l'album.
async fn store_cover(pool: &SqlitePool, album_id: &str, bytes: Vec<u8>) -> Result<String, String> {
    let saved = save_cover(bytes).await?;
    LibraryAlbumRepository::update_cover_url_by_id(pool, album_id, &saved)
        .await
        .map_err(|e| format!("Mise à jour de la pochette de l'album impossible : {e}"))?;
    Ok(saved)
}

/// Range une image parmi les pochettes. Réduire une grande image occupe un cœur un bon moment :
/// hors de la boucle asynchrone.
async fn save_cover(bytes: Vec<u8>) -> Result<String, String> {
    tokio::task::spawn_blocking(move || thumbnail_saver(&covers_dir(), &bytes, false))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("Enregistrement de la pochette impossible : {e}"))
}

/// Pochette choisie parmi les fichiers du serveur (image envoyée par l'interface).
pub async fn set_album_cover(
    pool: &SqlitePool,
    album_id: String,
    image_path: String,
) -> Result<String, CommandError> {
    let bytes = tokio::fs::read(&image_path).await.map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => CommandError::not_found("image_not_found", "Image introuvable."),
        _ => format!("Lecture de l'image impossible : {e}").into(),
    })?;
    Ok(store_cover(pool, &album_id, bytes).await?)
}

// ============================================================================
// ALBUM COVERS (Deezer)
// ============================================================================

#[derive(Serialize)]
pub struct DeezerCoverResult {
    pub title: String,
    pub artist: String,
    pub cover_small: String,
    pub cover_xl: String,
}

/// Recherche de covers album sur Deezer (retourne plusieurs résultats)
pub async fn search_deezer_covers(
    query: String,
    limit: Option<i64>,
) -> Result<Vec<DeezerCoverResult>, String> {
    let limit = limit.unwrap_or(12);

    let client = client_deezer(5)?;

    let encoded = urlencoding::encode(&query);
    let url = format!("https://api.deezer.com/search/album?q={}&limit={}", encoded, limit);

    let resp = client.get(&url).send().await
        .map_err(|e| format!("Deezer API error: {}", e))?;

    let json = resp.json::<serde_json::Value>().await
        .map_err(|e| format!("JSON parse error: {}", e))?;

    let results = json["data"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let title = item["title"].as_str()?.to_string();
                    let artist = item["artist"]["name"].as_str().unwrap_or("").to_string();
                    let cover_small = item["cover_medium"].as_str()?.to_string();
                    let cover_xl = item["cover_xl"].as_str()
                        .or_else(|| item["cover_big"].as_str())?.to_string();
                    Some(DeezerCoverResult { title, artist, cover_small, cover_xl })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    Ok(results)
}

/// Télécharge une cover depuis une URL et l'applique à un album
pub async fn apply_deezer_cover(
    pool: &SqlitePool,
    album_id: String,
    cover_url: String,
) -> Result<String, CommandError> {
    // `download` refuse une réponse en erreur : la page « 404 » était enregistrée comme pochette.
    let bytes = download(&client_deezer(5)?, &cover_url)
        .await
        .ok_or_else(|| CommandError::unavailable("image_download_failed", "Téléchargement de l'image impossible."))?;
    Ok(store_cover(pool, &album_id, bytes).await?)
}

const COVER_FIELDS: &[&str] = &["cover_xl", "cover_big", "cover_medium"];

/// Pochette Deezer d'un album : `Ok(None)` introuvable, `Err` passager (réseau, quota, téléchargement).
async fn deezer_cover(client: &reqwest::Client, artist: Option<&str>, title: &str) -> Result<Option<Vec<u8>>, String> {
    let query = match artist {
        Some(artist) => format!("{artist} {title}"),
        None => title.to_string(),
    };
    let url = format!("https://api.deezer.com/search/album?q={}&limit=1", urlencoding::encode(&query));
    first_image(client, &url, COVER_FIELDS).await
}

/// Pochette d'un album via Deezer.
pub async fn fetch_album_cover(
    pool: &SqlitePool,
    album_id: String,
    album_title: String,
    artist_name: Option<String>,
) -> Result<Option<String>, String> {
    match deezer_cover(&client_deezer(3)?, artist_name.as_deref(), &album_title).await {
        Ok(Some(bytes)) => store_cover(pool, &album_id, bytes).await.map(Some),
        Ok(None) => Ok(None),
        Err(e) => {
            tracing::warn!("[pochettes] '{}' : {}", album_title, e);
            Ok(None)
        }
    }
}

/// Pochettes manquantes d'une bibliothèque, en lot, avec progression ; annulable.
pub async fn fetch_all_album_covers(
    pool: &SqlitePool,
    library_id: i64,
) -> Result<RecoverySummary, CommandError> {
    let Some(token) = COVER_FETCH.start() else { return Err(CommandError::conflict("cover_fetch_running", "Une recherche de pochettes est déjà en cours.")) };

    let albums = LibraryAlbumRepository::find_albums_without_cover(pool, library_id)
        .await
        .map_err(|e| format!("DB error: {}", e))?;
    let total = albums.len();
    if total == 0 {
        return Ok(RecoverySummary { found: 0, errors: 0, cancelled: false });
    }

    let client = client_deezer(5)?;
    let mut found: u32 = 0;
    let mut errors: u32 = 0;

    for (i, album) in albums.iter().enumerate() {
        if token.is_cancelled() {
            break;
        }
        crate::app::events::emit("album-cover-progress", serde_json::json!({ "current": i, "total": total, "name": album.title }));

        let artist_name: Option<String> = ArtistRepository::find_name_by_id(pool, &album.artist_id).await.ok().flatten();
        match deezer_cover(&client, artist_name.as_deref(), &album.title).await {
            Ok(None) => {}
            Ok(Some(bytes)) => match save_cover(bytes).await {
                Ok(path_part) => {
                    found += 1;
                    if let Err(e) = LibraryAlbumRepository::update_cover_url_by_id(pool, &album.id, &path_part).await {
                        tracing::warn!("[pochettes] pochette de l'album {} non enregistrée : {e}", album.id);
                    }
                    crate::app::events::emit("album-cover-ready", serde_json::json!({ "album_id": album.id, "cover_url": path_part }));
                }
                Err(e) => {
                    errors += 1;
                    tracing::warn!("[pochettes] '{}' : {e}", album.title);
                }
            },
            Err(e) => {
                errors += 1;
                tracing::warn!("[pochettes] '{}' : {}", album.title, e);
                if e.contains("Quota") {
                    token.sleep(5000).await;
                }
            }
        }

        token.sleep(500).await;
    }

    // `current` compte les albums déjà traités ; la dernière progression retire la tâche.
    crate::app::events::emit("album-cover-progress", serde_json::json!({ "current": total, "total": total, "name": "" }));
    crate::app::events::emit("album-cover-complete", serde_json::json!({
        "found": found, "total": total, "errors": errors, "cancelled": token.is_cancelled(),
    }));
    Ok(RecoverySummary { found, errors, cancelled: token.is_cancelled() })
}
