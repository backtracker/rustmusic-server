import type { PageLoad } from "./$types";

import { sendJson } from "#lib/api/json.ts";
import { fetchList } from "#lib/api/notify.ts";
import { versions } from "#lib/stores/library/versions.store.ts";
import type { GenreMix, LibraryStats } from "#lib/types/response/library.ts";

// Ce qu'il faut pour composer les mix (0.4, page Mix) : les genres assez variés,
// les albums (décennies) et le nombre de titres Hi-Res. Les mix créés sont des
// playlists du profil, déjà chargées par le layout de l'application.
export const load: PageLoad = async ({ params, fetch }) => {
    const base = `/api/libraries/${params.id}`;
    const [genres, albums, stats] = await Promise.all([
        fetchList<GenreMix>(`${base}/mix-genres`, fetch),
        versions.albums(`${base}/albums`, fetch),
        sendJson<LibraryStats>(`${base}/stats`, "GET", undefined, fetch),
    ]);

    return {
        mixGenres: genres,
        albums,
        hires: stats.result?.data?.quality_hires ?? 0,
    };
};
