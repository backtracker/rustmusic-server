// Lignes de l'atelier de tags : les valeurs du fichier, et celles que l'on corrige avant d'écrire.

import type { TagField, WorkshopTrack } from "#lib/types/response/tags.ts";

export const TAG_FIELDS: TagField[] = ["track_number", "title", "artist", "album", "album_artist", "disc_number", "year", "genre", "composer", "total_tracks", "total_discs", "comment"];

export type TagValues = Record<TagField, string>;
export type WorkshopRow = { path: string; cover: string | null; readable: boolean; writable: boolean; values: TagValues; original: TagValues };

const toValues = (tags: Record<string, unknown>) => Object.fromEntries(TAG_FIELDS.map((f) => [f, tags[f] == null ? "" : String(tags[f])])) as TagValues;

export const changedFields = (row: WorkshopRow) => TAG_FIELDS.filter((f) => row.values[f].trim() !== row.original[f].trim());

/**
 * Les lignes d'un nouveau relevé. La page est relue toute seule pendant un scan : les
 * corrections pas encore écrites restent, posées sur les tags fraîchement lus. Un relevé vide
 * (serveur injoignable) n'efface pas non plus ce qui est en cours.
 */
export function freshRows(current: WorkshopRow[], tracks: WorkshopTrack[], isAdmin: boolean): WorkshopRow[] {
    const edited = new Map(current.map((row) => [row.path, changedFields(row)] as const).filter(([, fields]) => fields.length));
    if (!tracks.length && edited.size) return current;

    const before = new Map(current.map((row) => [row.path, row]));
    return tracks.map((track) => {
        const original = toValues(track.tags as unknown as Record<string, unknown>);
        const values = { ...original };
        for (const f of edited.get(track.path) ?? []) values[f] = before.get(track.path)!.values[f];
        return { path: track.path, cover: track.cover, readable: track.readable, writable: track.writable && isAdmin, values, original };
    });
}
