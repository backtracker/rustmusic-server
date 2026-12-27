import { describe, expect, it } from "vitest";

import { DEFAULT_SHORTCUTS, resolveShortcuts, restoreDefault } from "./shortcuts";

describe("restoreDefault", () => {
    it("oublie la touche choisie", () => {
        expect(restoreDefault({ mute: ["X"], next: ["N"] }, "mute")).toEqual({ next: ["N"] });
    });

    it("l'action qui avait pris la touche reprend aussi la sienne, de proche en proche", () => {
        // mute est passé sur X, le mini-lecteur a pris M, la recherche a pris I
        const next = restoreDefault({ mute: ["X"], toggleMini: ["M"], search: ["I"] }, "mute");
        expect(next).toEqual({});
        const keys = Object.values(resolveShortcuts(JSON.stringify(next))).flat();
        expect(new Set(keys).size).toBe(keys.length);
        expect(resolveShortcuts(JSON.stringify(next))).toEqual(DEFAULT_SHORTCUTS);
    });
});
