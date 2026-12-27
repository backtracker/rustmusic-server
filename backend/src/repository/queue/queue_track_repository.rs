use crate::entity::queue::queue_track::QueueTrack;


pub struct QueueTrackRepository;

impl QueueTrackRepository {

    pub async fn get_queue_tracks_by_profile_id<'e, E>(
            exec: E,
            profile_id: i64
        ) -> Result<Vec<QueueTrack>, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>
    {

            let tracks: Vec<QueueTrack> = sqlx::query_as::<_, QueueTrack>(
            // Une file enregistrée sans titre (« Inconnu ») se complète depuis la
            // bibliothèque, qui connaît le morceau par son chemin.
            "SELECT
                q.queue_id,
                q.profil_id,
                q.position,
                q.path,
                COALESCE(NULLIF(NULLIF(q.title, ''), 'Inconnu'), c.title, q.title) AS title,
                COALESCE(q.artist, c.artist) AS artist,
                COALESCE(q.duration, c.duration) AS duration,
                COALESCE(q.cover, c.thumbnail_path) AS cover
             FROM queue_tracks q
             LEFT JOIN library_cache c ON c.path = q.path
             WHERE q.profil_id = ?
             ORDER BY q.position ASC"
        )
        .bind(profile_id)
        .fetch_all(exec)
        .await?;

        Ok(tracks)
    }

    /// Remplace les morceaux de la file d'un profil. À appeler dans une transaction.
    ///
    /// `queue_id` vient du client et doit être unique dans toute la base : un client qui
    /// change de profil peut renvoyer ceux de l'autre file. Un identifiant déjà pris en
    /// reçoit un neuf, plutôt que de faire échouer l'enregistrement.
    pub async fn replace_all(conn: &mut sqlx::SqliteConnection, profile_id: i64, tracks: &[QueueTrack]) -> Result<(), sqlx::Error>
    {
        sqlx::query("DELETE FROM queue_tracks WHERE profil_id = ?")
            .bind(profile_id)
            .execute(&mut *conn)
            .await?;

        for track in tracks {
            if !Self::insert(conn, profile_id, &track.queue_id, track).await? {
                Self::insert(conn, profile_id, &uuid::Uuid::new_v4().to_string(), track).await?;
            }
        }

        Ok(())
    }

    /// Ajoute un morceau à la file ; `false` si cet identifiant est déjà pris.
    async fn insert(conn: &mut sqlx::SqliteConnection, profile_id: i64, queue_id: &str, track: &QueueTrack) -> Result<bool, sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO queue_tracks
            (queue_id, profil_id, position, path, title, artist, duration, cover)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(queue_id) DO NOTHING
            "#
        )
        .bind(queue_id)
        .bind(profile_id)
        .bind(track.position)
        .bind(&track.path)
        .bind(&track.title)
        .bind(&track.artist)
        .bind(track.duration)
        .bind(&track.cover)
        .execute(conn)
        .await
        .map(|r| r.rows_affected() == 1)
    }

    /// Titre et artiste des morceaux de la file repris des tags relus par un scan de la
    /// bibliothèque : la file garde ceux du moment où le morceau y est entré.
    pub async fn refresh_from_library<'e, E>(exec: E, library_id: i64) -> Result<u64, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>
    {
        sqlx::query(
            r#"
            UPDATE queue_tracks
            SET title = COALESCE(NULLIF((SELECT c.title FROM library_cache c WHERE c.path = queue_tracks.path), ''), title),
                artist = COALESCE(NULLIF((SELECT c.artist FROM library_cache c WHERE c.path = queue_tracks.path), ''), artist)
            WHERE path IN (SELECT lf.path FROM library_files lf WHERE lf.library_id = ?)
            "#
        )
        .bind(library_id)
        .execute(exec)
        .await
        .map(|r| r.rows_affected())
    }

}
