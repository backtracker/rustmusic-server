import { get } from "svelte/store";
import type { PageLoad } from "./$types";

import { sendJson } from "#lib/api/json.ts";
import { fetchList } from "#lib/api/notify.ts";
import { versions } from "#lib/stores/library/versions.store.ts";
import type { ArtistListRow, TrackListRow } from "#lib/types/response/library.ts";

// Un genre : ses morceaux, et les albums et artistes de la bibliothèque (la 0.4 les avait
// déjà en mémoire) pour en tirer ceux du genre.
export const load: PageLoad = async ({ params, fetch }) => {
    const base = `/api/libraries/${params.id}`;
    // Déjà décodé par SvelteKit : un second décodage plantait sur « 100% Hits ».
    const genre = params.genre;

    const [tracks, albums, artists] = await Promise.all([
        sendJson<TrackListRow[]>(`${base}/genre-tracks?genre=${encodeURIComponent(genre)}`, "GET", undefined, fetch),
        versions.albums(`${base}/albums`, fetch),
        fetchList<ArtistListRow>(`${base}/artists`, fetch),
    ]);

    return {
        genre,
        erreur: !tracks.result?.valid,
        tracks: get(versions).onMain(tracks.result?.data ?? []),
        allAlbums: albums,
        allArtists: artists,
    };
};
