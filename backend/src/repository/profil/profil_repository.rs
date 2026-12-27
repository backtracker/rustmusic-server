use crate::repository::queue::queue_state_repository::QueueStateRepository;
use crate::response::account::ProfilData;
use karbon::http::AppState;

/// Le profil d'origine, créé avec la base : un déclencheur interdit de le supprimer.
pub const DEFAULT_PROFIL: i64 = 1;

pub struct ProfilRepository;

impl ProfilRepository {

    /// Les profils actifs d'un compte.
    pub async fn find_by_user(
        state: &AppState,
        user_id: &str,
    ) -> Result<Vec<ProfilData>, sqlx::Error> {

        let profils: Vec<ProfilData> = sqlx::query_as(
            r#"
            SELECT id, name, avatar, icon, color, role, is_active
            FROM profil
            WHERE user_id = ?
              AND is_active = 1
            ORDER BY id
            "#,
        )
        .bind(user_id)
        .fetch_all(state.db.pool())
        .await?;

        Ok(profils)
    }

    /// Rattache le profil par défaut (id 1, créé par la migration) au
    /// compte donné, en le renommant — le geste de l'assistant
    /// d'installation.
    pub async fn assign_default_to_user(
        conn: &mut sqlx::SqliteConnection,
        user_id: &str,
        name: &str,
    ) -> Result<(), sqlx::Error> {

        sqlx::query(
            r#"
            UPDATE profil
            SET name = ?,
                user_id = ?,
                role = 'admin',
                updated_at = CURRENT_TIMESTAMP
            WHERE id = 1
            "#,
        )
        .bind(name)
        .bind(user_id)
        .execute(conn)
        .await?;

        Ok(())
    }

    /// Un profil actif du compte, `None` s'il n'est pas à lui.
    pub async fn find_owned(
        state: &AppState,
        id: i64,
        user_id: &str,
    ) -> Result<Option<ProfilData>, sqlx::Error> {

        sqlx::query_as(
            r#"
            SELECT id, name, avatar, icon, color, role, is_active
            FROM profil
            WHERE id = ? AND user_id = ? AND is_active = 1
            "#,
        )
        .bind(id)
        .bind(user_id)
        .fetch_optional(state.db.pool())
        .await
    }

    /// Crée un profil pour un compte et retourne son id.
    pub async fn insert(
        conn: &mut sqlx::SqliteConnection,
        user_id: &str,
        name: &str,
        color: &str,
        icon: Option<&str>,
    ) -> Result<i64, sqlx::Error> {

        let result = sqlx::query("INSERT INTO profil (user_id, name, color, icon, role) VALUES (?, ?, ?, ?, 'user')")
            .bind(user_id)
            .bind(name)
            .bind(color)
            .bind(icon)
            .execute(&mut *conn)
            .await?;

        let id = result.last_insert_rowid();

        //Sa file d'attente (vide), comme le profil par défaut créé par la migration
        QueueStateRepository::insert(conn, id).await?;

        Ok(id)
    }

    /// Tous les profils, actifs ou non, pour un export : (id, nom, couleur, avatar, bio, rôle).
    #[allow(clippy::type_complexity)]
    pub async fn find_all_for_export<'e, E>(exec: E) -> Result<Vec<(i64, String, String, Option<String>, Option<String>, String)>, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query_as("SELECT id, name, color, avatar, bio, role FROM profil ORDER BY id").fetch_all(exec).await
    }

    /// Le profil de ce nom, celui du compte d'abord : deux comptes peuvent avoir le même.
    pub async fn find_id_by_name<'e, E>(exec: E, user_id: &str, name: &str) -> Result<Option<i64>, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query_scalar("SELECT id FROM profil WHERE name = ? ORDER BY user_id IS ? DESC, id LIMIT 1")
            .bind(name)
            .bind(user_id)
            .fetch_optional(exec)
            .await
    }

    /// Présentation d'un profil recréé depuis un export.
    pub async fn set_bio<'e, E>(exec: E, id: i64, bio: Option<&str>) -> Result<(), sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query("UPDATE profil SET bio = ? WHERE id = ?").bind(bio).bind(id).execute(exec).await.map(|_| ())
    }

    /// Nom, couleur et icône d'un profil du compte.
    pub async fn update(
        state: &AppState,
        id: i64,
        user_id: &str,
        name: &str,
        color: &str,
        icon: Option<&str>,
    ) -> Result<(), sqlx::Error> {

        sqlx::query(
            r#"
            UPDATE profil
            SET name = ?, color = ?, icon = ?, updated_at = CURRENT_TIMESTAMP
            WHERE id = ? AND user_id = ?
            "#,
        )
        .bind(name)
        .bind(color)
        .bind(icon)
        .bind(id)
        .bind(user_id)
        .execute(state.db.pool())
        .await?;

        Ok(())
    }

    /// Fichier de l'avatar d'un profil (nom dans le dossier des avatars).
    pub async fn set_avatar(
        state: &AppState,
        id: i64,
        avatar: Option<&str>,
    ) -> Result<(), sqlx::Error> {

        sqlx::query("UPDATE profil SET avatar = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
            .bind(avatar)
            .bind(id)
            .execute(state.db.pool())
            .await?;

        Ok(())
    }

    /// Tous les profils d'un compte, inactifs compris : identifiant et avatar.
    pub async fn find_all_of_user(state: &AppState, user_id: &str) -> Result<Vec<(i64, Option<String>)>, sqlx::Error> {
        sqlx::query_as("SELECT id, avatar FROM profil WHERE user_id = ? ORDER BY id")
            .bind(user_id)
            .fetch_all(state.db.pool())
            .await
    }

    /// Confie un profil à un autre compte.
    pub async fn give_to(conn: &mut sqlx::SqliteConnection, id: i64, user_id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE profil SET user_id = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
            .bind(user_id)
            .bind(id)
            .execute(conn)
            .await?;

        Ok(())
    }

    /// Supprime un profil : ses bibliothèques et playlists partent en cascade.
    /// Impossible pour [`DEFAULT_PROFIL`].
    pub async fn delete(conn: &mut sqlx::SqliteConnection, id: i64) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM profil WHERE id = ?")
            .bind(id)
            .execute(conn)
            .await?;

        Ok(())
    }
}
