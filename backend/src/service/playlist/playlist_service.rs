use sqlx::SqlitePool;
use serde::{Deserialize, Serialize};
use crate::utils::http::command_reply::CommandError;
use crate::utils::string::string::json_list;

use crate::{
    entity::playlist::{playlist::Playlist, track_liked::TrackLiked},
    query::playlist::{track_liked_row::TrackLikedRow, playlist_track_row::PlaylistTrackRow},
    repository::{
        library::{
            library_access_repository::LibraryAccessRepository,
            library_cache_repository::LibraryCacheRepository,
            library_track_repository::LibraryTrackRepository,
        },
        playlist::{
            playlist_item_repository::PlaylistItemRepository,
            playlist_repository::PlaylistRepository,
            track_liked_repository::TrackLikedRepository,
        },
    }
};

#[derive(Deserialize)]
pub struct CreatePlaylistPayload {
    #[serde(rename = "profil_id")]
    pub profile_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub color: String,
    pub icon: String,
}

#[derive(Deserialize)]
pub struct UpdatePlaylistPayload {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub color: String,
    pub icon: String,
}

/// Bilan d'un ajout groupé. Le reste des morceaux demandés y était déjà.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct BulkAdded {
    /// Morceaux réellement ajoutés.
    pub added: u64,
    /// Identifiants inconnus du profil, laissés de côté.
    pub missing: i64,
}

pub async fn add_track_liked(
    pool: &SqlitePool, 
    path: String,
    profile_id: i64,
) -> Result<TrackLiked, String> {

    let library_cache_id: Option<i64> = LibraryCacheRepository::get_library_cache_id_by_path(pool, &path)
            .await
            .map_err(|e| e.to_string())?;

    let track_liked: TrackLiked = match TrackLikedRepository::insert_track_liked(pool, &path, profile_id, library_cache_id).await {
        Ok(library) => library,
        Err(e) => return Err(format!("Enregistrement des coups de cœur impossible : {}", e))
    };

    Ok(track_liked)
}

/// Aime plusieurs morceaux d'un coup ; ceux qui le sont déjà et les inconnus n'arrêtent rien.
pub async fn add_tracks_liked(pool: &SqlitePool, track_ids: &[String], profile_id: i64) -> Result<BulkAdded, CommandError> {
    let ids = json_list(track_ids);
    let added = TrackLikedRepository::insert_all(pool, &ids, profile_id).await?;
    let missing = LibraryAccessRepository::count_tracks_not_in_profile(pool, &ids, profile_id).await?;
    Ok(BulkAdded { added, missing })
}

pub async fn get_tracks_liked(
    pool: &SqlitePool, 
    profile_id: i64,
) -> Result<Vec<TrackLikedRow>, String> {

    let tracks: Vec<TrackLikedRow> = match TrackLikedRepository::find_all_by_profile(pool, profile_id).await {
        Ok(tracks) => tracks,
        Err(e) => return Err(format!("Lecture des coups de cœur impossible : {}", e))
    };

    Ok(tracks)
}

pub async fn remove_track_liked(
    pool: &SqlitePool, 
    path: String,
    profile_id: i64,
) -> Result<(), String> {

    TrackLikedRepository::remove_track_liked(pool, &path, profile_id)
        .await
        .map(|_| ())
        .map_err(|e| format!("Retrait du coup de cœur impossible : {e}"))
}

