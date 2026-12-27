use sqlx::SqlitePool;

use crate::utils::string::string::json_list;

/// Pochette d'une piste : celle de son album, sinon sa vignette.
const COVER: &str = "COALESCE(NULLIF(la.cover_url, ''), lc.thumbnail_path)";

/// Pochettes des collections de la barre latérale : playlists, titres aimés, historique.
pub struct CoverRepository;

impl CoverRepository {
    /// Playlists du profil (hors mix) : (id, règles si elle est auto).
    pub async fn sidebar_playlists(pool: &SqlitePool, profile_id: i64) -> Result<Vec<(i64, Option<String>)>, sqlx::Error> {
        sqlx::query_as("SELECT id, CASE WHEN is_smart = 1 THEN rules END FROM playlists WHERE profil_id = ? AND is_mix = 0")
        .bind(profile_id)
        .fetch_all(pool)
        .await
    }

    /// Pochettes des premiers morceaux de la playlist, dans son ordre.
    pub async fn of_playlist(pool: &SqlitePool, playlist_id: i64, limit: i64) -> Result<Vec<String>, sqlx::Error> {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT {COVER} FROM playlist_items pi
             JOIN library_tracks lt ON lt.id = pi.library_track_id
             LEFT JOIN library_albums la ON la.id = lt.library_album_id
             LEFT JOIN library_cache lc ON lc.id = lt.cache_id
             WHERE pi.playlist_id = ? AND {COVER} IS NOT NULL
             ORDER BY pi.sort_index, pi.id LIMIT {limit}"
        )))
        .bind(playlist_id)
        .fetch_all(pool)
        .await
    }

    /// Pochettes des derniers titres aimés.
    pub async fn of_liked(pool: &SqlitePool, profile_id: i64, limit: i64) -> Result<Vec<String>, sqlx::Error> {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT {COVER} FROM track_liked tl
             JOIN library_files lf ON lf.path = tl.path
             JOIN library_tracks lt ON lt.file_id = lf.id
             LEFT JOIN library_albums la ON la.id = lt.library_album_id
             LEFT JOIN library_cache lc ON lc.id = lt.cache_id
             WHERE tl.profil_id = ?1 AND {COVER} IS NOT NULL
               AND lt.library_id IN (SELECT id FROM library WHERE profil_id = ?1)
             ORDER BY tl.created_at DESC LIMIT {limit}"
        )))
        .bind(profile_id)
        .fetch_all(pool)
        .await
    }

    /// Pochettes des derniers morceaux écoutés.
    pub async fn of_recent(pool: &SqlitePool, profile_id: i64, limit: i64) -> Result<Vec<String>, sqlx::Error> {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT {COVER} FROM recent_files rf
             JOIN library_files lf ON lf.path = rf.path
             JOIN library_tracks lt ON lt.file_id = lf.id
             LEFT JOIN library_albums la ON la.id = lt.library_album_id
             LEFT JOIN library_cache lc ON lc.id = lt.cache_id
             WHERE rf.profil_id = ?1 AND {COVER} IS NOT NULL
               AND lt.library_id IN (SELECT id FROM library WHERE profil_id = ?1)
             ORDER BY rf.last_played_at DESC LIMIT {limit}"
        )))
        .bind(profile_id)
        .fetch_all(pool)
        .await
    }

    /// Pochette de chacune de ces pistes : (id de piste, pochette), ordre libre.
    pub async fn of_tracks(pool: &SqlitePool, ids: &[String]) -> Result<Vec<(String, String)>, sqlx::Error> {
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT lt.id, {COVER} FROM library_tracks lt
             LEFT JOIN library_albums la ON la.id = lt.library_album_id
             LEFT JOIN library_cache lc ON lc.id = lt.cache_id
             WHERE lt.id IN (SELECT value FROM json_each(?)) AND {COVER} IS NOT NULL"
        )))
        .bind(json_list(ids))
        .fetch_all(pool)
        .await
    }
}
