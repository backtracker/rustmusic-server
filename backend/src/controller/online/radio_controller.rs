//! Radios du profil actif : annuaire, favorites, historique, et le relais du
//! flux vers le navigateur.
//!
//! Le relais (GET /api/radios/stream?url=…) sert deux choses : un flux en
//! `http://` reste lisible sur une interface en HTTPS, et les titres annoncés
//! par la station (métadonnées ICY) rejoignent l'historique. Il ne relaie que
//! les stations du profil (favorites ou écoutées), et jamais une adresse du
//! réseau local.

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::Response;
use karbon::error::{AppError, AppResult};
use karbon::http::AppState;
use karbon::security::AuthGuard;

use crate::service::radio::{radio_relay, radio_service};
use crate::core::radio::directory::RadioResult;
use crate::request::online::online::{
    RadioOrderRequest, RadioPlayRequest, RadioRenameRequest, RadioSearchQuery, RadioStationRequest, RadioStreamRequest,
    RadioUrlQuery, RadioVariantsQuery, UrlRequest,
};
use crate::security::guard::{ActiveProfil, ensure_radio};
use crate::utils::http::public_url::{is_public_url, typed_public_url};
use crate::utils::http::command_reply::{Reply, json, invalid, ok};

/// Une station envoyée par l'interface : flux public exigé, logo ignoré s'il ne l'est pas.
async fn checked(mut station: RadioResult) -> Option<RadioResult> {
    if !is_public_url(&station.stream_url).await {
        return None;
    }
    if let Some(logo) = station.favicon.as_deref()
        && !is_public_url(logo).await
    {
        station.favicon = None;
    }
    Some(station)
}

pub struct RadioController;

#[karbon::controller(prefix = "/radios")]
impl RadioController {

    #[karbon::get("/search")]
    async fn search(_profil: ActiveProfil, Query(q): Query<RadioSearchQuery>) -> Reply {
        json(radio_service::radio_search(q.term, q.country, q.tag).await)
    }

    #[karbon::get("/top")]
    async fn top(_profil: ActiveProfil, Query(q): Query<RadioSearchQuery>) -> Reply {
        json(radio_service::radio_top(q.country.unwrap_or_else(|| "FR".into()), q.tag).await)
    }

    /// Décrit une adresse collée (flux direct, .m3u, .pls).
    #[karbon::post("/resolve")]
    async fn resolve(_profil: ActiveProfil, Json(payload): Json<UrlRequest>) -> Reply {
        let Some(url) = typed_public_url(&payload.url).await else {
            return invalid("url", "feed_url_invalid", "Adresse de flux invalide ou injoignable.");
        };
        json(radio_service::radio_resolve(url).await)
    }

    #[karbon::get("/variants")]
    async fn variants(_profil: ActiveProfil, Query(q): Query<RadioVariantsQuery>) -> Reply {
        json(radio_service::radio_variants(q.name, q.country).await)
    }

    #[karbon::get("/")]
    async fn list(State(state): State<AppState>, profil: ActiveProfil) -> Reply {
        json(radio_service::get_radios(state.db.pool(), profil.id).await)
    }

    #[karbon::post("/")]
    async fn add(State(state): State<AppState>, profil: ActiveProfil, Json(payload): Json<RadioStationRequest>) -> Reply {
        let Some(station) = checked(payload.station).await else {
            return invalid("stream_url", "station_unreachable", "Flux de la station injoignable.");
        };
        json(radio_service::radio_add(state.db.pool(), profil.id, station).await)
    }

    #[karbon::put("/order")]
    async fn order(State(state): State<AppState>, profil: ActiveProfil, Json(payload): Json<RadioOrderRequest>) -> Reply {
        json(radio_service::reorder_radios(state.db.pool(), profil.id, payload.ids).await)
    }

    #[karbon::put("/{id}")]
    async fn rename(State(state): State<AppState>, profil: ActiveProfil, Path(id): Path<i64>, Json(payload): Json<RadioRenameRequest>) -> Reply {
        ensure_radio(&state, &profil, id).await?;
        json(radio_service::radio_rename(state.db.pool(), id, payload.name).await)
    }