pub async fn get_playlists(
    pool: &SqlitePool,
    profile_id: i64,
) -> Result<Vec<Playlist>, String> {

    let mut playlists: Vec<Playlist> = match PlaylistRepository::find_all_by_profile_id(pool, profile_id).await {
        Ok(playlists) => playlists,
        Err(e) => return Err(format!("Lecture des playlists impossible : {}", e))
    };

    // ─── Le compte d'une playlist intelligente se recalcule ───
    //
    // Sa colonne `track_count` n'était mise à jour qu'à l'enregistrement de ses
    // règles. Or son contenu bouge tout seul : une playlist « les plus
    // écoutés » créée alors qu'aucun morceau n'avait d'écoute restait figée à
    // zéro dans la barre latérale, même après en avoir écouté dix. Le même
    // piège que le compteur de « Grunge », sous une autre forme — un chiffre
    // qui a l'air d'une donnée alors qu'il n'est qu'un souvenir.
    //
    // On paie une requête par playlist intelligente, à l'ouverture et au
    // rafraîchissement seulement. Mesuré sur quatorze mille pistes, chacune
    // tient dans la fraction de seconde ; afficher un chiffre faux coûte plus
    // cher.
    //
    // Un échec laisse la valeur enregistrée plutôt que d'effacer la liste : un
    // compteur approximatif vaut mieux qu'une barre latérale vide.
    for p in playlists.iter_mut().filter(|p| p.is_smart) {
        let Some(json) = PlaylistRepository::find_rules(pool, p.id).await.ok().flatten()
        else {
            continue;
        };
        let Ok(rules) = serde_json::from_str(&json) else {
            continue;
        };
        if let Ok(n) = crate::core::smart_playlist::engine::count(pool, &rules, crate::core::smart_playlist::engine::Scope::Playlist(p.id)).await {
            p.track_count = n;
        }
    }

    Ok(playlists)
}

pub async fn get_playlist(
    pool: &SqlitePool,
    playlist_id: i64,
) -> Result<Playlist, CommandError> {

    let playlist: Playlist = match PlaylistRepository::find_by_id(pool, playlist_id).await {
        Ok(Some(playlist)) => playlist,
        Ok(None) => return Err(CommandError::not_found("playlist_not_found", "Playlist introuvable.")),
        Err(e) => return Err(format!("Lecture de la playlist impossible : {}", e).into())
    };

    Ok(playlist)
}

pub async fn create_playlist(
    pool: &SqlitePool,
    payload: CreatePlaylistPayload,
) -> Result<Playlist, String> {

    let playlist: Playlist = match PlaylistRepository::insert_playlist(
        pool,
        payload.profile_id,
        None,
        payload.name,
        payload.description,
        payload.color,
        payload.icon,
        None,
        0,
    ).await {
        Ok(playlist) => playlist,
        Err(e) => return Err(format!("Création de la playlist impossible : {}", e))
    };


    Ok(playlist)
}

pub async fn update_playlist(
    pool: &SqlitePool,
    payload: UpdatePlaylistPayload,
) -> Result<Playlist, CommandError> {

    let existing: Playlist = match PlaylistRepository::find_by_id(pool, payload.id).await {
        Ok(Some(playlist)) => playlist,
        Ok(None) => return Err(CommandError::not_found("playlist_not_found", "Playlist introuvable.")),
        Err(e) => return Err(format!("Lecture de la playlist impossible : {}", e).into())
    };

    let playlist: Playlist = match PlaylistRepository::update_playlist(
        pool,
        payload.id,
        payload.name,
        payload.description,
        payload.color,
        payload.icon,
        existing.cover,
        existing.library_id,
        existing.position,
    ).await {
        Ok(Some(playlist)) => playlist,
        Ok(None) => return Err(CommandError::not_found("playlist_not_found", "Playlist introuvable.")),
        Err(e) => return Err(format!("Mise à jour de la playlist impossible : {}", e).into())
    };

    Ok(playlist)
}

/// Nouvel ordre des playlists du profil (barre latérale), `ids` dans l'ordre voulu.
pub async fn reorder_playlists(pool: &SqlitePool, profile_id: i64, ids: Vec<i64>) -> Result<(), String> {
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    for (position, id) in ids.iter().enumerate() {
        PlaylistRepository::set_position(&mut *tx, *id, profile_id, position as i64)
            .await
            .map_err(|e| format!("reorder_playlists: {e}"))?;
    }
    tx.commit().await.map_err(|e| e.to_string())
}

/// Épingle la playlist dans la barre latérale, ou l'en retire.
pub async fn set_playlist_pinned(
    pool: &SqlitePool,
    playlist_id: i64,
    pinned: bool,
) -> Result<(), CommandError> {
    let touched = PlaylistRepository::set_pinned(pool, playlist_id, pinned)
        .await
        .map_err(|e| format!("set_playlist_pinned: {e}"))?;
    if touched == 0 {
        return Err(CommandError::not_found("playlist_not_found", "Playlist introuvable."));
    }
    Ok(())
}

