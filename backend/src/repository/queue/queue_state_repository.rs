use sqlx::SqlitePool;


use crate::query::queue::queue_state_row::QueueStateRow;
use crate::{entity::queue::queue_state::QueueState, repository::queue::queue_track_repository::QueueTrackRepository};
use crate::entity::queue::queue_track::QueueTrack;

pub struct QueueStateRepository;

impl QueueStateRepository {

    /// Le profil a-t-il déjà sa file d'attente ?
    pub async fn exists<'e, E>(exec: E, profile_id: i64) -> Result<bool, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>
    {
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM queue_state WHERE profil_id = ?)")
            .bind(profile_id)
            .fetch_one(exec)
            .await
    }

    /// Crée la file d'attente (vide) d'un profil ; sans effet s'il en a une.
    pub async fn insert<'e, E>(exec: E, profile_id: i64) -> Result<(), sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>
    {
        sqlx::query("INSERT OR IGNORE INTO queue_state (profil_id) VALUES (?)")
            .bind(profile_id)
            .execute(exec)
            .await
            .map(|_| ())
    }

    pub async fn get_queue(
        pool: &SqlitePool,
        profile_id: i64
    ) -> Result<QueueStateRow, sqlx::Error>
    {

        let queue_state: QueueState = Self::get_queue_state_by_profile_id(pool, profile_id).await?;

        // get_queue_tracks_by_profile_id
        let queue_tracks: Vec<QueueTrack> = QueueTrackRepository::get_queue_tracks_by_profile_id(pool, profile_id).await?;

        Ok(QueueStateRow{
            profile_id: queue_state.profile_id,
            current_index: queue_state.current_index,
            is_shuffled: queue_state.is_shuffled,
            repeat_mode: queue_state.repeat_mode,
            tracks: queue_tracks,
        })
    }

    pub async fn get_queue_state_by_profile_id<'e, E>(
            exec: E,
            profile_id: i64
        ) -> Result<QueueState, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>
    {

            let queue_state: QueueState = sqlx::query_as::<_, QueueState>(
                r#"
                SELECT
                qs.profil_id,
                qs.current_index,
                qs.is_shuffled,
                qs.repeat_mode
                FROM queue_state qs
                WHERE qs.profil_id = ?
                LIMIT 1
                "#
            )
            .bind(profile_id)
            .fetch_one(exec)
            .await?;

            Ok(queue_state)
    }

    pub async fn clear_queue(pool: &SqlitePool, profile_id: i64) -> Result<(), sqlx::Error>
    {

        // On lance une transaction
        let mut tx: sqlx::Transaction<'_, sqlx::Sqlite> = pool.begin().await?;

        // 1. On remet l'état à zéro
        sqlx::query("UPDATE queue_state SET current_index = -1 WHERE profil_id = ?")
            .bind(profile_id)
            .execute(&mut *tx)
            .await?;

        // 2. On vide les pistes
        sqlx::query("DELETE FROM queue_tracks WHERE profil_id = ?")
            .bind(profile_id)
            .execute(&mut *tx)
            .await?;

        // On valide le tout !
        tx.commit().await?;

        Ok(())
    }

    /// Position dans la file, aléatoire et répétition.
    pub async fn update_state<'e, E>(
        exec: E,
        profile_id: i64,
        current_index: i32,
        is_shuffled: bool,
        repeat_mode: &str,
    ) -> Result<(), sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>
    {

        sqlx::query(
            r#"
            UPDATE queue_state
            SET current_index = ?, is_shuffled = ?, repeat_mode = ?
            WHERE profil_id = ?
            "#
        )
        .bind(current_index)
        .bind(is_shuffled)
        .bind(repeat_mode)
        .bind(profile_id)
        .execute(exec)
        .await?;

        Ok(())
    }

    /// Radio ou épisode dans le lecteur, devant la file.
    pub async fn media(pool: &SqlitePool, profile_id: i64) -> Result<(Option<String>, Option<i64>), sqlx::Error> {
        sqlx::query_as("SELECT radio_url, episode_id FROM queue_state WHERE profil_id = ?")
            .bind(profile_id)
            .fetch_optional(pool)
            .await
            .map(Option::unwrap_or_default)
    }

    pub async fn update_media(pool: &SqlitePool, profile_id: i64, radio_url: Option<&str>, episode_id: Option<i64>) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE queue_state SET radio_url = ?, episode_id = ? WHERE profil_id = ?")
            .bind(radio_url)
            .bind(episode_id)
            .bind(profile_id)
            .execute(pool)
            .await
            .map(|_| ())
    }
}
