//! Relais d'un fichier audio distant (épisode de podcast non téléchargé) : le serveur le
//! récupère et le renvoie au client, au lieu de le rediriger vers l'éditeur.
//!
//! - un épisode publié en `http://` reste lisible depuis un serveur servi en HTTPS (le
//!   navigateur bloquerait le contenu mixte) ;
//! - l'adresse de l'auditeur ne part pas chez l'éditeur ;
//! - la reprise (`Range`) est transmise : le lecteur se place où il veut dans l'épisode.
//!
//! Les adresses du réseau local sont refusées (résolution et redirections, cf. `public_url`).

use axum::body::Body;
use axum::http::header::{ACCEPT_RANGES, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use karbon::error::{AppError, AppResult};

use super::public_client::relay_client;
use super::public_url::is_public_url;

/// Récupère `url` et la renvoie telle quelle, partie demandée comprise.
pub async fn relay_audio(url: &str, headers: &HeaderMap) -> AppResult<Response> {
    if !is_public_url(url).await {
        return Err(AppError::NotFound("Fichier audio introuvable.".into()));
    }

    let mut request = relay_client().get(url);
    if let Some(range) = headers.get(RANGE) {
        request = request.header(RANGE, range.clone());
    }
    let upstream = request.send().await.map_err(|e| AppError::internal(e, "Source audio injoignable"))?;

    let status = upstream.status();
    if !(status == StatusCode::OK || status == StatusCode::PARTIAL_CONTENT) {
        return Err(AppError::NotFound("Source audio injoignable.".into()));
    }

    let mut response = Response::builder().status(status).header(CACHE_CONTROL, "private, no-transform");
    response = response.header(CONTENT_TYPE, relayed_type(upstream.headers()));
    for name in [CONTENT_LENGTH, CONTENT_RANGE, ACCEPT_RANGES] {
        if let Some(value) = upstream.headers().get(&name) {
            response = response.header(name, value.clone());
        }
    }

    response
        .body(Body::from_stream(upstream.bytes_stream()))
        .map_err(|e| AppError::internal(e, "Réponse impossible"))
}

/// Type annoncé au client pour un contenu distant. Seuls les types audio et vidéo passent :
/// une page ou une image SVG s'exécuterait dans le navigateur à l'adresse du serveur, avec
/// la session de l'utilisateur.
pub fn relayed_type(upstream: &HeaderMap) -> String {
    let announced = upstream.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default().trim().to_ascii_lowercase();
    let essence = announced.split(';').next().unwrap_or_default().trim();
    let playable = essence.starts_with("audio/")
        || essence.starts_with("video/")
        || matches!(essence, "application/ogg" | "application/mp4" | "application/octet-stream" | "binary/octet-stream");
    if playable { announced } else { "audio/mpeg".into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_or_a_drawing_is_never_relayed_under_its_type() {
        let relayed = |announced: &str| relayed_type(&HeaderMap::from_iter([(CONTENT_TYPE, announced.parse().unwrap())]));
        for active in ["text/html", "Text/HTML; charset=utf-8", "image/svg+xml", "application/xhtml+xml", "text/xml", ""] {
            assert_eq!(relayed(active), "audio/mpeg", "{active}");
        }
        for media in ["audio/aac", "video/mp2t", "application/ogg", "application/octet-stream"] {
            assert_eq!(relayed(media), media);
        }
        assert_eq!(relayed_type(&HeaderMap::new()), "audio/mpeg");
    }
}