pub async fn delete_playlist(
    pool: &SqlitePool,
    playlist_id: i64,
) -> Result<(), String> {

    // Son fichier exporté part avec elle.
    crate::service::playlist::auto_export::forget(pool, playlist_id).await;
    PlaylistRepository::delete_playlist(pool, playlist_id)
        .await
        .map(|_| ())
        .map_err(|e| format!("Suppression de la playlist impossible : {e}"))
}

pub async fn get_playlist_tracks(
    pool: &SqlitePool,
    playlist_id: i64,
) -> Result<Vec<PlaylistTrackRow>, String> {
    tracks_of(pool, playlist_id).await
}

/// Importe une liste .m3u / .m3u8 / .xspf envoyée sous le nom `file_name`.
pub async fn playlist_import_m3u(
    pool: &SqlitePool,
    profile_id: i64,
    file_name: &str,
    content: Vec<u8>,
) -> Result<Option<crate::service::playlist::m3u_service::M3uImport>, String> {
    crate::service::playlist::m3u_service::import(pool, profile_id, std::path::Path::new(file_name), content).await
}

/// Exporte la playlist en .m3u ; rend (écrits, laissés de côté faute de chemin).
pub async fn playlist_export_m3u(pool: &SqlitePool, playlist_id: i64, dest: String) -> Result<(usize, usize), String> {
    let tracks = tracks_of(pool, playlist_id).await?;
    crate::service::playlist::m3u_service::export(pool, &tracks, std::path::Path::new(&dest)).await
}

/// Les morceaux d'une playlist, rangés ou calculés (intelligente).
pub(crate) async fn tracks_of(pool: &sqlx::SqlitePool, playlist_id: i64) -> Result<Vec<PlaylistTrackRow>, String> {

    // ─── Une playlist intelligente se calcule au lieu de se lire ───
    //
    // La bifurcation est ici, et nulle part ailleurs : la page, la lecture, la
    // mise en file et l'export interrogent tous cette commande. Elle rend la
    // même forme dans les deux cas, si bien que rien en aval n'a à connaître la
    // différence.
    let rules = PlaylistRepository::find_rules(pool, playlist_id)
        .await
        .map_err(|e| format!("Lecture de la playlist impossible : {e}"))?;

    if let Some(json) = rules {
        let rules: crate::core::smart_playlist::rules::SmartRules =
            serde_json::from_str(&json).map_err(|e| format!("Règles illisibles : {e}"))?;
        return crate::core::smart_playlist::engine::evaluate(pool, playlist_id, &rules, crate::core::smart_playlist::engine::Scope::Playlist(playlist_id))
            .await;
    }

    let tracks: Vec<PlaylistTrackRow> = match PlaylistItemRepository::find_all_tracks_by_playlist_id(pool, playlist_id).await {
        Ok(tracks) => tracks,
        Err(e) => return Err(format!("Lecture des morceaux de la playlist impossible : {}", e))
    };

    Ok(tracks)
}

/// Ajoute un morceau du profil, désigné par son identifiant ou par le chemin de son fichier.
/// Déjà dans la playlist : il garde sa place, ce n'est pas une erreur.
pub async fn add_track_to_playlist(
    pool: &SqlitePool,
    playlist_id: i64,
    library_track_id: Option<String>,
    path: Option<String>,
    profile_id: i64,
) -> Result<(), CommandError> {
    let unknown = || CommandError::invalid("track_not_in_library", "Ce morceau n'est pas en bibliothèque.");

    let track_id = match (library_track_id, path) {
        (Some(id), _) => id,
        (None, Some(path)) => LibraryTrackRepository::find_id_by_path(pool, profile_id, &path).await?.ok_or_else(unknown)?,
        (None, None) => return Err(CommandError::invalid("track_reference_missing", "Il faut fournir library_track_id ou path.")),
    };

    let done = add_tracks_to_playlist(pool, playlist_id, &[track_id], profile_id).await?;
    if done.missing > 0 { Err(unknown()) } else { Ok(()) }
}

/// Ajoute plusieurs morceaux d'un coup, dans l'ordre reçu ; ceux qui y sont déjà et les inconnus
/// n'arrêtent rien. Tout passe ou rien.
pub async fn add_tracks_to_playlist(
    pool: &SqlitePool,
    playlist_id: i64,
    track_ids: &[String],
    profile_id: i64,
) -> Result<BulkAdded, CommandError> {
    let ids = json_list(track_ids);

    let mut tx = pool.begin().await?;
    let added = PlaylistItemRepository::insert_all(&mut *tx, playlist_id, &ids, profile_id).await?;
    if added > 0 {
        PlaylistRepository::recalculate_stats(&mut *tx, playlist_id).await?;
    }
    let missing = LibraryAccessRepository::count_tracks_not_in_profile(&mut *tx, &ids, profile_id).await?;
    tx.commit().await?;

    Ok(BulkAdded { added, missing })
}

