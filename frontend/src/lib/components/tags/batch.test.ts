import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const answers: unknown[] = [];
vi.mock("#lib/api/json.ts", () => ({
    sendJson: vi.fn(async (_url: string, method = "GET") =>
        method === "PUT" ? { result: { valid: true, data: "lot-1" }, error: null } : (answers.shift() ?? { result: { valid: true, data: { progress: null, done: null } }, error: null })),
}));

import { sendJson } from "#lib/api/json.ts";
import { runBatch } from "./batch";

const state = (data: unknown) => ({ result: { valid: true, data }, error: null });
const cut = { result: null, error: "injoignable" };

describe("suivi d'un lot de tags", () => {
    beforeEach(() => {
        answers.length = 0;
        vi.useFakeTimers();
    });
    afterEach(() => vi.useRealTimers());

    it("une coupure passagère ne fait pas passer le lot pour raté", async () => {
        const report = { job_id: "lot-1", total: 2, succeeded: 2, failures: [], cancelled: false };
        answers.push(state({ progress: { done: 1, total: 2 }, done: null }), cut, cut, state({ progress: null, done: report }));
        const seen: number[] = [];
        const run = runBatch("/api/tags/batch", {}, (p) => seen.push(p.done));
        await vi.runAllTimersAsync();
        expect(await run).toEqual(report);
        expect(seen).toEqual([1]);
    });

    it("lot oublié par le serveur : le suivi s'arrête", async () => {
        vi.mocked(sendJson).mockClear();
        const run = runBatch("/api/tags/batch", {}, () => {});
        await vi.runAllTimersAsync();
        expect(await run).toBeNull();
        expect(vi.mocked(sendJson).mock.calls.length).toBeLessThan(100);
    });
});
