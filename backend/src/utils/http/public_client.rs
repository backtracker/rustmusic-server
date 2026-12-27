//! Clients HTTP des services en ligne : aucune requête vers le réseau local du serveur, ni
//! par un nom ni par une redirection. Une IP écrite dans l'adresse échappe au résolveur DNS :
//! une adresse venue d'un flux ou d'une liste passe par [`public_get`].

use std::sync::OnceLock;
use std::time::Duration;

use super::public_url::{PublicResolver, is_public_literal, public_redirects};

/// Client partagé : un seul pool de connexions pour les flux, les annuaires et les images.
pub fn client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent(concat!("RustMusic/", env!("CARGO_PKG_VERSION"), " (+https://rustmusic.dev)"))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(45))
            .dns_resolver(PublicResolver)
            .redirect(public_redirects())
            .build()
            .unwrap_or_default()
    })
}

/// Client des relais (radios, épisodes) : adresses publiques seulement, et pas de durée
/// totale (un flux dure) ; seule l'attente entre deux morceaux de données est bornée.
pub fn relay_client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent(concat!("RustMusic/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(30))
            .dns_resolver(PublicResolver)
            .redirect(public_redirects())
            .build()
            .unwrap_or_default()
    })
}

/// Prépare la lecture d'une adresse venue de l'extérieur ; refusée si elle désigne le réseau local.
pub fn public_get(client: &reqwest::Client, url: &str) -> Result<reqwest::RequestBuilder, String> {
    if is_public_literal(url) { Ok(client.get(url)) } else { Err("adresse non publique refusée".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_address_written_as_an_ip_is_refused() {
        for url in ["http://127.0.0.1:3000/api", "http://192.168.1.1/", "http://[::1]/", "file:///etc/passwd"] {
            assert!(public_get(client(), url).is_err(), "{url}");
        }
        assert!(public_get(client(), "https://exemple.com/flux").is_ok());
    }
}
