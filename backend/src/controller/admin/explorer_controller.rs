//! Parcourir les dossiers du serveur (choix des dossiers d'une bibliothèque),
//! réservé aux administrateurs. Même service que l'assistant d'installation.
//!
//!   GET /api/admin/browse?path=…   → racines (sans chemin) ou sous-dossiers

use std::path::Path;

use axum::Json;
use axum::extract::Query;
use karbon::error::{AppError, AppResult};
use karbon::security::AuthGuard;

use crate::request::install::browse::BrowseQuery;
use crate::service::explorer::{BrowseData, ExplorerService};
use crate::utils::http::http_response::{FieldErrors, HttpResponse};

pub struct ExplorerController;

#[karbon::controller(prefix = "/admin/browse", role = "ROLE_ADMIN")]
impl ExplorerController {

    #[karbon::get("/")]
    async fn browse(
        _auth: AuthGuard,
        Query(query): Query<BrowseQuery>,
    ) -> AppResult<Json<HttpResponse<BrowseData>>> {

        browse_folder(query.path).await
    }
}

/// Sous-dossiers de `path`, ou racines du serveur si `path` est absent ou vide. Lus hors du
/// runtime async : un disque réseau peut mettre plusieurs secondes à répondre.
pub async fn browse_folder(path: Option<String>) -> AppResult<Json<HttpResponse<BrowseData>>> {
    let found = tokio::task::spawn_blocking(move || match path.filter(|p| !p.trim().is_empty()) {
        None => Some(ExplorerService::list_roots()),
        Some(p) => Path::new(&p).is_dir().then(|| ExplorerService::list_dir(Path::new(&p))),
    })
    .await
    .map_err(|e| AppError::internal(e, "Dossier illisible"))?;

    Ok(Json(match found {
        Some(data) => HttpResponse::ok(data),
        None => {
            let mut errors = FieldErrors::new();
            errors.add("path", "folder_missing", "Ce dossier n'existe pas.");
            HttpResponse::invalid(errors)
        }
    }))
}
