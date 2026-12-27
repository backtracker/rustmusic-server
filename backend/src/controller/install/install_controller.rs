use axum::{Extension, Json, extract::{Query, State}, http::HeaderMap};
use axum::response::{IntoResponse, Response};
use karbon::error::{AppError, AppResult};
use karbon::http::AppState;
use karbon::security::Password;

use crate::controller::admin::browse_folder;
use crate::controller::auth::signed_in;

use crate::utils::http::http_response::{FieldErrors, HttpResponse};
use crate::request::install::admin::ValidateAdminRequest;
use crate::request::install::browse::BrowseQuery;
use crate::request::install::library::ValidateLibraryRequest;
use crate::request::client::ClientInfo;
use crate::request::install::run::InstallRequest;
use crate::security::guard::{InstallToken, check_installed, ensure_install_access, ensure_not_installed, ensure_valid_token};
use crate::service::auth::AuthService;
use crate::service::explorer::BrowseData;
use crate::service::install::{InstallService, NewInstall, NewLibrary};
use crate::validator::{path, string, user};

pub struct InstallController;

#[karbon::controller(prefix = "/install")]
impl InstallController {

    #[karbon::get("/check")]
    async fn is_installed(
        State(state): State<AppState>,
    ) -> AppResult<Json<bool>> {

        let installed = check_installed(&state).await?;

        Ok(Json(installed))
    }

    #[karbon::get("/token/verify")]
    async fn verify_install_token(
        State(state): State<AppState>,
        Extension(install_token): Extension<InstallToken>,
        headers: HeaderMap,
    ) -> AppResult<Json<bool>> {

        ensure_not_installed(&state).await?;

        Ok(Json(ensure_valid_token(&install_token, &headers).is_ok()))
    }

    #[karbon::post("/validate/admin")]
    async fn validate_admin(
        State(state): State<AppState>,
        Extension(install_token): Extension<InstallToken>,
        headers: HeaderMap,
        Json(payload): Json<ValidateAdminRequest>
    ) -> AppResult<Json<HttpResponse<ValidateAdminRequest>>> {

        ensure_install_access(&state, &install_token, &headers).await?;

        //Les valeurs du formulaire, normalisées
        let server_name = payload.server_name.trim();
        let username = payload.username.trim();
        let email = payload.email.trim();

        let mut errors = FieldErrors::new();

        check_admin(&mut errors, server_name, username, email, &payload.password);

        if !errors.is_empty() {
            return Ok(Json(HttpResponse::invalid(errors)));
        }

        // On renvoie les valeurs normalisées (trim) — jamais le mot de passe.
        Ok(Json(HttpResponse::ok(ValidateAdminRequest {
            server_name: server_name.to_owned(),
            username: username.to_owned(),
            email: email.to_owned(),
            password: String::new(),
        })))
    }


    #[karbon::post("/validate/library")]
    async fn validate_library(
        State(state): State<AppState>,
        Extension(install_token): Extension<InstallToken>,
        headers: HeaderMap,
        Json(payload): Json<ValidateLibraryRequest>
    ) -> AppResult<Json<HttpResponse<ValidateLibraryRequest>>> {

        ensure_install_access(&state, &install_token, &headers).await?;

        //Les valeurs du formulaire, normalisées
        let profil_name = payload.profil_name.trim();
        let library_name = payload.library_name.trim();

        let paths = clean_paths(&payload.paths);

        let mut errors = FieldErrors::new();

        // Nom du profil
        if !string::validate_label(profil_name, 2, 64) {
            errors.add("profil_name", "profile_name_length", "Le nom du profil doit faire entre 2 et 64 caractères.");
        }

        check_library(&mut errors, library_name, &paths);

        if !errors.is_empty() {
            return Ok(Json(HttpResponse::invalid(errors)));
        }

        //On renvoie les valeurs normalisées (trim, chemins nettoyés)
        Ok(Json(HttpResponse::ok(ValidateLibraryRequest {
            profil_name: profil_name.to_owned(),
            library_name: library_name.to_owned(),
            paths,
        })))
    }

    #[karbon::get("/browse")]
    async fn browse(
        State(state): State<AppState>,
        Extension(install_token): Extension<InstallToken>,
        headers: HeaderMap,
        Query(query): Query<BrowseQuery>,
    ) -> AppResult<Json<HttpResponse<BrowseData>>> {

        ensure_install_access(&state, &install_token, &headers).await?;

        browse_folder(query.path).await
    }

