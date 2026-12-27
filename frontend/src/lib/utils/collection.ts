// Ce que partagent les fiches qui regroupent des titres (genre, période, compositeur,
// niveau de qualité, mix) : tri de leurs albums, artistes les plus présents.
import type { AlbumListRow } from "#lib/types/response/library.ts";
import { byName, compareYears } from "#lib/utils/sortKey.ts";

export type AlbumSort = "year" | "title" | "artist";

/**
 * Albums triés ; par année, les plus récents d'abord et les non datés à la fin.
 * `sameYear` : ce qui départage deux albums d'une même année.
 */
export function sortAlbums(albums: AlbumListRow[], by: AlbumSort, sameYear: "title" | "artist" = "title"): AlbumListRow[] {
    const title = (x: AlbumListRow, y: AlbumListRow) => byName(x.title, y.title);
    const artist = (x: AlbumListRow, y: AlbumListRow) => byName(x.artist, y.artist);
    const year = (x: AlbumListRow, y: AlbumListRow) => compareYears(x.year, y.year, false);
    return [...albums].sort((x, y) =>
        by === "title" ? title(x, y)
        : by === "artist" ? artist(x, y) || year(x, y)
        : year(x, y) || (sameYear === "artist" ? artist(x, y) : 0) || title(x, y));
}

/** Les éléments de `all` cités par `ids`, les plus cités d'abord. */
export function byPresence<T extends { id: string }>(ids: (string | null | undefined)[], all: T[]): T[] {
    const count = new Map<string, number>();
    for (const id of ids) if (id) count.set(id, (count.get(id) ?? 0) + 1);
    const byId = new Map(all.map((x) => [x.id, x]));
    return [...count]
        .sort((a, b) => b[1] - a[1])
        .map(([id]) => byId.get(id))
        .filter((x): x is T => !!x);
}
