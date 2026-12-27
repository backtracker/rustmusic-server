//! `LibraryProvider` implementation backed by the existing SQLite library.
//!
//! Reuses the project's existing repositories rather than writing parallel
//! SQL — this guarantees the DLNA view stays in sync with what the rest of
//! the app sees (same JOINs, same album/artist deduplication, etc.).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use sqlx::SqlitePool;

use crate::core::dlna_server::error::DlnaError;
use crate::core::dlna_server::library::provider::{
    CoverKind, DlnaAlbum, DlnaArtist, DlnaFolder, DlnaLibrary, DlnaTrack, FolderEntries,
    LibraryProvider,
};
use crate::repository::library::library_album_repository::LibraryAlbumRepository;
use crate::repository::library::library_artist_repository::LibraryArtistRepository;
use crate::repository::library::library_dirs_repository::LibraryDirRepository;
use crate::repository::library::library_repository::LibraryRepository;
use crate::repository::library::library_track_repository::LibraryTrackRepository;
use crate::repository::library::library_access_repository::LibraryAccessRepository;
use crate::repository::settings::settings_repository::SettingsRepository;

use crate::service::library::folder_browse;
use crate::utils::files::audio_formats::mime_of_extension;
use crate::utils::files::track_path::is_virtual;

/// Réglage : bibliothèques partagées en DLNA (identifiants séparés par des virgules).
pub const SHARED_KEY: &str = "dlna_library_ids";

pub struct SqliteLibraryProvider {
    pool: Arc<SqlitePool>,
}

impl SqliteLibraryProvider {
    pub fn new(pool: Arc<SqlitePool>) -> Self {
        Self { pool }
    }

    /// Les bibliothèques que l'administrateur partage sur le réseau local
    /// (`dlna_library_ids`). Le DLNA n'a pas d'authentification : aucune par défaut.
    async fn shared(&self) -> Vec<i64> {
        SettingsRepository::get(&*self.pool, SHARED_KEY)
            .await
            .ok()
            .flatten()
            .map(|ids| ids.split(',').filter_map(|id| id.trim().parse().ok()).collect())
            .unwrap_or_default()
    }

    /// Refus d'une bibliothèque non partagée (identifiant forgé par un client).
    async fn ensure_shared(&self, library_id: Option<i64>) -> Result<(), DlnaError> {
        match library_id {
            Some(id) if self.shared().await.contains(&id) => Ok(()),
            _ => Err(DlnaError::Library("bibliothèque non partagée".into())),
        }
    }
}

#[async_trait]
impl LibraryProvider for SqliteLibraryProvider {
    async fn language(&self) -> String {
        SettingsRepository::get(&*self.pool, "language")
            .await
            .ok()
            .flatten()
            .unwrap_or_else(|| "fr".to_string())
    }

    async fn list_libraries(&self) -> Result<Vec<DlnaLibrary>, DlnaError> {
        let shared = self.shared().await;
        let libs = LibraryRepository::find_all(&*self.pool)
            .await
            .map_err(|e| DlnaError::Library(format!("list_libraries: {e}")))?;

        Ok(libs
            .into_iter()
            .filter(|l| shared.contains(&l.id))
            .map(|l| DlnaLibrary {
                id: l.id,
                name: l.name,
            })
            .collect())
    }

    async fn list_artists(&self, library_id: i64) -> Result<Vec<DlnaArtist>, DlnaError> {
        self.ensure_shared(Some(library_id)).await?;
        let artists =
            LibraryArtistRepository::find_all_artists_by_library_id(&*self.pool, library_id)
                .await
                .map_err(|e| DlnaError::Library(format!("list_artists: {e}")))?;

        Ok(artists
            .into_iter()
            .map(|a| DlnaArtist {
                id: a.id,
                name: a.name,
                album_count: a.total_albums.max(0) as u32,
            })
            .collect())
    }

