use sqlx::SqlitePool;

use crate::service::export::{export_service, import_service};
use crate::service::podcast::podcast_service;
use crate::service::radio::radio_service;

/// Réglages, profils, playlists et titres aimés, en JSON.
pub async fn export_settings_and_playlists(pool: &SqlitePool) -> Result<String, String> {
    let now = chrono::Utc::now().to_rfc3339();

    let bundle = export_service::collect(pool, env!("CARGO_PKG_VERSION"), &now)
        .await
        .map_err(|e| format!("Lecture des données : {e}"))?;

    // Indenté : un export sert aussi à être relu, comparé, corrigé à la main.
    // Le surcoût en octets est sans commune mesure avec ce que ça fait gagner
    // le jour où l'on cherche pourquoi une playlist manque.
    let json = serde_json::to_string_pretty(&bundle)
        .map_err(|e| format!("Sérialisation : {e}"))?;

    let playlists: usize = bundle.profiles.iter().map(|p| p.playlists.len()).sum();
    let tracks: usize = bundle
        .profiles
        .iter()
        .flat_map(|p| p.playlists.iter())
        .map(|l| l.tracks.len())
        .sum();
    let liked: usize = bundle.profiles.iter().map(|p| p.liked.len()).sum();

    tracing::info!(
        "💾 Export : {} réglages, {} playlists, {} pistes, {} titres aimés, {} octets",
        bundle.settings.len(),
        playlists,
        tracks,
        liked,
        json.len()
    );

    Ok(json)
}

/// Lit un fichier d'export et annonce ce qu'il ferait, sans rien écrire.
///
/// L'aperçu n'est pas un ornement : un import touche les réglages et les
/// playlists, et l'utilisateur doit pouvoir voir combien de morceaux seront
/// retrouvés — et lesquels manqueront — avant de s'engager.
pub async fn preview_import(
    pool: &SqlitePool,
    user_id: &str,
    content: &str,
    options: import_service::ImportOptions,
) -> Result<import_service::ImportReport, String> {
    let bundle = import_service::read_bundle(content)?;
    import_service::apply(pool, user_id, &bundle, options, true).await.map_err(|e| format!("Analyse : {e}"))
}

/// Rejoue un fichier d'export dans la base.
pub async fn import_settings_and_playlists(
    pool: &SqlitePool,
    user_id: &str,
    content: &str,
    options: import_service::ImportOptions,
) -> Result<import_service::ImportReport, String> {
    let bundle = import_service::read_bundle(content)?;
    let report = import_service::apply(pool, user_id, &bundle, options, false).await.map_err(|e| format!("Import : {e}"))?;

    // Ces deux interrupteurs vivent en mémoire : sans relecture, l'import ne se verrait
    // qu'au redémarrage.
    podcast_service::reload_enabled(pool).await;
    radio_service::reload_enabled(pool).await;

    tracing::info!(
        "📥 Import : {} réglages, {} playlists créées, {} remplacées, {} ignorées, \
         {} pistes par chemin, {} par tags, {} introuvables",
        report.settings,
        report.playlists_created,
        report.playlists_replaced,
        report.playlists_skipped,
        report.tracks_matched_by_path,
        report.tracks_matched_by_tags,
        report.tracks_missing
    );

    Ok(report)
}
