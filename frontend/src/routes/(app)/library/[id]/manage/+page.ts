import type { PageLoad } from "./$types";

import { sendJson } from "$lib/api/json";
import { fetchList } from "$lib/api/notify";
import type { LibraryDir, LibraryStats } from "$lib/types/response/library";

export const load: PageLoad = async ({ params, fetch }) => {
    const base = `/api/libraries/${params.id}`;
    const [dirs, stats, lastScan] = await Promise.all([
        fetchList<LibraryDir>(`${base}/dirs`, fetch),
        sendJson<LibraryStats>(`${base}/stats`, "GET", undefined, fetch),
        sendJson<string | null>(`${base}/last-scan`, "GET", undefined, fetch),
    ]);

    return {
        dirs,
        stats: stats.result?.data ?? null,
        lastScan: lastScan.result?.data ?? null,
    };
};