    async fn list_albums(&self, library_id: i64) -> Result<Vec<DlnaAlbum>, DlnaError> {
        self.ensure_shared(Some(library_id)).await?;
        let albums = LibraryAlbumRepository::find_all_albums_by_library_id(
            &*self.pool,
            library_id,
            None,
        )
        .await
        .map_err(|e| DlnaError::Library(format!("list_albums: {e}")))?;

        Ok(albums.into_iter().map(album_view_to_dlna).collect())
    }

    async fn list_albums_by_artist(
        &self,
        library_id: i64,
        artist_id: &str,
    ) -> Result<Vec<DlnaAlbum>, DlnaError> {
        self.ensure_shared(Some(library_id)).await?;
        let albums =
            LibraryAlbumRepository::find_albums_by_artist_id(&*self.pool, library_id, artist_id, false)
                .await
                .map_err(|e| DlnaError::Library(format!("list_albums_by_artist: {e}")))?;

        Ok(albums.into_iter().map(album_view_to_dlna).collect())
    }

    async fn list_tracks_by_album(
        &self,
        library_id: i64,
        album_id: &str,
    ) -> Result<Vec<DlnaTrack>, DlnaError> {
        self.ensure_shared(Some(library_id)).await?;
        let tracks = LibraryTrackRepository::find_all_tracks_album_by_library_id(
            &*self.pool,
            library_id,
            album_id.to_string(),
        )
        .await
        .map_err(|e| DlnaError::Library(format!("list_tracks_by_album: {e}")))?;

        Ok(tracks.into_iter().map(track_view_to_dlna).collect())
    }

    async fn track_path(&self, track_id: &str) -> Result<PathBuf, DlnaError> {
        let library = LibraryAccessRepository::library_of_track(&*self.pool, track_id).await.ok().flatten();
        self.ensure_shared(library).await?;
        let track =
            LibraryTrackRepository::find_track_by_id(&*self.pool, track_id.to_string())
                .await
                .map_err(|e| DlnaError::Library(format!("track_path lookup: {e}")))?;
        Ok(PathBuf::from(track.path))
    }

    async fn track_duration(&self, track_id: &str) -> Option<f64> {
        LibraryTrackRepository::find_track_by_id(&*self.pool, track_id.to_string())
            .await
            .ok()?
            .duration
            .filter(|d| *d > 0.0)
    }

    async fn cover_path(&self, kind: CoverKind, id: &str) -> Result<PathBuf, DlnaError> {
        // Pochettes d'albums et de morceaux : de bibliothèques partagées seulement
        match kind {
            CoverKind::Album => self.ensure_shared(LibraryAccessRepository::library_of_album(&*self.pool, id).await.ok().flatten()).await?,
            CoverKind::Track => self.ensure_shared(LibraryAccessRepository::library_of_track(&*self.pool, id).await.ok().flatten()).await?,
            CoverKind::Artist => {}
        }
        let resolved: Option<String> = match kind {
            CoverKind::Album => {
                let view = LibraryAlbumRepository::find_album_by_id(&*self.pool, id.to_string())
                    .await
                    .map_err(|e| DlnaError::Library(format!("cover_path album: {e}")))?;
                view.cover_url
                    .filter(is_local_path)
                    .or_else(|| view.thumbnail_path.filter(is_local_path))
            }
            CoverKind::Artist => {
                let view = LibraryArtistRepository::find_artist_by_id(&*self.pool, id.to_string(), None)
                    .await
                    .map_err(|e| DlnaError::Library(format!("cover_path artist: {e}")))?;
                view.thumbnail_path.filter(is_local_path)
            }
            CoverKind::Track => {
                let view = LibraryTrackRepository::find_track_by_id(&*self.pool, id.to_string())
                    .await
                    .map_err(|e| DlnaError::Library(format!("cover_path track: {e}")))?;
                view.thumbnail_path.filter(is_local_path)
            }
        };

        resolved
            .map(PathBuf::from)
            .ok_or_else(|| DlnaError::Library(format!("no cover for {:?} {}", kind, id)))
    }

