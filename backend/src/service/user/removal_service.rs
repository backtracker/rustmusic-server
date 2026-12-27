//! Supprimer un profil ou un compte, avec ce qu'ils laissent sur le disque : avatars et
//! podcasts téléchargés. Les fichiers de musique ne sont jamais touchés.

use karbon::error::AppResult;
use karbon::http::AppState;

use crate::repository::profil::{DEFAULT_PROFIL, ProfilRepository};
use crate::repository::user::UserRepository;
use crate::service::podcast::podcast_service::LeftFiles;
use crate::utils::storage::avatar::remove_avatar_file;

/// Les fichiers d'un profil : à lister avant de l'effacer de la base, à supprimer après.
struct ProfilFiles {
    avatar: Option<String>,
    podcasts: LeftFiles,
}

impl ProfilFiles {
    async fn of(state: &AppState, id: i64, avatar: Option<String>) -> AppResult<Self> {
        Ok(Self { avatar, podcasts: LeftFiles::of_profile(state.db.pool(), id).await? })
    }

    fn remove(self) {
        remove_avatar_file(self.avatar.as_deref());
        self.podcasts.remove();
    }
}

pub struct RemovalService;

impl RemovalService {

    /// Supprime un profil : ses bibliothèques, playlists et favoris partent avec lui.
    pub async fn delete_profil(state: &AppState, id: i64, avatar: Option<String>) -> AppResult<()> {
        let files = ProfilFiles::of(state, id, avatar).await?;

        let mut conn = state.db.pool().acquire().await?;
        ProfilRepository::delete(&mut conn, id).await?;
        drop(conn);

        files.remove();
        Ok(())
    }

    /// Supprime un compte et ses profils, tout ou rien. Le profil d'origine du serveur ne
    /// peut pas être supprimé : il passe, intact, à l'administrateur qui supprime le compte.
    pub async fn delete_account(state: &AppState, user_id: &str, admin_id: &str) -> AppResult<()> {
        let profils = ProfilRepository::find_all_of_user(state, user_id).await?;

        let mut files = Vec::new();
        for (id, avatar) in &profils {
            if *id != DEFAULT_PROFIL {
                files.push(ProfilFiles::of(state, *id, avatar.clone()).await?);
            }
        }

        let mut tx = state.db.pool().begin().await?;
        for (id, _) in &profils {
            if *id == DEFAULT_PROFIL {
                ProfilRepository::give_to(&mut tx, *id, admin_id).await?;
            } else {
                ProfilRepository::delete(&mut tx, *id).await?;
            }
        }
        UserRepository::delete(&mut tx, user_id).await?;
        tx.commit().await?;

        files.into_iter().for_each(ProfilFiles::remove);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TestServer;

    async fn count(state: &AppState, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(state.db.pool()).await.unwrap()
    }

    #[tokio::test]
    async fn deleting_an_account_takes_its_profiles_and_leaves_the_others() {
        let server = TestServer::with_admin().await;
        let state = &server.state;
        server.add_user("user-2", "alice", "alice@exemple.com", None).await;
        let kept = server.add_profil("user-1", "David").await;
        let gone = [server.add_profil("user-2", "Alice").await, server.add_profil("user-2", "Enfants").await];
        for profil in [kept, gone[0], gone[1]] {
            for sql in ["INSERT INTO library (profil_id, name) VALUES (?, 'L')", "INSERT INTO playlists (profil_id, name) VALUES (?, 'P')"] {
                sqlx::query(sql).bind(profil).execute(state.db.pool()).await.unwrap();
            }
        }

        RemovalService::delete_account(state, "user-2", "user-1").await.unwrap();

        assert_eq!(count(state, "SELECT COUNT(*) FROM users").await, 1);
        assert_eq!(count(state, "SELECT COUNT(*) FROM profil WHERE id <> 1").await, 1);
        assert_eq!(count(state, "SELECT COUNT(*) FROM library").await, 1);
        assert_eq!(count(state, "SELECT COUNT(*) FROM playlists WHERE profil_id <> 1").await, 1);
        assert!(ProfilRepository::find_owned(state, kept, "user-1").await.unwrap().is_some());
        server.cleanup().await;
    }

    #[tokio::test]
    async fn the_original_profile_goes_to_the_admin_who_deletes_the_account() {
        let server = TestServer::with_admin().await;
        let state = &server.state;
        server.add_user("user-2", "alice", "alice@exemple.com", Some("admin")).await;
        sqlx::query("UPDATE profil SET user_id = 'user-1' WHERE id = 1").execute(state.db.pool()).await.unwrap();
        sqlx::query("INSERT INTO library (profil_id, name) VALUES (1, 'Salon')").execute(state.db.pool()).await.unwrap();

        RemovalService::delete_account(state, "user-1", "user-2").await.unwrap();

        assert_eq!(count(state, "SELECT COUNT(*) FROM users").await, 1);
        assert!(ProfilRepository::find_owned(state, 1, "user-2").await.unwrap().is_some());
        assert_eq!(count(state, "SELECT COUNT(*) FROM library WHERE profil_id = 1").await, 1);
        server.cleanup().await;
    }
}
