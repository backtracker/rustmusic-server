import { get } from "svelte/store";
import type { PageLoad } from "./$types";

import { sendJson } from "#lib/api/json.ts";
import { fetchList } from "#lib/api/notify.ts";
import { versions } from "#lib/stores/library/versions.store.ts";
import type { ArtistListRow, ComposerView, TrackListRow } from "#lib/types/response/library.ts";

// Page d'un compositeur (tag `composer`) : ses morceaux, et de quoi en tirer ses albums,
// ses interprètes et sa photo (liste des compositeurs, ou l'artiste du même nom).
export const load: PageLoad = async ({ params, fetch }) => {
    const base = `/api/libraries/${params.id}`;
    // Déjà décodé par SvelteKit.
    const name = params.composer;
    const [tracks, composers, albums, artists] = await Promise.all([
        sendJson<TrackListRow[]>(`${base}/composer-tracks?name=${encodeURIComponent(name)}`, "GET", undefined, fetch),
        fetchList<ComposerView>(`${base}/composers`, fetch),
        versions.albums(`${base}/albums`, fetch),
        fetchList<ArtistListRow>(`${base}/artists`, fetch),
    ]);

    const k = name.trim().toLowerCase();
    return {
        name,
        tracks: get(versions).onMain(tracks.result?.data ?? []),
        failed: !tracks.result?.valid,
        composer: composers.find((c) => c.name.trim().toLowerCase() === k) ?? null,
        albums,
        artists,
    };
};
