import { derived, get, writable } from "svelte/store";

import { sendJson } from "#lib/api/json.ts";
import { toastFailure } from "#lib/api/notify.ts";
import { versions } from "#lib/stores/library/versions.store.ts";

// Les titres aimés du profil, par chemin : un cœur se lit en O(1) partout (lecteur,
// hero, listes, menus). Un « J'aime » vaut pour toutes les qualités du titre.

/** Les chemins aimés, tels que le serveur les garde. */
const raw = writable<Set<string>>(new Set());
/** Une première liste est arrivée : vide, elle veut alors dire « aucun titre aimé ». */
const loaded = writable(false);

const view = derived([raw, versions, loaded], ([$raw, $versions, $loaded]) => {
    const paths = new Set($raw);
    for (const song of $versions.songs) {
        if (song.files.some((f) => $raw.has(f.path))) song.files.forEach((f) => paths.add(f.path));
    }
    return { paths, count: $raw.size, loaded: $loaded };
});

/** Charge les titres aimés du profil. */
async function load(fetchFn: typeof fetch = fetch) {
    const { result } = await sendJson<{ path: string }[]>("/api/playlists/liked", "GET", undefined, fetchFn);
    if (!result?.valid) return;
    raw.set(new Set((result.data ?? []).map((r) => r.path)));
    loaded.set(true);
}

/** Aime ou n'aime plus un morceau ; l'écran n'attend pas le serveur. `false` si c'est refusé (déjà annoncé). */
async function toggle(path: string): Promise<boolean> {
    const before = get(raw);
    const on = !get(view).paths.has(path);
    const changed = on ? [path] : get(versions).pathsOf(path).filter((p) => before.has(p));
    const apply = (add: boolean) => raw.update((set) => {
        const paths = new Set(set);
        for (const p of changed) {
            if (add) paths.add(p);
            else paths.delete(p);
        }
        return paths;
    });
    apply(on);
    const outcomes = await Promise.all(changed.map((p) => sendJson(on ? "/api/playlists/liked" : "/api/playlists/liked/remove", "POST", { path: p })));
    const done = outcomes.every((o) => toastFailure(o));
    if (!done) apply(!on);
    return done;
}

/** Aime, ou n'aime plus, tout un album ou un artiste : seuls les titres qui changent partent. S'arrête au premier refus. */
async function setAll(paths: string[], on: boolean): Promise<boolean> {
    for (const path of paths) if (get(view).paths.has(path) !== on && !(await toggle(path))) return false;
    return true;
}

export const liked = {
    subscribe: view.subscribe,
    load,
    toggle,
    setAll,
};
