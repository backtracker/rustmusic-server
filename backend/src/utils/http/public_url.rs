//! Adresses que le serveur accepte d'aller chercher pour un utilisateur
//! (flux de podcast, radio collée, relais d'écoute).
//!
//! Sans ce garde, le serveur servirait de relais vers son propre réseau :
//! une « radio » en `http://192.168.1.1/` ou `http://127.0.0.1:3000/`
//! donnerait accès à ce que seul le serveur peut joindre.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// L'adresse est en `http(s)://` et son hôte ne mène qu'à des adresses publiques.
pub async fn is_public_url(value: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(value) else {
        return false;
    };
    if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    let (Some(host), Some(port)) = (url.host_str(), url.port_or_known_default()) else {
        return false;
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');

    let addresses: Vec<IpAddr> = match host.parse::<IpAddr>() {
        Ok(ip) => vec![ip],
        Err(_) => match tokio::net::lookup_host((host, port)).await {
            Ok(found) => found.map(|a| a.ip()).collect(),
            Err(_) => return false,
        },
    };

    !addresses.is_empty() && addresses.iter().all(is_public_ip)
}

/// L'hôte de l'adresse, s'il est écrit en IP, est public (un nom passe : c'est
/// [`PublicResolver`] qui filtre ses adresses à la connexion).
pub fn is_public_literal(value: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(value) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    match host.trim_start_matches('[').trim_end_matches(']').parse::<IpAddr>() {
        Ok(ip) => is_public_ip(&ip),
        Err(_) => matches!(url.scheme(), "http" | "https"),
    }
}

/// Adresse saisie ou collée : schémas des applis de podcasts (`feed://`, `itpc://`…) ramenés à HTTPS.
pub fn normalize_url(raw: &str) -> Result<String, String> {
    let raw = raw.trim();
    // `feed:https://…` : l'adresse réelle suit le préfixe.
    let raw = raw.strip_prefix("feed:").filter(|r| r.starts_with("http")).unwrap_or(raw);
    let lower = raw.to_ascii_lowercase();
    let url = if lower.starts_with("http://") || lower.starts_with("https://") {
        raw.to_string()
    } else if let Some(rest) = ["feed://", "itpc://", "pcast://", "podcast://"].iter().find_map(|s| {
        lower.starts_with(s).then(|| &raw[s.len()..])
    }) {
        let rest = rest.trim_start_matches("http://").trim_start_matches("https://");
        format!("https://{rest}")
    } else if !raw.contains("://") && raw.contains('.') && !raw.contains(' ') {
        format!("https://{raw}")
    } else {
        return Err("adresse de flux invalide".into());
    };
    reqwest::Url::parse(&url).map_err(|_| "adresse de flux invalide".to_string())?;
    Ok(url)
}

/// L'adresse saisie, prête à être lue ; `None` si elle est invalide, injoignable ou locale.
pub async fn typed_public_url(raw: &str) -> Option<String> {
    let url = normalize_url(raw).ok()?;
    is_public_url(&url).await.then_some(url)
}

/// Résolveur DNS du client HTTP partagé : seules les adresses publiques d'un
/// nom sont retenues. Un flux ou une image qui pointe vers le réseau local
/// (directement ou par un nom qui y mène) échoue à la connexion.
pub struct PublicResolver;

impl reqwest::dns::Resolve for PublicResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_string();
        Box::pin(async move {
            let found: Vec<std::net::SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))
                .await?
                .filter(|addr| is_public_ip(&addr.ip()))
                .collect();
            if found.is_empty() {
                return Err(format!("{host} : adresse non publique refusée").into());
            }
            Ok(Box::new(found.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

/// Redirections suivies (5 au plus) seulement vers des adresses publiques.
pub fn public_redirects() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() < 5 && is_public_literal(attempt.url().as_str()) {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

/// Ni boucle locale, ni réseau privé, ni lien local, ni adresse réservée.
pub fn is_public_ip(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => is_public_v4(&v4),
            None => is_public_v6(v6),
        },
    }
}

fn is_public_v4(ip: &Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || a == 0
        || (a == 100 && (64..128).contains(&b))   // CGNAT
        || (a == 198 && (b == 18 || b == 19))      // bancs d'essai
        || a >= 240)
}

fn is_public_v6(ip: &Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (first & 0xfe00) == 0xfc00   // adresses locales uniques
        || (first & 0xffc0) == 0xfe80)  // lien local
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_and_local_addresses_are_refused() {
        for ip in ["127.0.0.1", "10.0.0.5", "192.168.1.1", "172.16.0.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "::1", "fd00::1", "fe80::1", "::ffff:192.168.1.1"] {
            assert!(!is_public_ip(&ip.parse().unwrap()), "{ip}");
        }
        for ip in ["1.1.1.1", "93.184.216.34", "2606:4700::1111"] {
            assert!(is_public_ip(&ip.parse().unwrap()), "{ip}");
        }
    }

    #[tokio::test]
    async fn urls_are_checked_on_their_literal_address() {
        assert!(!is_public_url("http://127.0.0.1:3000/api").await);
        assert!(!is_public_url("http://[::1]/").await);
        assert!(!is_public_url("http://user:pw@1.1.1.1/").await);
        assert!(!is_public_url("file:///etc/passwd").await);
        assert!(is_public_url("https://1.1.1.1/flux").await);
    }

    #[test]
    fn literal_hosts_are_checked_names_are_left_to_the_resolver() {
        assert!(!is_public_literal("http://10.0.0.1/x.jpg"));
        assert!(!is_public_literal("http://[fe80::1]/x.jpg"));
        assert!(!is_public_literal("ftp://exemple.com/x"));
        assert!(is_public_literal("https://exemple.com/x.jpg"));
        assert!(is_public_literal("https://8.8.8.8/x.jpg"));
    }

    #[test]
    fn normalizes_podcast_app_schemes() {
        assert_eq!(normalize_url(" https://ex.com/feed ").unwrap(), "https://ex.com/feed");
        assert_eq!(normalize_url("http://ex.com/feed").unwrap(), "http://ex.com/feed");
        assert_eq!(normalize_url("feed://ex.com/rss").unwrap(), "https://ex.com/rss");
        assert_eq!(normalize_url("itpc://ex.com/rss").unwrap(), "https://ex.com/rss");
        assert_eq!(normalize_url("feed:https://ex.com/rss").unwrap(), "https://ex.com/rss");
        assert_eq!(normalize_url("ex.com/rss.xml").unwrap(), "https://ex.com/rss.xml");
        assert!(normalize_url("pas une adresse").is_err());
        assert!(normalize_url("ftp://ex.com/rss").is_err());
    }

    #[tokio::test]
    async fn a_podcast_app_address_is_accepted_once_normalized() {
        assert_eq!(typed_public_url("feed://1.1.1.1/rss").await.as_deref(), Some("https://1.1.1.1/rss"));
        assert_eq!(typed_public_url("feed://192.168.1.1/rss").await, None);
    }
}
