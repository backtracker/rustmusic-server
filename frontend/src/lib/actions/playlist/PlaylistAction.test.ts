import { beforeEach, describe, expect, it, vi } from "vitest";

import { addToPlaylist, sendTracks } from "#lib/actions/playlist/PlaylistAction.ts";
import { sendJson } from "#lib/api/json.ts";
import { lang, ready } from "#lib/i18n/i18n.ts";
import { toasts } from "#lib/stores/ui/popin/toast/toast.store.ts";

vi.mock("$app/navigation", () => ({ refreshAll: vi.fn(async () => {}) }));
vi.mock("#lib/stores/playlist/covers.store.ts", () => ({ couverturesPlaylists: { refresh: vi.fn(async () => {}) } }));
vi.mock("#lib/api/json.ts", () => ({ sendJson: vi.fn() }));

const send = vi.mocked(sendJson);
const push = vi.spyOn(toasts, "push");
const list = { id: 7, name: "Route" };
const tracks = (n: number) => Array.from({ length: n }, (_, i) => ({ id: `t${i}` }));
const answer = (added: number, missing = 0) => ({ result: { valid: true, data: { added, missing }, errors: {} }, error: null, status: 200 }) as never;
const refusal = { result: null, error: "Hors ligne", status: 0 } as never;

beforeEach(async () => {
    send.mockReset();
    push.mockClear();
    lang.set("fr");
    await ready();
});

describe("ajout groupé à une playlist", () => {
    it("envoie tout en une requête, dans l'ordre et sans les répétés", async () => {
        send.mockResolvedValueOnce(answer(2));
        const total = await sendTracks(7, [{ id: "b" }, { id: "a" }, { id: "b" }]);
        expect(send).toHaveBeenCalledExactlyOnceWith("/api/playlists/7/tracks/batch", "POST", { track_ids: ["b", "a"] });
        expect(total).toEqual({ asked: 2, added: 2, missing: 0, failure: null });
    });

    it("découpe une très grande sélection et s'arrête au premier échec", async () => {
        send.mockResolvedValueOnce(answer(5000)).mockResolvedValueOnce(refusal);
        expect(await sendTracks(7, tracks(12000))).toEqual({ asked: 12000, added: 5000, missing: 0, failure: "Hors ligne" });
        expect(send).toHaveBeenCalledTimes(2);
    });

    it("dit combien y étaient déjà et combien ont disparu", async () => {
        send.mockResolvedValueOnce(answer(3, 1));
        expect(await addToPlaylist(list, tracks(6))).toBe(true);
        expect(push).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({
            type: "success", message: "3 morceaux ajoutés à Route · déjà présents : 2 · 1 absents de la bibliothèque",
        }));
    });

    it("n'annonce pas d'ajout quand tout y était déjà", async () => {
        send.mockResolvedValueOnce(answer(0));
        expect(await addToPlaylist(list, tracks(1))).toBe(true);
        expect(push).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ type: "info", message: "Déjà dans Route" }));
    });

    it("montre l'échec et le rend, pour garder la sélection", async () => {
        send.mockResolvedValueOnce(refusal);
        expect(await addToPlaylist(list, tracks(2))).toBe(false);
        expect(push).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ type: "error", message: "Hors ligne" }));
    });
});
