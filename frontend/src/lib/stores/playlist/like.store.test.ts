import { get } from "svelte/store";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { liked } from "./like.store";

/** Le serveur des « J'aime » ; `refused` : les chemins qu'il refuse. */
function server(refused: string[] = []) {
    const sent: string[] = [];
    vi.stubGlobal("fetch", async (_url: string, init: RequestInit) => {
        const { path } = JSON.parse(String(init.body));
        sent.push(path);
        return new Response(JSON.stringify({ valid: !refused.includes(path), data: true, errors: {} }));
    });
    return sent;
}

beforeEach(() => void vi.stubGlobal("document", { cookie: "", documentElement: { dataset: {} } }));
afterEach(() => vi.unstubAllGlobals());

describe("liked", () => {
    it("refusé, le cœur revient comme avant et l'appelant le sait", async () => {
        server(["a"]);
        expect(await liked.toggle("a")).toBe(false);
        expect(get(liked).paths.has("a")).toBe(false);
    });

    it("tout un album : seuls les titres qui changent partent", async () => {
        const sent = server();
        await liked.toggle("a");
        expect(await liked.setAll(["a", "b", "c"], true)).toBe(true);
        expect(sent).toEqual(["a", "b", "c"]);
        expect(await liked.setAll(["a", "b", "c"], false)).toBe(true);
        expect(get(liked).count).toBe(0);
    });

    it("tout un album dont un titre est refusé n'est pas annoncé réussi", async () => {
        const sent = server(["y"]);
        expect(await liked.setAll(["x", "y", "z"], true)).toBe(false);
        expect(sent).toEqual(["x", "y"]);
    });
});