    #[karbon::post("/run")]
    async fn install(
        State(state): State<AppState>,
        Extension(install_token): Extension<InstallToken>,
        headers: HeaderMap,
        client: ClientInfo,
        Json(payload): Json<InstallRequest>,
    ) -> AppResult<Response> {

        ensure_install_access(&state, &install_token, &headers).await?;

        //Les valeurs du formulaire, normalisées — re-validation intégrale :
        //les validations par étape sont du confort, celle-ci fait foi
        let server_name = payload.server_name.trim();
        let username = payload.username.trim();
        let email = payload.email.trim();
        let profil_name = payload.profil_name.trim();
        let library_name = payload.library_name.trim();

        let paths = clean_paths(&payload.paths);

        //Bibliothèque fournie si l'un ou l'autre est renseigné (step non passé)
        let with_library = !library_name.is_empty() || !paths.is_empty();

        let mut errors = FieldErrors::new();

        check_admin(&mut errors, server_name, username, email, &payload.password);

        // Profil facultatif (repli sur le username plus bas)
        if !profil_name.is_empty()
            && !string::validate_label(profil_name, 2, 64)
        {
            errors.add("profil_name", "profile_name_length", "Le nom du profil doit faire entre 2 et 64 caractères.");
        }

        // Bibliothèque, seulement si fournie
        if with_library {
            check_library(&mut errors, library_name, &paths);
        }

        if !errors.is_empty() {
            return Ok(Json(HttpResponse::<bool>::invalid(errors)).into_response());
        }

        //Argon2 est volontairement coûteux : hors du runtime async
        let password = payload.password.clone();

        let password_hash = tokio::task::spawn_blocking(move || Password::hash(&password))
            .await
            .map_err(|e| AppError::internal(e, "Enregistrement du mot de passe impossible"))?
            .map_err(|e| AppError::internal(e, "Enregistrement du mot de passe impossible"))?;

        let data = NewInstall {
            server_name: server_name.to_owned(),
            username: username.to_owned(),
            email: email.to_owned(),
            password_hash,
            //Step 2 passé : le profil par défaut prend le nom du compte
            profil_name: if profil_name.is_empty() {
                username.to_owned()
            } else {
                profil_name.to_owned()
            },
            library: with_library.then(|| NewLibrary {
                name: library_name.to_owned(),
                paths,
            }),
        };

        let outcome = InstallService::run(&state, data).await?;

        //Le premier scan de la bibliothèque part tout de suite : l'interface s'ouvre sur sa
        //progression, pas sur une bibliothèque vide
        if let Some(library_id) = outcome.library_id {
            let pool = state.db.pool().clone();
            tokio::spawn(async move {
                if let Err(e) = crate::service::library::library_scan::rescan_library(&pool, library_id).await {
                    tracing::warn!("Premier scan de la bibliothèque {library_id} : {e}");
                }
            });
        }

        //L'annonce mDNS prend le nom choisi dans l'assistant
        crate::core::server_discovery::rename(server_name);

        //L'auto-login : l'admin repart connecté, sur l'appareil qui a installé.
        //Les jetons partent en cookies HttpOnly, jamais dans le corps
        let session = AuthService::open_session(&state, &outcome.user_id, &outcome.username, &client).await?;

        Ok(signed_in(&headers, &session, Json(HttpResponse::ok(true))))
    }
}

/// Le serveur et son premier administrateur : contrôlés à l'étape du formulaire, puis à l'installation.
fn check_admin(errors: &mut FieldErrors, server_name: &str, username: &str, email: &str, password: &str) {
    if !string::validate_label(server_name, 2, 64) {
        errors.add("server_name", "server_name_length", "Le nom du serveur doit faire entre 2 et 64 caractères.");
    }

    if !user::validate_username(username) {
        errors.add("username", "username_format", "3 à 64 caractères : lettres, chiffres, tirets et underscores.");
    }

    if !string::validate_not_blank(email) {
        errors.add("email", "email_missing", "L'adresse email est obligatoire.");
    } else if !user::validate_email(email) {
        errors.add("email", "email_invalid", "Cette adresse email n'est pas valide.");
    }

    if !user::validate_password(password) {
        errors.add("password", "password_length", "Le mot de passe doit contenir entre 8 et 128 caractères.");
    }
}

/// La première bibliothèque : au moins un dossier, et chacun doit exister sur le serveur.
fn check_library(errors: &mut FieldErrors, name: &str, paths: &[String]) {
    if !string::validate_label(name, 2, 64) {
        errors.add("library_name", "library_name_length", "Le nom de la bibliothèque doit faire entre 2 et 64 caractères.");
    }

    if paths.is_empty() {
        errors.add("paths", "music_folder_required", "Ajoutez au moins un dossier musical.");
    } else if let Some(invalid) = paths.iter().find(|p| !path::validate_is_dir(p)) {
        errors.add("paths", "folder_missing_on_server", format!("Ce dossier n'existe pas sur le serveur : {invalid}"));
    }
}

/// Les dossiers saisis, sans blancs autour ni lignes vides.
fn clean_paths(paths: &[String]) -> Vec<String> {
    paths.iter().map(|p| p.trim().to_owned()).filter(|p| !p.is_empty()).collect()
}
