//! Ménage quotidien des traces de connexion : l'historique et les sessions terminées ne
//! grossissent pas sans fin, et les adresses IP ne sont pas gardées éternellement.

use std::time::Duration;

use sqlx::SqlitePool;

use crate::repository::login_history::LoginHistoryRepository;
use crate::repository::session::SessionRepository;

/// Durée de conservation des tentatives de connexion et des sessions terminées.
const KEEP_DAYS: i64 = 90;

const EVERY: Duration = Duration::from_secs(24 * 3600);

/// Au démarrage, puis chaque jour.
pub fn start(pool: SqlitePool) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(EVERY);
        loop {
            tick.tick().await;
            match purge(&pool).await {
                Ok(0) => {}
                Ok(n) => tracing::info!("🧹 {n} trace(s) de connexion de plus de {KEEP_DAYS} jours effacée(s)"),
                Err(e) => tracing::warn!("Ménage des traces de connexion : {e}"),
            }
        }
    });
}

async fn purge(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    Ok(LoginHistoryRepository::delete_older_than(pool, KEEP_DAYS).await? + SessionRepository::delete_ended_since(pool, KEEP_DAYS).await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TestServer;

    #[tokio::test]
    async fn only_old_traces_go_and_open_sessions_stay() {
        let server = TestServer::with_admin().await;
        let pool = server.state.db.pool();
        for (id, age) in [("ancienne", 91), ("récente", 89)] {
            sqlx::query("INSERT INTO user_login_history (id, user_id, created_at) VALUES (?, 'user-1', datetime('now', ?))")
                .bind(id).bind(format!("-{age} days")).execute(pool).await.unwrap();
        }
        // (identifiant, expiration, révocation), en jours par rapport à maintenant
        for (id, expires, revoked) in [("ouverte", 5, None), ("expirée-hier", -1, None), ("expirée", -91, None), ("révoquée", 5, Some(-91)), ("révoquée-hier", 5, Some(-1))] {
            sqlx::query(
                "INSERT INTO user_device_sessions (id, user_id, token_hash, created_at, expires_at, revoked_at)
                 VALUES (?, 'user-1', ?, datetime('now', '-200 days'), datetime('now', ?), datetime('now', ?))",
            )
            .bind(id).bind(id).bind(format!("{expires} days")).bind(revoked.map(|d| format!("{d} days"))).execute(pool).await.unwrap();
        }

        assert_eq!(purge(pool).await.unwrap(), 3);

        let kept: Vec<String> = sqlx::query_scalar("SELECT id FROM user_login_history UNION ALL SELECT id FROM user_device_sessions").fetch_all(pool).await.unwrap();
        assert_eq!(kept.len(), 4);
        for id in ["récente", "ouverte", "expirée-hier", "révoquée-hier"] {
            assert!(kept.iter().any(|k| k == id), "{id} aurait dû rester");
        }
        server.cleanup().await;
    }
}
