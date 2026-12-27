import type { PageLoad } from "./$types";

import { fetchList } from "#lib/api/notify.ts";
import type { ArtistListRow, ComposerView } from "#lib/types/response/library.ts";

// Artistes et compositeurs (tag `composer`) : deux rayons de la même vue, comme dans la 0.4.
export const load: PageLoad = async ({ params, fetch }) => {
    const base = `/api/libraries/${params.id}`;
    const [artists, composers] = await Promise.all([
        fetchList<ArtistListRow>(`${base}/artists`, fetch),
        fetchList<ComposerView>(`${base}/composers`, fetch),
    ]);

    return { artists, composers };
};
