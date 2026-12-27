// Ce qu'une écoute de la file déclenche côté serveur : le compteur d'écoutes de
// l'application, et le suivi d'écoute (ListenBrainz, Last.fm). Une fois par lecture du morceau.

import { invalidate } from "$app/navigation";

import { sendJson } from "#lib/api/json.ts";
import { settingsStore } from "#lib/stores/settings/settings.store.ts";
import { playCountAt, scrobbleAt } from "#lib/utils/listen.ts";
import type { TrackListRow } from "#lib/types/response/library.ts";

type Listened = Pick<TrackListRow, "path" | "duration">;

let listening: { path: string; startedAt: number; counted: boolean; scrobbled: boolean } | null = null;

/** Le morceau commence : une nouvelle écoute, annoncée aux services suivis. */
export function startListening(track: Listened) {
    listening = { path: track.path, startedAt: Math.floor(Date.now() / 1000), counted: false, scrobbled: false };
    void sendJson("/api/scrobble/now-playing", "POST", { path: track.path });
}

/** Même écoute, autre fichier (une autre qualité) : elle n'est ni recomptée ni renvoyée. */
export function moveListening(from: string, to: string) {
    if (listening?.path === from) listening.path = to;
}

/** À `position` secondes : chaque règle, une fois son seuil atteint. */
export function followListening(track: Listened, position: number) {
    if (listening?.path !== track.path) return;
    // Le compteur : le seuil choisi (« Compter un morceau comme écouté », Lecture), même passé ensuite.
    const countAt = playCountAt(track.duration ?? 0, settingsStore.get("listen_threshold"));
    if (!listening.counted && countAt !== null && position >= countAt) markPlayed(track.path);
    // Leur règle à eux : la moitié du morceau, ou 4 minutes (le réglage du compteur n'y change rien).
    const scrobble = scrobbleAt(track.duration ?? 0);
    if (!listening.scrobbled && scrobble !== null && position >= scrobble) {
        listening.scrobbled = true;
        void sendJson("/api/scrobble/listen", "POST", { path: track.path, listened_at: listening.startedAt });
    }
}

/** Fin du morceau : pas encore compté (durée inconnue…), il l'est ici. */
export function finishListening(track: Listened) {
    if (listening?.path === track.path && listening.counted) return;
    markPlayed(track.path);
}

function markPlayed(path: string) {
    if (listening?.path === path) listening.counted = true;
    // Les statistiques ouvertes (« les plus écoutés », total) se relisent.
    void sendJson("/api/libraries/played", "POST", { path }).then(({ result }) => {
        if (result?.valid) void invalidate("app:stats");
    });
}
