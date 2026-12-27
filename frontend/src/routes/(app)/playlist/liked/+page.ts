import type { PageLoad } from "./$types";

import { fetchList } from "#lib/api/notify.ts";
import type { TrackListRow } from "#lib/types/response/library.ts";

// Titres aimés : les fiches de bibliothèque, dans l'ordre des likes (le plus récent d'abord).
export const load: PageLoad = async ({ fetch }) => {
    const [likes, rows] = await Promise.all([
        fetchList<{ path: string }>("/api/playlists/liked", fetch),
        fetchList<TrackListRow>("/api/playlists/liked/tracks", fetch),
    ]);
    const byPath = new Map(rows.map((x) => [x.path, x]));
    const ordre = [...new Set(likes.map((l) => l.path))];
    const tracks = ordre.map((p) => byPath.get(p)).filter((x): x is TrackListRow => !!x);
    // Un like sans place dans l'ordre (course entre les deux lectures) reste au bout
    for (const row of byPath.values()) if (!ordre.includes(row.path)) tracks.push(row);
    return { tracks };
};