    #[karbon::delete("/{id}")]
    async fn remove(State(state): State<AppState>, profil: ActiveProfil, Path(id): Path<i64>) -> Reply {
        ensure_radio(&state, &profil, id).await?;
        json(radio_service::radio_remove(state.db.pool(), id).await)
    }

    #[karbon::put("/{id}/stream")]
    async fn set_stream(State(state): State<AppState>, profil: ActiveProfil, Path(id): Path<i64>, Json(payload): Json<RadioStreamRequest>) -> Reply {
        ensure_radio(&state, &profil, id).await?;
        if !is_public_url(&payload.variant.stream_url).await {
            return invalid("stream_url", "station_unreachable", "Flux de la station injoignable.");
        }
        json(radio_service::radio_set_stream(state.db.pool(), id, payload.variant).await)
    }

    /// Une station commence dans le navigateur : notée dans l'historique.
    #[karbon::post("/play")]
    async fn play(State(state): State<AppState>, profil: ActiveProfil, Json(payload): Json<RadioPlayRequest>) -> Reply {
        if let Some(id) = payload.radio_id {
            ensure_radio(&state, &profil, id).await?;
        }
        let Some(station) = checked(payload.station).await else {
            return invalid("stream_url", "station_unreachable", "Flux de la station injoignable.");
        };
        json(radio_service::radio_play(state.db.pool(), profil.id, station, payload.radio_id).await)
    }

    /// La station écoutée et son dernier titre.
    #[karbon::get("/status")]
    async fn status(profil: ActiveProfil) -> Reply {
        ok(radio_service::radio_status(profil.id))
    }

    #[karbon::get("/recent")]
    async fn recent(State(state): State<AppState>, profil: ActiveProfil) -> Reply {
        json(radio_service::get_radio_recent(state.db.pool(), profil.id).await)
    }

    #[karbon::get("/titles")]
    async fn titles(State(state): State<AppState>, profil: ActiveProfil) -> Reply {
        json(radio_service::get_radio_titles(state.db.pool(), profil.id).await)
    }

    #[karbon::delete("/titles")]
    async fn clear_titles(State(state): State<AppState>, profil: ActiveProfil) -> Reply {
        json(radio_service::clear_radio_titles(state.db.pool(), profil.id).await)
    }

    #[karbon::delete("/history")]
    async fn clear_history(State(state): State<AppState>, profil: ActiveProfil) -> Reply {
        json(radio_service::clear_radio_history(state.db.pool(), profil.id).await)
    }

    /// Logo d'une station de l'annuaire, téléchargé, réduit et gardé par le serveur : le
    /// navigateur ne le demande jamais à l'hébergeur de la station (adresse de
    /// l'auditeur gardée, logo `http://` lisible depuis un serveur en HTTPS).
    #[karbon::get("/logo")]
    async fn logo(_auth: AuthGuard, Query(q): Query<RadioUrlQuery>) -> AppResult<Response> {
        let path = radio_service::radio_logo(q.url)
            .await
            .map_err(|_| AppError::NotFound("Logo introuvable.".into()))?
            .ok_or_else(|| AppError::NotFound("Logo introuvable.".into()))?;
        let bytes = tokio::fs::read(&path).await.map_err(|_| AppError::NotFound("Logo introuvable.".into()))?;
        Response::builder()
            .header(CONTENT_TYPE, "image/png")
            .header(CACHE_CONTROL, "private, max-age=604800")
            .body(Body::from(bytes))
            .map_err(|e| AppError::internal(e, "Réponse impossible"))
    }

    /// Relaie le flux d'une station du profil, métadonnées ICY retirées.
    #[karbon::get("/stream")]
    async fn stream(State(state): State<AppState>, profil: ActiveProfil, Query(q): Query<RadioUrlQuery>) -> AppResult<Response> {
        radio_relay::relay(state.db.pool(), profil.id, &q.url).await
    }
}
