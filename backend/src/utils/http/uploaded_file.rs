use axum::body::Bytes;
use axum::extract::Multipart;
use axum::http::StatusCode;
use karbon::error::{AppError, AppResult};

/// Corps le plus lourd accepté sur les routes d'envoi ; chacune a ensuite sa limite,
/// 20 Mo pour une image au plus.
pub const UPLOAD_MAX_BYTES: usize = 32 * 1024 * 1024;

/// Le fichier d'un envoi `multipart/form-data`.
pub enum Upload {
    /// Aucun fichier dans l'envoi.
    Missing,
    /// Plus lourd que la limite de la route.
    TooLarge,
    File(Bytes),
}

/// Lit le premier fichier de l'envoi, refusé au-delà de `max_bytes`.
pub async fn uploaded_file(multipart: Multipart, max_bytes: usize) -> AppResult<Upload> {
    Ok(named_file(multipart, max_bytes).await?.1)
}

/// Comme [`uploaded_file`], avec le nom donné par le navigateur (sans dossier, vide s'il n'y a rien).
pub async fn named_file(mut multipart: Multipart, max_bytes: usize) -> AppResult<(String, Upload)> {
    while let Some(field) = multipart.next_field().await.map_err(|e| AppError::BadRequest(e.to_string()))? {
        if let Some(name) = field.file_name() {
            let name = name.rsplit(['/', '\\']).next().unwrap_or_default().to_string();
            let upload = match field.bytes().await {
                Ok(bytes) if bytes.len() <= max_bytes => Upload::File(bytes),
                Ok(_) => Upload::TooLarge,
                Err(e) if e.status() == StatusCode::PAYLOAD_TOO_LARGE => Upload::TooLarge,
                Err(e) => return Err(AppError::BadRequest(e.to_string())),
            };
            return Ok((name, upload));
        }
    }
    Ok((String::new(), Upload::Missing))
}
