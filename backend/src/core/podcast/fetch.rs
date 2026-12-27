//! Téléchargement des flux : poli (validateurs HTTP), borné en taille et en temps.

use reqwest::header::{ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED};
use reqwest::StatusCode;

use crate::utils::http::public_client::{client, public_get};
use crate::utils::http::remote_body::{BodyError, read_limited};
use crate::utils::string::encoding;

/// Au-delà, ce n'est plus un flux : des archives de plusieurs milliers d'épisodes font ~20 Mo.
const MAX_BYTES: usize = 40 * 1024 * 1024;

pub struct Fetched {
    pub body: String,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

pub enum Outcome {
    /// Flux inchangé depuis la dernière visite.
    NotModified,
    Fresh(Fetched),
}

pub async fn fetch(url: &str, etag: Option<&str>, last_modified: Option<&str>) -> Result<Outcome, String> {
    let mut req = public_get(client(), url)?;
    if let Some(e) = etag {
        req = req.header(IF_NONE_MATCH, e);
    }
    if let Some(l) = last_modified {
        req = req.header(IF_MODIFIED_SINCE, l);
    }
    let resp = req.send().await.map_err(|e| format!("flux injoignable : {e}"))?;
    if resp.status() == StatusCode::NOT_MODIFIED {
        return Ok(Outcome::NotModified);
    }
    if !resp.status().is_success() {
        return Err(format!("flux refusé : HTTP {}", resp.status().as_u16()));
    }
    let header = |name: reqwest::header::HeaderName| resp.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_string);
    let (etag, last_modified) = (header(ETAG), header(LAST_MODIFIED));

    let bytes = read_limited(resp, MAX_BYTES).await.map_err(|e| match e {
        BodyError::TooLarge => "flux trop volumineux".to_string(),
        BodyError::Interrupted(e) => format!("flux interrompu : {e}"),
    })?;
    Ok(Outcome::Fresh(Fetched { body: encoding::decode(&bytes), etag, last_modified }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vrais flux et vrai annuaire : `cargo test --lib real_feeds -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore = "réseau"]
    async fn real_feeds() {
        let top = super::super::directory::top("fr", None).await.unwrap();
        let history = super::super::directory::top("fr", Some(1487)).await.unwrap();
        println!("Top FR : {} ({:?}…), Histoire : {} ({:?}…)", top.len(), top.iter().take(3).map(|r| &r.title).collect::<Vec<_>>(), history.len(), history.first().map(|r| &r.title));
        let found = super::super::directory::search("binge audio", "FR").await.unwrap();
        println!("Apple : {} résultats, 1er : {:?}", found.len(), found.first().map(|r| (&r.title, &r.feed_url)));
        let mut urls: Vec<String> = found.iter().take(3).map(|r| r.feed_url.clone()).collect();
        urls.extend(super::super::directory::search("the daily", "US").await.unwrap().into_iter().take(1).map(|r| r.feed_url));
        urls.extend(super::super::directory::search("podcast science", "FR").await.unwrap().into_iter().take(2).map(|r| r.feed_url));
        for url in urls {
            match fetch(&url, None, None).await {
                Ok(Outcome::Fresh(f)) => match super::super::feed::parse(&f.body) {
                    Ok(feed) => {
                        let e = feed.episodes.first();
                        println!(
                            "OK {url}\n   « {} » — {} épisodes, image {}, etag {}, 1er : {:?} / {:?} / {:?} s",
                            feed.title, feed.episodes.len(), feed.image_url.is_some(), f.etag.is_some(),
                            e.map(|e| &e.title), e.and_then(|e| e.published_at), e.and_then(|e| e.duration)
                        );
                        if let Some(et) = f.etag.as_deref() {
                            let again = fetch(&url, Some(et), f.last_modified.as_deref()).await;
                            println!("   revisite : {}", if matches!(again, Ok(Outcome::NotModified)) { "304 inchangé" } else { "retéléchargé" });
                        }
                    }
                    Err(e) => println!("ILLISIBLE {url} : {e}"),
                },
                Ok(Outcome::NotModified) => println!("304 ? {url}"),
                Err(e) => println!("ÉCHEC {url} : {e}"),
            }
        }
    }
}
