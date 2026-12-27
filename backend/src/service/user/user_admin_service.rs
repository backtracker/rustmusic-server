use karbon::error::AppResult;
use karbon::http::AppState;
use karbon::security::Crypto;
use uuid::Uuid;

use crate::repository::profil::ProfilRepository;
use crate::repository::role::RoleRepository;
use crate::repository::session::SessionRepository;
use crate::repository::user::UserRepository;
use crate::service::auth::AuthService;

/// Compte validé par le contrôleur, prêt à créer.
pub struct NewUser {
    pub username: String,
    pub email: String,
    /// Vide : le compte reçoit une invitation pour choisir son mot de passe.
    pub password: String,
    /// Code du rôle (`admin` ou `user`).
    pub role: String,
}

/// Ce qu'un administrateur change sur un compte, déjà validé.
pub struct UserChanges<'a> {
    pub display_name: Option<&'a str>,
    pub email: &'a str,
    /// Code du rôle (`admin` ou `user`).
    pub role: &'a str,
    pub is_active: bool,
}

pub struct UserAdminService;

impl UserAdminService {

    /// Crée un compte, son rôle et son premier profil. Avec un mot de passe,
    /// il est provisoire (à changer à la première connexion) ; sans, une
    /// invitation part par email.
    pub async fn create(state: &AppState, data: NewUser) -> AppResult<String> {
        let invite = data.password.is_empty();

        //Sans mot de passe choisi : un hash d'un secret jetable, que personne
        //ne connaît, en attendant que l'invitation soit utilisée
        let password = if invite { Crypto::random_token(48) } else { data.password.clone() };
        let hash = AuthService::hash_password(&password).await?;

        let id = Uuid::new_v4().to_string();
        let mut tx = state.db.pool().begin().await?;

        UserRepository::insert(&mut tx, &id, &data.username, &data.email, &hash).await?;
        UserRepository::set_flags(&mut tx, &id, true, !invite).await?;

        let role_id = RoleRepository::find_or_create(&mut tx, &data.role, role_label(&data.role)).await?;
        UserRepository::assign_role(&mut tx, &id, &role_id).await?;

        ProfilRepository::insert(&mut tx, &id, &data.username, "#22c55e", None).await?;

        tx.commit().await?;

        if invite {
            AuthService::invite(state, &id, &data.username, &data.email).await?;
        }

        Ok(id)
    }

    /// Modifie un compte, tout ou rien. Le désactiver ferme ses sessions : ses appareils
    /// ne se renouvellent plus, même s'il est réactivé plus tard.
    pub async fn update(state: &AppState, user_id: &str, changes: UserChanges<'_>) -> AppResult<()> {
        let mut tx = state.db.pool().begin().await?;

        UserRepository::update_identity(&mut *tx, user_id, changes.display_name, changes.email).await?;

        let role_id = RoleRepository::find_or_create(&mut tx, changes.role, role_label(changes.role)).await?;
        UserRepository::clear_roles(&mut tx, user_id).await?;
        UserRepository::assign_role(&mut tx, user_id, &role_id).await?;

        UserRepository::set_active(&mut tx, user_id, changes.is_active).await?;
        if !changes.is_active {
            SessionRepository::revoke_all_for_user(&mut tx, user_id).await?;
        }

        tx.commit().await?;

        Ok(())
    }
}

/// Libellé d'un code de rôle.
fn role_label(code: &str) -> &'static str {
    if code == "admin" { "Administrateur" } else { "Utilisateur" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::client::ClientInfo;
    use crate::test_support::TestServer;

    #[tokio::test]
    async fn disabling_an_account_closes_its_sessions_for_good() {
        let server = TestServer::with_admin().await;
        let state = &server.state;
        server.add_user("user-2", "alice", "alice@exemple.com", None).await;
        let session = AuthService::open_session(state, "user-2", "alice", &ClientInfo::default()).await.unwrap();

        for is_active in [false, true] {
            let changes = UserChanges { display_name: Some("Alice"), email: "alice@exemple.com", role: "user", is_active };
            UserAdminService::update(state, "user-2", changes).await.unwrap();
        }

        assert!(AuthService::renew_session(state, &session.refresh_token, &ClientInfo::default()).await.is_err());
        server.cleanup().await;
    }
}