    async fn list_root_folders(&self, library_id: i64) -> Result<Vec<DlnaFolder>, DlnaError> {
        self.ensure_shared(Some(library_id)).await?;
        let dirs = LibraryDirRepository::find_all_by_library_id(&*self.pool, library_id)
            .await
            .map_err(|e| DlnaError::Library(format!("list_root_folders: {e}")))?;

        Ok(dirs
            .into_iter()
            .map(|d| {
                let name = Path::new(&d.path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&d.name)
                    .to_string();
                DlnaFolder { path: d.path, name }
            })
            .collect())
    }

    async fn list_folder_entries(
        &self,
        library_id: i64,
        path: &str,
    ) -> Result<FolderEntries, DlnaError> {
        self.ensure_shared(Some(library_id)).await?;
        // Même lecture que la vue Dossiers : hors des dossiers importés, refus ; les pistes
        // d'une image SACD ou d'une feuille CUE à la place de leur fichier.
        let entries = folder_browse::list_directory(&self.pool, library_id, path.to_string())
            .await
            .map_err(|e| DlnaError::Library(format!("list_folder_entries: {e}")))?;

        let mut subfolders: Vec<DlnaFolder> = Vec::new();
        let mut track_ids: Vec<String> = Vec::new();
        for entry in entries {
            if entry.is_dir {
                subfolders.push(DlnaFolder { path: entry.path, name: entry.name });
            } else {
                track_ids.extend(entry.track_id);
            }
        }

        let mut views = LibraryTrackRepository::find_views_by_ids(&*self.pool, &track_ids)
            .await
            .map_err(|e| DlnaError::Library(format!("list_folder_entries tracks: {e}")))?;
        // Sans numéro de piste ni titre pour les départager, l'ordre du dossier reste.
        let place: HashMap<&str, usize> = track_ids.iter().enumerate().map(|(i, id)| (id.as_str(), i)).collect();
        views.sort_by_key(|view| place.get(view.id.as_str()).copied());
        let mut tracks: Vec<DlnaTrack> = views.into_iter().map(track_view_to_dlna).collect();

        // Tracks by track_number then title (folders are already sorted)
        tracks.sort_by(|a, b| match (a.track_number, b.track_number) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
        });

        Ok(FolderEntries { subfolders, tracks })
    }
}

// ─── View → DTO mappers ──────────────────────────────────────────────

fn album_view_to_dlna(
    a: crate::query::album::album_list_row::AlbumListRow,
) -> DlnaAlbum {
    let has_cover = a.cover_url.as_ref().is_some_and(is_local_path);
    DlnaAlbum {
        id: a.id,
        title: a.title,
        artist: if a.artist.is_empty() { None } else { Some(a.artist) },
        year: a.year.and_then(|y| u16::try_from(y).ok()),
        track_count: a.total_tracks.max(0) as u32,
        has_cover,
    }
}

fn track_view_to_dlna(
    t: crate::query::track::track_list_row::TrackListRow,
) -> DlnaTrack {
    let mime_type = t
        .mime_type
        .clone()
        .unwrap_or_else(|| mime_of_extension(&t.extension).to_string());
    let has_cover = t.thumbnail_path.as_ref().is_some_and(is_local_path);
    let image_track = is_virtual(&t.path);

    DlnaTrack {
        id: t.id,
        title: t.title,
        artist: t.artist,
        album: t.album,
        track_number: t.track_number.and_then(|n| u16::try_from(n).ok()),
        duration_seconds: t.duration.map(|d| d.round() as u32),
        sample_rate: t.sample_rate.and_then(|s| u32::try_from(s).ok()),
        bits_per_sample: t.bits_per_sample.and_then(|b| u32::try_from(b).ok()),
        bitrate: t.bitrate.and_then(|b| u32::try_from(b).ok()),
        channels: t.channels.and_then(|c| u8::try_from(c).ok()),
        file_size: t.file_size.and_then(|s| u64::try_from(s).ok()),
        mime_type,
        image_track,
        has_cover,
    }
}

/// True if `s` looks like a usable local filesystem path.
/// Filters out empty strings and HTTP(S) URLs that occasionally end up in
/// `cover_url` when the Deezer download fallback couldn't save locally.
fn is_local_path(s: &String) -> bool {
    !s.is_empty()
        && !s.starts_with("http://")
        && !s.starts_with("https://")
}
