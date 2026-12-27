use serde::Deserialize;

const LRCLIB_GET_URL: &str = "https://lrclib.net/api/get";
const LRCLIB_SEARCH_URL: &str = "https://lrclib.net/api/search";
const USER_AGENT: &str = concat!("RustMusic/", env!("CARGO_PKG_VERSION"), " (https://rustmusic.dev)");

/// Écart de durée, en secondes, au-delà duquel c'est une autre version du morceau : ses
/// horodatages ne tomberaient pas sur la nôtre.
const DURATION_TOLERANCE: f64 = 5.0;

/// Réponse brute renvoyée par LRCLIB.
#[derive(Debug, Deserialize, Clone)]
pub struct LrclibResponse {
    pub id: Option<i64>,
    #[serde(rename = "plainLyrics")]
    pub plain_lyrics: Option<String>,
    #[serde(rename = "syncedLyrics")]
    pub synced_lyrics: Option<String>,
    pub duration: Option<f64>,
    /// Lyricsfile (YAML) : toujours présent, découpé en mots si `hasWordSync`.
    pub lyricsfile: Option<String>,
    #[serde(rename = "hasWordSync", default)]
    pub has_word_sync: bool,
}

impl LrclibResponse {
    fn is_synced(&self) -> bool {
        self.synced_lyrics.as_ref().is_some_and(|s| !s.is_empty())
    }

    fn is_plain(&self) -> bool {
        self.plain_lyrics.as_ref().is_some_and(|s| !s.trim().is_empty())
    }
}

/// Récupère les paroles d'un morceau sur LRCLIB avec stratégie en cascade :
/// 1. /api/get strict (artist + title + album + duration) — match exact rapide
/// 2. Si /get a renvoyé un record SANS synced, /api/search pour trouver une
///    version synchronisée parmi les multiples records
/// 3. /api/search direct si /get a renvoyé 404
///
/// Retourne le meilleur match disponible (synced > plain), ou None si rien.
pub async fn fetch_lyrics(
    artist: &str,
    title: &str,
    album: Option<&str>,
    duration: u32,
) -> Result<Option<LrclibResponse>, String> {

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    // ─── 1. Tentative /api/get strict ───
    let get_result = try_get(&client, artist, title, album, duration).await?;

    // Si on a déjà du synced, on ne va pas plus loin
    if get_result.as_ref().is_some_and(LrclibResponse::is_synced) {
        return Ok(get_result);
    }

    // ─── 2. Fallback /api/search pour trouver une version avec synced ───
    let search_results = match (try_search(&client, artist, title).await, &get_result) {
        (Ok(results), _) => results,
        // Une recherche en panne ne fait pas perdre le texte déjà trouvé.
        (Err(e), Some(_)) => {
            tracing::warn!("LRCLIB : version synchronisée non cherchée pour {title} : {e}");
            return Ok(get_result);
        }
        (Err(e), None) => return Err(e),
    };

    Ok(choose(get_result, &search_results, duration))
}

/// Une version synchronisée de la recherche passe devant le texte simple du `/get`, qui
/// passe devant le texte simple de la recherche.
fn choose(get_result: Option<LrclibResponse>, search: &[LrclibResponse], duration: u32) -> Option<LrclibResponse> {
    pick_synced(search, duration).or(get_result).or_else(|| {
        // Le texte vaut pour toutes les versions du morceau, pas ses horodatages.
        let plain = search.iter().find(|r| r.is_plain())?;
        Some(LrclibResponse { synced_lyrics: None, lyricsfile: None, has_word_sync: false, ..plain.clone() })
    })
}

async fn try_get(
    client: &reqwest::Client,
    artist: &str,
    title: &str,
    album: Option<&str>,
    duration: u32,
) -> Result<Option<LrclibResponse>, String> {

    let mut url = format!(
        "{}?artist_name={}&track_name={}",
        LRCLIB_GET_URL,
        urlencoding::encode(artist),
        urlencoding::encode(title),
    );

    if let Some(a) = album {
        if !a.is_empty() {
            url.push_str(&format!("&album_name={}", urlencoding::encode(a)));
        }
    }

    if duration > 0 {
        url.push_str(&format!("&duration={}", duration));
    }

    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("LRCLIB /get failed: {}", e))?;

    let status = response.status();

    if status == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !status.is_success() {
        return Err(format!("LRCLIB /get returned {}", status));
    }

    let body: LrclibResponse = response
        .json()
        .await
        .map_err(|e| format!("LRCLIB /get JSON parse error: {}", e))?;

    if body.plain_lyrics.is_none() && body.synced_lyrics.is_none() {
        return Ok(None);
    }

    Ok(Some(body))
}

async fn try_search(
    client: &reqwest::Client,
    artist: &str,
    title: &str,
) -> Result<Vec<LrclibResponse>, String> {

    let url = format!(
        "{}?artist_name={}&track_name={}",
        LRCLIB_SEARCH_URL,
        urlencoding::encode(artist),
        urlencoding::encode(title),
    );

    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("LRCLIB /search failed: {}", e))?;

    // Une panne n'est pas « aucun résultat » : l'absence serait notée pour de bon.
    if !response.status().is_success() {
        return Err(format!("LRCLIB /search returned {}", response.status()));
    }

    let results: Vec<LrclibResponse> = response
        .json()
        .await
        .map_err(|e| format!("LRCLIB /search JSON parse error: {}", e))?;

    Ok(results)
}

/// Choisit la meilleure version synchronisée parmi les résultats de search : durée la
/// plus proche de la nôtre, dans la tolérance ; à 2 s près, une version synchronisée mot
/// à mot passe devant. Sans durée connue, la première.
fn pick_synced(results: &[LrclibResponse], target_duration: u32) -> Option<LrclibResponse> {
    let mut synced = results.iter().filter(|r| r.is_synced());
    if target_duration == 0 {
        return synced.next().cloned();
    }

    let gap = |r: &LrclibResponse| (r.duration.unwrap_or(0.0) - f64::from(target_duration)).abs();
    synced
        .filter(|r| gap(r) <= DURATION_TOLERANCE)
        .min_by(|a, b| {
            let (da, db) = (gap(a), gap(b));
            (da > 2.0, !a.has_word_sync).cmp(&(db > 2.0, !b.has_word_sync)).then(da.total_cmp(&db))
        })
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(id: i64, duration: f64, synced: bool, words: bool) -> LrclibResponse {
        LrclibResponse {
            id: Some(id),
            plain_lyrics: Some("Texte".into()),
            synced_lyrics: synced.then(|| "[00:01.00]Texte".into()),
            duration: Some(duration),
            lyricsfile: None,
            has_word_sync: words,
        }
    }

    #[test]
    fn a_version_of_another_length_only_gives_its_text() {
        let live = found(1, 420.0, true, true);
        let chosen = choose(None, &[live.clone()], 200).expect("texte simple");
        assert!(chosen.is_plain() && !chosen.is_synced() && !chosen.has_word_sync);
        // Le texte du /get, lui, est celui de la bonne version.
        assert_eq!(choose(Some(found(2, 200.0, false, false)), &[live], 200).and_then(|r| r.id), Some(2));
    }

    #[test]
    fn the_closest_synced_version_wins_words_first() {
        let results = [found(1, 204.0, true, false), found(2, 201.0, true, false), found(3, 201.5, true, true)];
        assert_eq!(choose(Some(found(9, 200.0, false, false)), &results, 200).and_then(|r| r.id), Some(3));
        assert_eq!(choose(None, &results[..2], 200).and_then(|r| r.id), Some(2));
    }
}
