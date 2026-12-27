import type { PageLoad } from "./$types";

import { sendJson } from "#lib/api/json.ts";
import { failureOf, fetchList } from "#lib/api/notify.ts";
import type { DirEntry, LibraryDir } from "#lib/types/response/library.ts";

// Les dossiers importés (racines du fil d'Ariane) et, avec `?path`, le contenu
// d'un dossier : le chemin vit dans l'adresse pour que « Précédent » remonte
// d'un niveau, là où la 0.4 le gardait en mémoire (le serveur refuse tout chemin
// hors des dossiers de la bibliothèque).
export const load: PageLoad = async ({ params, url, fetch }) => {
    const path = url.searchParams.get("path");
    const base = `/api/libraries/${params.id}`;

    const [dirs, entries] = await Promise.all([
        fetchList<LibraryDir>(`${base}/dirs`, fetch),
        path ? sendJson<DirEntry[]>(`${base}/folders?path=${encodeURIComponent(path)}`, "GET", undefined, fetch) : Promise.resolve(null),
    ]);

    return {
        path,
        dirs,
        entries: entries?.result?.data ?? [],
        // Dossier refusé ou disparu : la page le dit plutôt que d'afficher un dossier vide
        unreadable: entries ? failureOf(entries) : null,
    };
};