pub async fn remove_track_from_playlist(
    pool: &SqlitePool,
    playlist_item_id: i64,
) -> Result<(), String> {

    // Récupérer le playlist_id avant suppression pour recalculer les stats
    let item = PlaylistItemRepository::find_by_id(pool, playlist_item_id)
        .await
        .map_err(|e| format!("Recherche de l'élément de playlist impossible : {}", e))?;

    PlaylistItemRepository::delete_playlist_item(pool, playlist_item_id)
        .await
        .map_err(|e| format!("Retrait du morceau impossible : {}", e))?;

    // Recalculer les stats
    if let Some(item) = item {
        if let Err(e) = PlaylistRepository::recalculate_stats(pool, item.playlist_id).await {
            tracing::warn!("recalculate_stats failed: {}", e);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TestServer;

    /// Le profil a les morceaux t1 à t4 (10 s chacun) et une playlist vide ; « foreign » est à un autre profil.
    async fn world() -> (TestServer, i64, i64) {
        let server = TestServer::with_admin().await;
        let me = server.add_profil("user-1", "David").await;
        let other = server.add_profil("user-1", "Alice").await;
        let pool = server.state.db.pool();
        for (profil, tracks) in [(me, &["t1", "t2", "t3", "t4"][..]), (other, &["foreign"][..])] {
            let library: i64 = sqlx::query_scalar("INSERT INTO library (profil_id, name) VALUES (?, 'Musique') RETURNING id")
                .bind(profil)
                .fetch_one(pool)
                .await
                .unwrap();
            for id in tracks {
                sqlx::query("INSERT INTO library_files (id, library_id, path, filename) VALUES ('f-' || ?1, ?2, '/m/' || ?1, ?1)")
                    .bind(id)
                    .bind(library)
                    .execute(pool)
                    .await
                    .unwrap();
                sqlx::query("INSERT INTO library_tracks (id, library_id, file_id, title, title_normalized, duration) VALUES (?1, ?2, 'f-' || ?1, ?1, ?1, 10)")
                    .bind(id)
                    .bind(library)
                    .execute(pool)
                    .await
                    .unwrap();
            }
        }
        let playlist = sqlx::query_scalar("INSERT INTO playlists (profil_id, name) VALUES (?, 'Liste') RETURNING id")
            .bind(me)
            .fetch_one(pool)
            .await
            .unwrap();
        (server, me, playlist)
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| id.to_string()).collect()
    }

    #[tokio::test]
    async fn a_bulk_add_keeps_the_order_and_skips_what_is_already_there() {
        let (server, me, playlist) = world().await;
        let pool = server.state.db.pool();

        let first = add_tracks_to_playlist(pool, playlist, &ids(&["t3", "t1"]), me).await.unwrap();
        assert_eq!(first, BulkAdded { added: 2, missing: 0 });
        // t1 y est déjà et t4 est demandé deux fois : le reste passe quand même.
        let second = add_tracks_to_playlist(pool, playlist, &ids(&["t4", "t1", "t2", "t4"]), me).await.unwrap();
        assert_eq!(second, BulkAdded { added: 2, missing: 0 });

        assert_eq!(PlaylistItemRepository::track_ids(pool, playlist).await.unwrap(), ["t3", "t1", "t4", "t2"]);
        let saved = PlaylistRepository::find_by_id(pool, playlist).await.unwrap().unwrap();
        assert_eq!((saved.track_count, saved.duration), (4, 40));

        // Un ajout à l'unité prend la suite.
        sqlx::query("DELETE FROM playlist_items WHERE library_track_id = 't3'").execute(pool).await.unwrap();
        add_track_to_playlist(pool, playlist, Some("t3".into()), None, me).await.unwrap();
        assert_eq!(PlaylistItemRepository::track_ids(pool, playlist).await.unwrap(), ["t1", "t4", "t2", "t3"]);
        server.cleanup().await;
    }

    /// Deux profils ont importé le même dossier : chacun garde ses pistes, ses écoutes et ses listes.
    #[tokio::test]
    async fn a_folder_shared_by_two_profiles_never_mixes_them() {
        let (server, me, playlist) = world().await;
        let pool = server.state.db.pool();
        // Le fichier de l'autre profil passe avant le mien dans la table.
        sqlx::query("UPDATE library_files SET path = '/m/t1' WHERE id = 'f-foreign'").execute(pool).await.unwrap();

        add_track_to_playlist(pool, playlist, None, Some("/m/t1".into()), me).await.unwrap();
        assert_eq!(PlaylistItemRepository::track_ids(pool, playlist).await.unwrap(), ["t1"]);
        let foreign = add_track_to_playlist(pool, playlist, Some("foreign".into()), None, me).await;
        assert!(foreign.is_err());

        let rows = crate::service::playlist::playlist_view::get_tracks_view_by_paths(pool, me, vec!["/m/t2".into(), "/m/t1".into()]).await.unwrap();
        assert_eq!(rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["t2", "t1"]);

        crate::service::library::catalog::mark_track_played(pool, me, "/m/t1".into()).await.unwrap();
        let plays: Vec<(String, i64)> = sqlx::query_as("SELECT id, play_count FROM library_tracks WHERE play_count > 0").fetch_all(pool).await.unwrap();
        assert_eq!(plays, [("t1".to_string(), 1)]);
        server.cleanup().await;
    }

    #[tokio::test]
    async fn a_bulk_add_leaves_out_unknown_tracks_and_those_of_another_profile() {
        let (server, me, playlist) = world().await;
        let pool = server.state.db.pool();

        let done = add_tracks_to_playlist(pool, playlist, &ids(&["foreign", "t1", "inconnu"]), me).await.unwrap();
        assert_eq!(done, BulkAdded { added: 1, missing: 2 });
        assert_eq!(PlaylistItemRepository::track_ids(pool, playlist).await.unwrap(), ["t1"]);

        let nothing = add_tracks_to_playlist(pool, playlist, &[], me).await.unwrap();
        assert_eq!(nothing, BulkAdded { added: 0, missing: 0 });
        server.cleanup().await;
    }

    #[tokio::test]
    async fn adding_or_liking_a_track_twice_is_not_an_error() {
        let (server, me, playlist) = world().await;
        let pool = server.state.db.pool();

        for id in ["t1", "t2", "t1"] {
            add_track_to_playlist(pool, playlist, Some(id.into()), None, me).await.unwrap();
        }
        assert_eq!(PlaylistItemRepository::track_ids(pool, playlist).await.unwrap(), ["t1", "t2"]);
        assert_eq!(PlaylistRepository::find_by_id(pool, playlist).await.unwrap().unwrap().track_count, 2);

        let first = add_track_liked(pool, "/m/t1".into(), me).await.unwrap();
        sqlx::query("UPDATE track_liked SET created_at = '2020-01-01 00:00:00'").execute(pool).await.unwrap();
        let again = add_track_liked(pool, "/m/t1".into(), me).await.unwrap();
        assert_eq!(again.id, first.id);
        let kept: String = sqlx::query_scalar("SELECT created_at FROM track_liked").fetch_one(pool).await.unwrap();
        assert!(kept.starts_with("2020-01-01"), "la date du premier J'aime reste : {kept}");
        server.cleanup().await;
    }

    #[tokio::test]
    async fn a_bulk_like_skips_what_is_liked_ignored_or_foreign() {
        let (server, me, _) = world().await;
        let pool = server.state.db.pool();
        sqlx::query("UPDATE library_files SET status = 'ignored' WHERE id = 'f-t4'").execute(pool).await.unwrap();
        add_track_liked(pool, "/m/t1".into(), me).await.unwrap();

        let done = add_tracks_liked(pool, &ids(&["t1", "t2", "foreign", "t3", "t4"]), me).await.unwrap();
        assert_eq!(done, BulkAdded { added: 2, missing: 1 });

        let mut liked: Vec<String> = get_tracks_liked(pool, me).await.unwrap().into_iter().map(|row| row.path).collect();
        liked.sort();
        assert_eq!(liked, ["/m/t1", "/m/t2", "/m/t3"]);
        server.cleanup().await;
    }
}
