import { describe, expect, it } from "vitest";

import type { AlbumListRow } from "#lib/types/response/library.ts";
import { byPresence, sortAlbums } from "./collection";

const album = (id: string, title: string, artist: string, year: number | null) => ({ id, title, artist, year }) as AlbumListRow;
const albums = [album("a", "The Zebra", "Bob", 1999), album("b", "Alpha", "Zoé", 1999), album("c", "Mid", "Bob", null), album("d", "Neuf", "Alice", 2020)];
const ids = (l: { id: string }[]) => l.map((x) => x.id).join("");

describe("sortAlbums", () => {
    it("par année : récents d'abord, non datés à la fin, titre ou artiste à égalité", () => {
        expect(ids(sortAlbums(albums, "year"))).toBe("dbac");
        expect(ids(sortAlbums(albums, "year", "artist"))).toBe("dabc");
    });
    it("par titre sans l'article, par artiste puis année", () => {
        expect(ids(sortAlbums(albums, "title"))).toBe("bcda");
        expect(ids(sortAlbums(albums, "artist"))).toBe("dacb");
    });
});

describe("byPresence", () => {
    it("les plus cités d'abord ; les vides et les inconnus sautés", () => {
        const all = [{ id: "x" }, { id: "y" }];
        expect(ids(byPresence(["x", null, "y", "y", "inconnu", undefined], all))).toBe("yx");
    });
});
