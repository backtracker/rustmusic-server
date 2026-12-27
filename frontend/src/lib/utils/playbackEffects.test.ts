import { afterEach, describe, expect, it, vi } from "vitest";
import { writable } from "svelte/store";

const state = vi.hoisted(() => ({ player: null as unknown }));
vi.mock("#lib/stores/player/player.store.ts", () => ({ player: (state.player = writable({ playing: false, media: null, queue: [], index: -1 })) }));

import { startPlaybackEffects } from "./playbackEffects";

afterEach(() => vi.unstubAllGlobals());

describe("empêcher la mise en veille", () => {
    it("la pause rend tous les verrous, même demandés coup sur coup", async () => {
        const held = new Set<object>();
        const request = async () => {
            await new Promise((r) => setTimeout(r, 5));
            const lock = { released: false, release: async () => { lock.released = true; held.delete(lock); } };
            held.add(lock);
            return lock;
        };
        vi.stubGlobal("navigator", { wakeLock: { request } });
        vi.stubGlobal("document", { visibilityState: "visible", addEventListener() {}, removeEventListener() {} });

        const player = state.player as ReturnType<typeof writable<object>>;
        const stop = startPlaybackEffects();
        const tick = (playing: boolean) => player.set({ playing, media: null, queue: [], index: -1 });
        tick(true);
        tick(true);
        tick(true);
        await vi.waitFor(() => expect(held.size).toBeGreaterThan(0));
        tick(false);
        await new Promise((r) => setTimeout(r, 40));
        expect(held.size).toBe(0);
        stop();
    });
});
