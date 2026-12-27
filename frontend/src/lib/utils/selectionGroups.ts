import { get } from "svelte/store";

import { sendJson } from "#lib/api/json.ts";
import { fetchList, toastFailure } from "#lib/api/notify.ts";
import { selectionStore } from "#lib/stores/library/selection.store.ts";
import { versions } from "#lib/stores/library/versions.store.ts";
import type { PaginatedTracks, TrackListRow } from "#lib/types/response/library.ts";

// Cocher un album, un artiste, un genre, un compositeur ou un dossier (repris de la 0.4,
// helper/tools/selectionGroups) : le groupe est développé en pistes au clic.

export type GroupKind = "album" | "artist" | "genre" | "composer" | "path" | "playlist";

/** Tous les titres d'un artiste ; un échec est annoncé. */
async function artistTracks(url: string): Promise<TrackListRow[]> {
    const outcome = await sendJson<PaginatedTracks>(url);
    toastFailure(outcome);
    return outcome.result?.data?.tracks ?? [];
}

/** Les pistes d'un groupe, par l'API du serveur ; un titre en plusieurs qualités n'y est qu'une fois (sauf dossier et playlist). */
export async function groupTracks(kind: GroupKind, libraryId: number, id: string): Promise<TrackListRow[]> {
    const base = `/api/libraries/${libraryId}`;
    const q = encodeURIComponent(id);
    switch (kind) {
        case "album":
            return get(versions).shown(await versions.albumFiles(libraryId, id));
        case "artist":
            return get(versions).shown(await artistTracks(`${base}/artist-tracks/${id}?limit=5000`));
        case "genre":
            return get(versions).shown(await fetchList<TrackListRow>(`${base}/genre-tracks?genre=${q}`));
        case "composer":
            return get(versions).shown(await fetchList<TrackListRow>(`${base}/composer-tracks?name=${q}`));
        case "path":
            return fetchList<TrackListRow>(`${base}/folder-tracks?path=${q}`);
        case "playlist":
            return fetchList<TrackListRow>(`/api/playlists/${id}/tracks`);
    }
}

/** Clé stable d'un groupe : préfixée par la nature (un album et un artiste peuvent partager un id). */
export function groupKey(kind: GroupKind, libraryId: number, id: string): string {
    return `${kind}:${libraryId}:${id}`;
}

/** Coche ou décoche un groupe ; le décochage ne redemande rien. */
export async function toggleGroupSelection(kind: GroupKind, libraryId: number, id: string): Promise<void> {
    await toggleTracksGroup(groupKey(kind, libraryId, id), () => groupTracks(kind, libraryId, id));
}

/** Coche ou décoche un groupe dont l'appelant fournit les pistes. */
export async function toggleTracksGroup(cle: string, load: () => Promise<TrackListRow[]>): Promise<void> {
    if (selectionStore.hasGroup(cle)) {
        selectionStore.toggleGroup(cle, []);
        return;
    }
    const tracks = await load();
    if (!tracks.length) return; // panne, ou groupe vide : rien à cocher
    selectionStore.toggleGroup(cle, tracks.map((t) => ({ id: t.id, track: t })));
}
