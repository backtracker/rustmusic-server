//! Lecture d'une réponse distante sans dépasser une taille : un serveur inconnu peut
//! envoyer un corps sans fin, que `bytes()` ou `text()` garderaient tout entier en mémoire.

/// Pourquoi un corps n'a pas été lu.
#[derive(Debug)]
pub enum BodyError {
    TooLarge,
    Interrupted(reqwest::Error),
}

impl std::fmt::Display for BodyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BodyError::TooLarge => write!(f, "réponse trop volumineuse"),
            BodyError::Interrupted(e) => write!(f, "{e}"),
        }
    }
}

/// Le corps entier, s'il tient en `max` octets.
pub async fn read_limited(mut response: reqwest::Response, max: usize) -> Result<Vec<u8>, BodyError> {
    if response.content_length().is_some_and(|len| len > max as u64) {
        return Err(BodyError::TooLarge);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(BodyError::Interrupted)? {
        if body.len() + chunk.len() > max {
            return Err(BodyError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn an_endless_body_is_dropped_at_the_limit() {
        let response = |body: Vec<reqwest::Result<Vec<u8>>>| {
            let stream = tokio_stream::iter(body);
            reqwest::Response::from(axum::http::Response::new(reqwest::Body::wrap_stream(stream)))
        };
        assert_eq!(read_limited(response(vec![Ok(vec![1; 3]), Ok(vec![2; 2])]), 5).await.unwrap().len(), 5);
        let endless = (0..1000).map(|_| Ok(vec![0; 100])).collect();
        assert!(matches!(read_limited(response(endless), 500).await, Err(BodyError::TooLarge)));
    }
}
