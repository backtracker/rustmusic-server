import type { PageLoad } from "./$types";

import { sendJson } from "#lib/api/json.ts";
import { fetchList } from "#lib/api/notify.ts";
import { versions } from "#lib/stores/library/versions.store.ts";
import type { ArtistListRow, GenreMix, LibraryStats } from "#lib/types/response/library.ts";

// La fiche d'un mix : de quoi retrouver sa définition (comme la page Mix : genres, albums
// pour les décennies, nombre de titres Hi-Res ; les mix créés viennent du layout), et les
// albums et artistes de la bibliothèque pour présenter ceux du tirage. Le tirage lui-même
// se fait dans la page, par le cache du jour partagé avec les cartes.
export const load: PageLoad = async ({ params, fetch }) => {
    const base = `/api/libraries/${params.id}`;
    const [genres, albums, artists, stats] = await Promise.all([
        fetchList<GenreMix>(`${base}/mix-genres`, fetch),
        versions.albums(`${base}/albums`, fetch),
        fetchList<ArtistListRow>(`${base}/artists`, fetch),
        sendJson<LibraryStats>(`${base}/stats`, "GET", undefined, fetch),
    ]);

    return {
        // Déjà décodée par SvelteKit
        cle: params.cle,
        mixGenres: genres,
        allAlbums: albums,
        allArtists: artists,
        hires: stats.result?.data?.quality_hires ?? 0,
    };
};
