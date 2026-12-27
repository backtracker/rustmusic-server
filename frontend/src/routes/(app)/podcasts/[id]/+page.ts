import type { PageLoad } from "./$types";

import { sendJson } from "#lib/api/json.ts";
import { fetchList } from "#lib/api/notify.ts";
import type { Episode, Podcast } from "#lib/types/response/online.ts";

// La fiche et ses épisodes ; introuvable (autre profil, désabonné) : la page le dit elle-même.
export const load: PageLoad = async ({ params, fetch }) => {
    const id = Number(params.id);
    const [podcast, episodes] = await Promise.all([
        sendJson<Podcast | null>(`/api/podcasts/${id}`, "GET", undefined, fetch),
        fetchList<Episode>(`/api/podcasts/${id}/episodes`, fetch),
    ]);

    return { id, podcast: podcast.result?.data ?? null, episodes: episodes };
};
