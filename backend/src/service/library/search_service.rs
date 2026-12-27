use sqlx::SqlitePool;
use crate::entity::search::search_result::SearchResult;
use crate::repository::artist::artist_repository::ArtistRepository;
use crate::repository::library::library_album_repository::LibraryAlbumRepository;
use crate::repository::library::library_track_repository::LibraryTrackRepository;
use crate::service::library::composer;
use crate::utils::string::string::SearchPattern;

pub async fn search(
    pool: &SqlitePool,
    query: String,
    limit: Option<i64>,
    // Le profil : chacun ne voit que ses bibliothèques.
    profile_id: i64,
) -> Result<Vec<SearchResult>, String> {
    let limit = limit.unwrap_or(10);
    let limits = SearchLimits {
        tracks: (limit + 1) / 2,
        albums: (limit * 3 / 10).max(1),
        artists: (limit * 2 / 10).max(1),
    };

    let found = search_by_kind(pool, &query, limits, profile_id).await?;

    let composers = composer::search(pool, &query, limits.artists as usize, profile_id)
        .await
        .map_err(|e| format!("Recherche des compositeurs impossible : {}", e))?;

    let mut results: Vec<SearchResult> = Vec::new();
    results.extend(found.tracks);
    results.extend(found.albums);
    results.extend(found.artists);
    results.extend(composers);

    Ok(results)
}

/// Nombre de résultats voulus par sorte ; négatif : sans limite.
#[derive(Clone, Copy)]
pub struct SearchLimits {
    pub tracks: i64,
    pub albums: i64,
    pub artists: i64,
}

pub struct FoundByKind {
    pub tracks: Vec<SearchResult>,
    pub albums: Vec<SearchResult>,
    pub artists: Vec<SearchResult>,
}

/// Morceaux, albums et artistes du profil, chacun avec son nombre de résultats (recherche Subsonic).
pub async fn search_by_kind(pool: &SqlitePool, query: &str, limits: SearchLimits, profile_id: i64) -> Result<FoundByKind, String> {
    let search_term = SearchPattern::new(query);

    let tracks = LibraryTrackRepository::search(pool, &search_term, limits.tracks, profile_id)
        .await
        .map_err(|e| format!("Recherche des morceaux impossible : {}", e))?;

    let albums = LibraryAlbumRepository::search(pool, &search_term, limits.albums, profile_id)
        .await
        .map_err(|e| format!("Recherche des albums impossible : {}", e))?;

    let artists = ArtistRepository::search(pool, &search_term, limits.artists, profile_id)
        .await
        .map_err(|e| format!("Recherche des artistes impossible : {}", e))?;

    Ok(FoundByKind { tracks, albums, artists })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::string::string::normalize_name;
    use sqlx::sqlite::SqlitePoolOptions;

    /// `LOWER` de SQLite ne replie que l'ASCII : « édith » ne trouvait rien, ni « кино ».
    #[tokio::test]
    async fn accents_and_other_alphabets_are_found_whatever_the_case() {
        let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./SQL/").run(&pool).await.unwrap();
        sqlx::query("INSERT OR IGNORE INTO profil (id, name) VALUES (1, 'T')").execute(&pool).await.unwrap();
        sqlx::query("INSERT OR IGNORE INTO library (id, profil_id, name) VALUES (1, 1, 'L')").execute(&pool).await.unwrap();
        for (id, artist, album, title) in [("1", "Édith Piaf", "Éternelle", "Été indien"), ("2", "Кино", "Группа крови", "Звезда"), ("3", "Muse", "Drones", "Reapers")] {
            sqlx::query("INSERT INTO artists (id, name, name_normalized, sort_name) VALUES (?1, ?2, ?3, ?2)").bind(id).bind(artist).bind(normalize_name(artist)).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_artists (id, library_id, artist_id) VALUES (?1, 1, ?1)").bind(id).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_albums (id, library_id, artist_id, title, title_normalized) VALUES (?1, 1, ?1, ?2, ?3)").bind(id).bind(album).bind(normalize_name(album)).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_files (id, library_id, path, filename, extension, size, status) VALUES (?1, 1, ?1, 'x', 'flac', 1, 'indexed')").bind(id).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_tracks (id, library_id, file_id, artist_id, library_album_id, title, title_normalized) VALUES (?1, 1, ?1, ?1, ?1, ?2, ?3)")
                .bind(id).bind(title).bind(title.to_lowercase()).execute(&pool).await.unwrap();
        }
        let limits = SearchLimits { tracks: 10, albums: 10, artists: 10 };
        let ids = |rows: &[SearchResult]| rows.iter().map(|r| r.id.clone()).collect::<Vec<_>>();
        for query in ["édith", "ÉDITH", "Edith"] {
            assert_eq!(ids(&search_by_kind(&pool, query, limits, 1).await.unwrap().artists), ["1"], "{query}");
        }
        assert_eq!(ids(&search_by_kind(&pool, "кино", limits, 1).await.unwrap().artists), ["2"]);
        assert_eq!(ids(&search_by_kind(&pool, "группа", limits, 1).await.unwrap().albums), ["2"]);
        assert_eq!(ids(&search_by_kind(&pool, "ÉTÉ", limits, 1).await.unwrap().tracks), ["1"]);
        assert_eq!(ids(&search_by_kind(&pool, "muse", limits, 1).await.unwrap().artists), ["3"]);
        assert!(search_by_kind(&pool, "!!!", limits, 1).await.unwrap().artists.is_empty());

        let (rows, total) = LibraryTrackRepository::find_tracks_paginated(&pool, 1, 0, 10, "lt.title", None, Some("édith"), false, &Default::default()).await.unwrap();
        assert_eq!((rows.len(), total), (1, 1), "l'onglet Morceaux filtre de la même façon");
    }

    /// Un artiste est commun au serveur : sa fiche comptait aussi la musique des autres profils.
    #[tokio::test]
    async fn an_artist_sheet_leaves_out_other_libraries() {
        let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./SQL/").run(&pool).await.unwrap();
        sqlx::query("INSERT INTO artists (id, name, name_normalized, sort_name) VALUES ('a', 'Muse', 'muse', 'Muse')").execute(&pool).await.unwrap();
        for id in [51, 52] {
            sqlx::query("INSERT INTO profil (id, name) VALUES (?1, 'P' || ?1)").bind(id).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library (id, profil_id, name) VALUES (?1, ?1, 'L')").bind(id).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_artists (id, library_id, artist_id) VALUES ('la' || ?1, ?1, 'a')").bind(id).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_albums (id, library_id, artist_id, title, title_normalized) VALUES ('al' || ?1, ?1, 'a', 'T', 't')").bind(id).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_files (id, library_id, path, filename, extension, size, status) VALUES ('f' || ?1, ?1, '/' || ?1, 'x', 'flac', 1, 'indexed')").bind(id).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_tracks (id, library_id, file_id, artist_id, title, title_normalized, duration) VALUES ('t' || ?1, ?1, 'f' || ?1, 'a', 'T', 't', 100)").bind(id).execute(&pool).await.unwrap();
        }
        let sheet = crate::service::library::catalog::get_artist(&pool, "a".into(), &[51]).await.unwrap();
        assert_eq!((sheet.total_albums, sheet.total_tracks, sheet.total_duration), (1, 1, 100.0));
    }
}
