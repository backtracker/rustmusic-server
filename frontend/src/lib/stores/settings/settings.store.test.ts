import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { settingsStore } from "./settings.store";

const answer = (valid: boolean) => new Response(JSON.stringify({ valid, data: {}, errors: valid ? {} : { x: "non" } }));

beforeEach(() => void vi.stubGlobal("document", { cookie: "", documentElement: { dataset: {} } }));
afterEach(() => vi.unstubAllGlobals());

describe("settingsStore", () => {
    it("refusé, le réglage reprend sa valeur", async () => {
        vi.stubGlobal("fetch", async () => answer(false));
        const saving = settingsStore.set("gapless", "false");
        expect(settingsStore.get("gapless")).toBe("false");
        expect(await saving).toBe(false);
        expect(settingsStore.get("gapless")).toBe("true");
    });

    it("rechangé pendant l'envoi : le refus n'efface pas le dernier choix", async () => {
        const waiting: ((r: Response) => void)[] = [];
        vi.stubGlobal("fetch", () => new Promise<Response>((r) => waiting.push(r)));
        const first = settingsStore.set("listen_threshold", "50");
        const second = settingsStore.set("listen_threshold", "80");
        await vi.waitFor(() => expect(waiting).toHaveLength(2));
        waiting[1](answer(true));
        await second;
        waiting[0](answer(false));
        await first;
        expect(settingsStore.get("listen_threshold")).toBe("80");
    });
});
