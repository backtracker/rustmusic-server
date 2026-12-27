import { redirect } from "@sveltejs/kit";
import type { PageLoad } from "./$types";

import { fetchList } from "#lib/api/notify.ts";
import { versions } from "#lib/stores/library/versions.store.ts";
import type { GenreView } from "#lib/types/response/library.ts";
import { genresQuery, readFilters } from "#lib/utils/genreFilter.ts";

// Les genres de la bibliothèque, et ses albums (le pseudo-genre « Sans genre »). Avec des
// filtres de titres dans l'adresse (décennies, qualité, formats), les mêmes genres comptés
// sur les seuls titres retenus : leurs cartes en montrent les chiffres et les pochettes.
export const load: PageLoad = async ({ params, url, fetch }) => {
    // Ancienne adresse d'un genre (`?genre=`, encore donnée par l'accueil) : sa page.
    const ancien = url.searchParams.get("genre");
    if (ancien) redirect(307, `/library/${params.id}/genres/${encodeURIComponent(ancien)}`);

    const base = `/api/libraries/${params.id}`;
    const filtres = genresQuery(readFilters(url.searchParams));
    const [genres, albums, filtered] = await Promise.all([
        fetchList<GenreView>(`${base}/genres`, fetch),
        versions.albums(`${base}/albums`, fetch),
        filtres ? fetchList<GenreView>(`${base}/genres${filtres}`, fetch) : null,
    ]);

    return {
        genres,
        albums,
        filtered,
    };
};
