use sqlx::Error;

use crate::entity::playlist::playlist::TrackRefRow;
use crate::query::track::track_list_row::{TrackListRow, track_view_sql};
use crate::{entity::playlist::playlist_item::PlaylistItem, query::playlist::playlist_track_row::PlaylistTrackRow};

pub struct PlaylistItemRepository;

impl PlaylistItemRepository {

    pub async fn find_by_id<'e, E>(exec: E, id: i64) -> Result<Option<PlaylistItem>, Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>
    {
        let item = sqlx::query_as::<_, PlaylistItem>(
            r#"
            SELECT
                id,
                playlist_id,
                library_track_id,
                sort_index,
                created_at
            FROM playlist_items
            WHERE id = ?
            "#,
        )
        .bind(id)
        .fetch_optional(exec)
        .await?;

        Ok(item)
    }

    pub async fn find_all_tracks_by_playlist_id<'e, E>(
        exec: E,
        playlist_id: i64,
    ) -> Result<Vec<PlaylistTrackRow>, Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>
    {
        let items = sqlx::query_as::<_, PlaylistTrackRow>(
            r#"
            SELECT
                pi.id                AS playlist_item_id,
                pi.playlist_id       AS playlist_id,
                pi.sort_index        AS sort_index,

                lt.id                AS library_track_id,
                lt.title             AS title,
                lt.duration          AS duration,
                lt.play_count        AS play_count,
                lt.track_number      AS track_number,
                lt.disc_number       AS disc_number,

                la.id                AS album_id,
                la.title             AS album_title,

                ar.id                AS artist_id,
                ar.name              AS artist_name,

                lf.path              AS path,
                lc.thumbnail_path    AS thumbnail_path
            FROM playlist_items pi
            INNER JOIN library_tracks lt
                ON lt.id = pi.library_track_id
            LEFT JOIN library_files lf
                ON lf.id = lt.file_id
            LEFT JOIN library_cache lc
                ON lc.id = lt.cache_id
            LEFT JOIN library_albums la
                ON la.id = lt.library_album_id
            LEFT JOIN artists ar
                ON ar.id = lt.artist_id
            WHERE pi.playlist_id = ?
            ORDER BY pi.sort_index ASC, pi.id ASC
            "#,
        )
        .bind(playlist_id)
        .fetch_all(exec)
        .await?;

        Ok(items)
    }



    /// Morceaux de la playlist, dans l'ordre.
    pub async fn track_ids<'e, E>(exec: E, playlist_id: i64) -> Result<Vec<String>, Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query_scalar("SELECT library_track_id FROM playlist_items WHERE playlist_id = ? ORDER BY sort_index, id")
            .bind(playlist_id)
            .fetch_all(exec)
            .await
    }

    pub async fn delete_playlist_item<'e, E>(exec: E, id: i64) -> Result<u64, Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>
    {
        let result = sqlx::query(
            r#"
            DELETE FROM playlist_items
            WHERE id = ?
            "#,
        )
        .bind(id)
        .execute(exec)
        .await?;

        Ok(result.rows_affected())
    }

    pub async fn delete_all<'e, E>(exec: E, playlist_id: i64) -> Result<(), Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query("DELETE FROM playlist_items WHERE playlist_id = ?").bind(playlist_id).execute(exec).await.map(|_| ())
    }

    /// Pistes de la playlist pour un export, dans l'ordre (`sort_index` fait partie des données).
    pub async fn track_refs<'e, E>(exec: E, playlist_id: i64) -> Result<Vec<TrackRefRow>, Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query_as(
            "SELECT lf.path, lt.title, a.name, la.title,
                    COALESCE(lt.duration, lc.duration)
               FROM playlist_items pi
               JOIN library_tracks lt ON lt.id = pi.library_track_id
               JOIN library_files  lf ON lf.id = lt.file_id
          LEFT JOIN library_cache  lc ON lc.id = lt.cache_id
          LEFT JOIN library_albums la ON la.id = lt.library_album_id
          LEFT JOIN artists         a ON  a.id = lt.artist_id
              WHERE pi.playlist_id = ?
           ORDER BY pi.sort_index, pi.id",
        )
        .bind(playlist_id)
        .fetch_all(exec)
        .await
    }

    /// Ajout sans erreur si le morceau y est déjà (contrainte d'unicité).
    pub async fn insert_if_absent<'e, E>(exec: E, playlist_id: i64, library_track_id: &str, sort_index: i64) -> Result<(), Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query("INSERT OR IGNORE INTO playlist_items (playlist_id, library_track_id, sort_index) VALUES (?, ?, ?)")
            .bind(playlist_id)
            .bind(library_track_id)
            .bind(sort_index)
            .execute(exec)
            .await
            .map(|_| ())
    }

    /// Ajoute à la suite, dans l'ordre reçu, les pistes de `track_ids` (tableau JSON) qui sont au
    /// profil ; celles qui sont déjà dans la playlist n'y bougent pas. Rend le nombre d'ajouts.
    pub async fn insert_all<'e, E>(exec: E, playlist_id: i64, track_ids: &str, profile_id: i64) -> Result<u64, Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query(
            "INSERT OR IGNORE INTO playlist_items (playlist_id, library_track_id, sort_index)
             SELECT ?1, lt.id, (SELECT COALESCE(MAX(sort_index), -1) + 1 FROM playlist_items WHERE playlist_id = ?1) + asked.key
               FROM json_each(?2) asked
               JOIN library_tracks lt ON lt.id = asked.value
               JOIN library l ON l.id = lt.library_id
              WHERE l.profil_id = ?3
           ORDER BY asked.key",
        )
        .bind(playlist_id)
        .bind(track_ids)
        .bind(profile_id)
        .execute(exec)
        .await
        .map(|done| done.rows_affected())
    }

    /// Dans chaque playlist qui contient une des pistes `old`, met `new` d'un bloc à la place de la
    /// première et retire les autres. Rend le nombre de playlists touchées.
    pub async fn replace_tracks(conn: &mut sqlx::SqliteConnection, old: &[String], new: &[String]) -> Result<usize, Error> {
        let mut places: std::collections::BTreeMap<i64, i64> = Default::default();
        for id in old {
            let found: Vec<(i64, i64)> = sqlx::query_as("SELECT playlist_id, sort_index FROM playlist_items WHERE library_track_id = ?")
                .bind(id)
                .fetch_all(&mut *conn)
                .await?;
            for (playlist, index) in found {
                places.entry(playlist).and_modify(|first| *first = index.min(*first)).or_insert(index);
            }
        }
        for (&playlist, &first) in &places {
            for id in old {
                sqlx::query("DELETE FROM playlist_items WHERE playlist_id = ? AND library_track_id = ?").bind(playlist).bind(id).execute(&mut *conn).await?;
            }
            sqlx::query("UPDATE playlist_items SET sort_index = sort_index + ? WHERE playlist_id = ? AND sort_index >= ?")
                .bind(new.len() as i64)
                .bind(playlist)
                .bind(first)
                .execute(&mut *conn)
                .await?;
            for (i, id) in new.iter().enumerate() {
                Self::insert_if_absent(&mut *conn, playlist, id, first + i as i64).await?;
            }
            super::playlist_repository::PlaylistRepository::recalculate_stats(&mut *conn, playlist).await?;
        }
        Ok(places.len())
    }

    /// Pistes de la playlist au format de la vue tableau, dans l'ordre.
    pub async fn find_track_views<'e, E>(exec: E, playlist_id: i64) -> Result<Vec<TrackListRow>, Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query_as::<_, TrackListRow>(track_view_sql(
            "INNER JOIN playlist_items pi ON pi.library_track_id = lt.id
             WHERE pi.playlist_id = ?
             ORDER BY pi.sort_index ASC, pi.id ASC",
        ))
        .bind(playlist_id)
        .fetch_all(exec)
        .await
    }

}
