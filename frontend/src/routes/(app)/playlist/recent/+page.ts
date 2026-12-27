import type { PageLoad } from "./$types";

import { fetchList } from "$lib/api/notify";
import type { TrackListRow } from "$lib/types/response/library";
import type { RecentFile } from "$lib/types/response/playlist";

// L'historique ne garde que les chemins : on reprend les fiches, dans l'ordre.
export const load: PageLoad = async ({ fetch }) => {
    const files = await fetchList<RecentFile>("/api/playback/recent", fetch);

    const rows = files.length ? await fetchList<TrackListRow>("/api/playback/tracks", fetch, { paths: files.map((f) => f.path) }) : [];
    const byPath = new Map(rows.map((t) => [t.path, t]));

    return {
        tracks: files.map((f) => byPath.get(f.path)).filter((t): t is TrackListRow => !!t),
    };
};
