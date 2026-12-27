// Lance un lot d'écriture de tags puis suit sa progression jusqu'au bilan.

import { sendJson } from "#lib/api/json.ts";
import type { BatchProgress, BatchReport, BatchState } from "#lib/types/response/tags.ts";

const POLL = 400;
/** Relevés sans nouvelle du lot avant d'abandonner (30 s) : une coupure passagère ne vaut pas un échec. */
const MAX_SILENT = 75;

/** `null` : le lot n'est pas parti, ou le serveur ne le connaît plus (redémarré, autre lot en cours). */
export async function runBatch(
    url: string,
    body: unknown,
    onprogress: (progress: BatchProgress) => void,
): Promise<BatchReport | null> {
    const { result } = await sendJson<string>(url, "PUT", body);
    const jobId = result?.data;
    if (!jobId) return null;

    for (let silent = 0; silent < MAX_SILENT; silent++) {
        await new Promise((resolve) => setTimeout(resolve, POLL));
        const { result: state } = await sendJson<BatchState>(`/api/tags/batch/${jobId}`);
        if (state?.data?.done) return state.data.done;
        if (!state?.data?.progress) continue;
        silent = 0;
        onprogress(state.data.progress);
    }
    return null;
}
