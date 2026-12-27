import { describe, expect, it } from "vitest";

import type { WorkshopTrack } from "#lib/types/response/tags.ts";
import { changedFields, freshRows } from "./workshopRows";

const track = (path: string, tags: Record<string, unknown>) => ({ path, tags, cover: null, readable: true, writable: true }) as unknown as WorkshopTrack;

describe("atelier de tags : relecture de la page", () => {
    const first = () => freshRows([], [track("/a.flac", { title: "Un", year: 1999 }), track("/b.flac", { title: "Deux" })], true);

    it("pendant un scan, les corrections pas encore écrites restent", () => {
        const rows = first();
        rows[0].values.title = "Un (corrigé)";
        const after = freshRows(rows, [track("/a.flac", { title: "Un", year: 2000 }), track("/b.flac", { title: "Deux bis" })], true);
        expect(after[0].values).toMatchObject({ title: "Un (corrigé)", year: "2000" });
        expect(changedFields(after[0])).toEqual(["title"]);
        expect(after[1].values.title).toBe("Deux bis");
        expect(changedFields(after[1])).toEqual([]);
    });

    it("une fois écrites, elles ne comptent plus", () => {
        const rows = first();
        rows[0].values.title = "Corrigé";
        expect(changedFields(freshRows(rows, [track("/a.flac", { title: "Corrigé", year: 1999 })], true)[0])).toEqual([]);
    });

    it("un relevé vide n'efface pas des corrections en cours, mais vide l'atelier sinon", () => {
        const rows = first();
        expect(freshRows(rows, [], true)).toEqual([]);
        rows[1].values.genre = "Jazz";
        expect(freshRows(rows, [], true)).toBe(rows);
    });
});
