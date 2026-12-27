//! Relais d'une radio vers le navigateur : flux direct (métadonnées ICY retirées, titres
//! notés) ou listes HLS, dont chaque adresse est réécrite pour repasser par ici.
//!
//! Seules les stations du profil sont relayées, avec les hôtes que citent leurs listes HLS,
//! et jamais une adresse du réseau local.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock, PoisonError};

use axum::body::Body;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::Response;
use karbon::error::{AppError, AppResult};
use reqwest::Url;
use sqlx::SqlitePool;
use tokio_stream::wrappers::ReceiverStream;

use crate::core::radio::icy::IcyDemuxer;
use crate::repository::radio::radio_repository::RadioRepository;
use crate::service::radio::radio_service;
use crate::utils::http::audio_relay::relayed_type;
use crate::utils::http::public_client::relay_client;
use crate::utils::http::public_url::is_public_url;
use crate::utils::http::remote_body::read_limited;

/// Une liste HLS pèse quelques kilo-octets ; au-delà, ce n'en est pas une.
const MAX_PLAYLIST: usize = 1024 * 1024;

/// Relaie `url` pour le profil ; introuvable si ce n'est pas une de ses stations.
pub async fn relay(pool: &SqlitePool, profile_id: i64, url: &str) -> AppResult<Response> {
    if !is_known(pool, profile_id, url).await? || !is_public_url(url).await {
        return Err(AppError::NotFound("Station introuvable.".into()));
    }
    let upstream = relay_client()
        .get(url)
        .header("Icy-MetaData", "1")
        .send()
        .await
        .map_err(|e| AppError::internal(e, "Station injoignable"))?;
    if !upstream.status().is_success() {
        return Err(AppError::NotFound("Station injoignable.".into()));
    }
    if is_playlist(&upstream, url) { hls_response(upstream, profile_id).await } else { live_response(upstream, pool, profile_id, url) }
}

/// Une station du profil, ou une adresse du même hôte (variantes et segments HLS), ou un hôte
/// cité par une de ses listes.
async fn is_known(pool: &SqlitePool, profile_id: i64, url: &str) -> AppResult<bool> {
    let mut stations: Vec<String> = RadioRepository::find_by_profile(pool, profile_id).await?.into_iter().map(|r| r.stream_url).collect();
    stations.extend(RadioRepository::recent(pool, profile_id).await?.into_iter().map(|r| r.stream_url));
    let Some(target) = Url::parse(url).ok().map(|u| origin(&u)) else { return Ok(false) };
    let same_host = |station: &String| Url::parse(station).is_ok_and(|s| origin(&s) == target);
    Ok(stations.iter().any(same_host) || playlist_hosts().lock().unwrap_or_else(PoisonError::into_inner).contains(&(profile_id, target)))
}

/// Protocole, hôte et port d'une adresse.
fn origin(url: &Url) -> String {
    format!("{}://{}:{}", url.scheme(), url.host_str().unwrap_or_default(), url.port_or_known_default().unwrap_or_default())
}

/// Hôtes cités par les listes HLS relayées (CDN des segments), par profil.
fn playlist_hosts() -> &'static Mutex<HashSet<(i64, String)>> {
    static HOSTS: OnceLock<Mutex<HashSet<(i64, String)>>> = OnceLock::new();
    HOSTS.get_or_init(Default::default)
}

fn is_playlist(upstream: &reqwest::Response, url: &str) -> bool {
    let announced = upstream.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default().to_ascii_lowercase();
    announced.contains("mpegurl") || url.to_ascii_lowercase().split('?').next().is_some_and(|path| path.ends_with(".m3u8"))
}

/// Liste de lecture HLS : ses adresses (variantes, segments, clés) repassent par le relais.
async fn hls_response(upstream: reqwest::Response, profile_id: i64) -> AppResult<Response> {
    let base = upstream.url().clone();
    let bytes = read_limited(upstream, MAX_PLAYLIST).await.map_err(|e| AppError::internal(e.to_string(), "Station injoignable"))?;
    let (playlist, hosts) = relay_playlist(&String::from_utf8_lossy(&bytes), &base, profile_id);
    playlist_hosts().lock().unwrap_or_else(PoisonError::into_inner).extend(hosts.into_iter().map(|host| (profile_id, host)));
    Response::builder()
        .header(CONTENT_TYPE, "application/vnd.apple.mpegurl")
        .header(CACHE_CONTROL, "no-store")
        .body(Body::from(playlist))
        .map_err(|e| AppError::internal(e, "Réponse impossible"))
}

