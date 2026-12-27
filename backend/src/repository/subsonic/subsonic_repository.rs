use std::collections::HashMap;

use serde::Serialize;
use sqlx::SqlitePool;

use crate::query::track::track_list_row::{TrackListRow, track_view_sql};
use crate::utils::string::string::json_list;

/// Accès Subsonic d'un profil.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SubsonicCredential {
    pub profil_id: i64,
    pub login: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

pub struct SubsonicRepository;

impl SubsonicRepository {

    /// L'accès de cet identifiant, tant que son profil et son compte sont actifs : un
    /// compte désactivé ou supprimé perd aussi ses lecteurs Subsonic.
    pub async fn find_by_login(pool: &SqlitePool, login: &str) -> Result<Option<SubsonicCredential>, sqlx::Error> {
        sqlx::query_as(
            "SELECT s.profil_id, s.login, s.password, s.created_at, s.last_used_at
             FROM subsonic_credentials s
             JOIN profil p ON p.id = s.profil_id AND p.is_active = 1
             JOIN users u ON u.id = p.user_id AND u.is_active = 1
             WHERE s.login = ?",
        )
        .bind(login)
        .fetch_optional(pool)
        .await
    }

    pub async fn find_by_profile(pool: &SqlitePool, profile_id: i64) -> Result<Option<SubsonicCredential>, sqlx::Error> {
        sqlx::query_as("SELECT profil_id, login, password, created_at, last_used_at FROM subsonic_credentials WHERE profil_id = ?")
            .bind(profile_id)
            .fetch_optional(pool)
            .await
    }

    pub async fn login_taken(pool: &SqlitePool, login: &str, profile_id: i64) -> Result<bool, sqlx::Error> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM subsonic_credentials WHERE login = ? AND profil_id != ?")
            .bind(login)
            .bind(profile_id)
            .fetch_one(pool)
            .await?;
        Ok(count > 0)
    }

    /// Crée ou remplace l'accès du profil (nouveau mot de passe).
    pub async fn upsert(pool: &SqlitePool, profile_id: i64, login: &str, password: &str) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO subsonic_credentials (profil_id, login, password) VALUES (?, ?, ?)
             ON CONFLICT(profil_id) DO UPDATE SET login = excluded.login, password = excluded.password,
             created_at = CURRENT_TIMESTAMP, last_used_at = NULL",
        )
        .bind(profile_id)
        .bind(login)
        .bind(password)
        .execute(pool)
        .await?;
        Ok(())
    }

    pub async fn delete(pool: &SqlitePool, profile_id: i64) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM subsonic_credentials WHERE profil_id = ?").bind(profile_id).execute(pool).await?;
        Ok(())
    }

    pub async fn touch(pool: &SqlitePool, profile_id: i64) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE subsonic_credentials SET last_used_at = CURRENT_TIMESTAMP WHERE profil_id = ?")
            .bind(profile_id)
            .execute(pool)
            .await?;
        Ok(())
    }

    /// Des morceaux par identifiant, dans l'ordre demandé.
    pub async fn tracks_by_ids(pool: &SqlitePool, ids: &[String]) -> Result<Vec<TrackListRow>, sqlx::Error> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        // La liste passe en JSON, dans une seule valeur liée : sa longueur n'a pas de limite.
        let rows: Vec<TrackListRow> = sqlx::query_as(track_view_sql("WHERE lt.id IN (SELECT value FROM json_each(?))"))
            .bind(json_list(ids))
            .fetch_all(pool)
            .await?;
        let by_id: HashMap<&str, &TrackListRow> = rows.iter().map(|row| (row.id.as_str(), row)).collect();
        Ok(ids.iter().filter_map(|id| by_id.get(id.as_str()).map(|row| (*row).clone())).collect())
    }

    /// Écoutes par album d'une bibliothèque : (album, écoutes, dernière écoute).
    pub async fn album_plays(pool: &SqlitePool, library_id: i64) -> Result<Vec<(String, i64, Option<String>)>, sqlx::Error> {
        sqlx::query_as(
            "SELECT library_album_id, SUM(play_count), MAX(last_played_at) FROM library_tracks
             WHERE library_id = ? AND library_album_id IS NOT NULL GROUP BY library_album_id",
        )
        .bind(library_id)
        .fetch_all(pool)
        .await
    }
}