/// Une liste HLS dont chaque adresse (variante, segment, `URI="…"` des clés et
/// cartes) est réécrite vers le relais, résolue par rapport à `base` ; et les hôtes cités.
fn relay_playlist(text: &str, base: &Url, profile_id: i64) -> (String, HashSet<String>) {
    let mut hosts = HashSet::new();
    let mut relay = |uri: &str| match base.join(uri.trim()) {
        Ok(absolute) => {
            hosts.insert(origin(&absolute));
            format!("/api/radios/stream?url={}&profil={profile_id}", urlencoding::encode(absolute.as_str()))
        }
        Err(_) => uri.to_string(),
    };
    let playlist = text
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                line.to_string()
            } else if trimmed.starts_with('#') {
                // Attribut URI="…" (EXT-X-KEY, EXT-X-MAP, EXT-X-MEDIA)
                match trimmed.find("URI=\"") {
                    Some(start) => {
                        let from = start + 5;
                        match trimmed[from..].find('"') {
                            Some(len) => format!("{}{}{}", &trimmed[..from], relay(&trimmed[from..from + len]), &trimmed[from + len..]),
                            None => line.to_string(),
                        }
                    }
                    None => line.to_string(),
                }
            } else {
                relay(trimmed)
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    (playlist, hosts)
}

/// Flux direct, au fil de l'eau ; les titres annoncés rejoignent l'historique du profil.
fn live_response(mut upstream: reqwest::Response, pool: &SqlitePool, profile_id: i64, url: &str) -> AppResult<Response> {
    let content_type = relayed_type(upstream.headers());
    let mut icy = IcyDemuxer::from_headers(upstream.headers());
    let (sender, receiver) = tokio::sync::mpsc::channel::<std::io::Result<Vec<u8>>>(16);
    let (pool, url) = (pool.clone(), url.to_string());

    tokio::spawn(async move {
        loop {
            let chunk = match upstream.chunk().await {
                Ok(Some(chunk)) => chunk,
                Ok(None) => break,
                Err(error) => {
                    let _ = sender.send(Err(std::io::Error::other(error))).await;
                    break;
                }
            };
            let audio = match icy.as_mut() {
                Some(icy) => {
                    let (audio, title) = icy.feed(&chunk);
                    if let Some(title) = title {
                        radio_service::note_title(&pool, profile_id, &url, &title).await;
                    }
                    audio
                }
                None => chunk.to_vec(),
            };
            //Auditeur parti : on raccroche
            if !audio.is_empty() && sender.send(Ok(audio)).await.is_err() {
                break;
            }
        }
    });

    Response::builder()
        .header(CONTENT_TYPE, content_type)
        .header(CACHE_CONTROL, "no-store")
        .body(Body::from_stream(ReceiverStream::new(receiver)))
        .map_err(|e| AppError::internal(e, "Réponse impossible"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hls_addresses_go_back_through_the_relay() {
        let base = Url::parse("https://radio.example/live/master.m3u8").unwrap();
        let text = "#EXTM3U
#EXT-X-KEY:METHOD=AES-128,URI=\"key.bin\"
#EXTINF:6,
seg1.aac
https://cdn.example/seg2.aac";
        let (out, _) = relay_playlist(text, &base, 2);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "#EXTM3U");
        assert!(lines[1].contains("URI=\"/api/radios/stream?url=https%3A%2F%2Fradio.example%2Flive%2Fkey.bin&profil=2\""));
        assert_eq!(lines[3], "/api/radios/stream?url=https%3A%2F%2Fradio.example%2Flive%2Fseg1.aac&profil=2");
        assert_eq!(lines[4], "/api/radios/stream?url=https%3A%2F%2Fcdn.example%2Fseg2.aac&profil=2");
    }

    #[test]
    fn the_host_of_a_key_is_relayed_like_the_one_of_a_segment() {
        let base = Url::parse("https://radio.example/master.m3u8").unwrap();
        let text = "#EXT-X-KEY:METHOD=AES-128,URI=\"https://keys.example/k\"\nhttps://cdn.example/seg.aac";
        let (_, hosts) = relay_playlist(text, &base, 2);
        assert_eq!(hosts, HashSet::from(["https://keys.example:443".to_string(), "https://cdn.example:443".to_string()]));
    }
}
