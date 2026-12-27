// Ce que le serveur garde de la lecture du profil : la file, la position du morceau ou
// de l'épisode, et la radio ou l'épisode laissé dans le lecteur. Un autre appareil (ou
// un rechargement de la page) les retrouve.

import { get } from "svelte/store";

import { apiFetch } from "#lib/api/http.ts";
import { sendJson } from "#lib/api/json.ts";
import { state, time, type Media, type PlayerState } from "#lib/stores/player/player.state.ts";
import type { TrackListRow } from "#lib/types/response/library.ts";

// ─── La file : enregistrée une seconde après le dernier changement ───

let queueTimer: ReturnType<typeof setTimeout> | null = null;

export function persistQueue() {
    if (queueTimer) clearTimeout(queueTimer);
    queueTimer = setTimeout(() => void sendQueue(), 1000);
}

async function sendQueue() {
    queueTimer = null;
    const s = get(state);
    await sendJson("/api/playback/queue", "PUT", {
        currentIndex: Math.max(0, s.index),
        isShuffled: s.shuffle,
        repeatMode: s.repeat,
        tracks: s.queue.map((t) => ({
            queueId: "",
            profilId: 0,
            position: 0,
            path: t.path,
            title: t.title,
            artist: t.artist,
            duration: t.duration,
            cover: t.thumbnail_path,
        })),
    });
}

type SavedQueue = Pick<PlayerState, "queue" | "index" | "shuffle" | "repeat">;

/** Chemins par requête : le serveur n'en lit pas plus à la fois. */
const PATHS_BATCH = 2000;

/** La file enregistrée, avec ses fiches ; `null` si elle est vide. */
export async function loadSavedQueue(): Promise<SavedQueue | null> {
    type QueueState = { currentIndex: number; isShuffled: boolean; repeatMode: string; tracks: { path: string }[] };
    const saved = (await sendJson<QueueState>("/api/playback/queue")).result?.data;
    if (!saved || saved.tracks.length === 0) return null;

    const paths = saved.tracks.map((t) => t.path);
    const byPath = new Map<string, TrackListRow>();
    for (let i = 0; i < paths.length; i += PATHS_BATCH) {
        const { result } = await sendJson<TrackListRow[]>("/api/playback/tracks", "POST", { paths: paths.slice(i, i + PATHS_BATCH) });
        // Une partie manquante raccourcirait la file pour de bon à son prochain enregistrement
        if (!result?.valid) return null;
        for (const track of result.data ?? []) byPath.set(track.path, track);
    }
    const queue = paths.map((path) => byPath.get(path)).filter((t): t is TrackListRow => !!t);
    if (queue.length === 0) return null;

    // Des fichiers ont pu disparaître depuis : le titre en cours recule d'autant
    const before = paths.slice(0, Math.max(0, saved.currentIndex)).filter((path) => byPath.has(path)).length;
    return {
        queue,
        index: Math.min(before, queue.length - 1),
        shuffle: saved.isShuffled,
        repeat: saved.repeatMode === "all" || saved.repeatMode === "one" ? saved.repeatMode : "off",
    };
}

// ─── La position : le morceau toutes les 15 secondes, l'épisode toutes les 5 ───

const TRACK_SAVE_SECONDS = 15;
const EPISODE_SAVE_SECONDS = 5;
let savedPosition = 0;

/** Un média commence à `position` : rien à enregistrer avant qu'il ait avancé. */
export function startPosition(position: number) {
    savedPosition = position;
}

/** Ce dont la position se garde : le morceau de la file ou l'épisode ; ni une radio, ni un média pas encore lancé. */
function resumable(): { url: string; body: (position: number) => object; every: number } | null {
    const { media, queue, index } = get(state);
    if (media?.kind === "episode" && !media.resume) {
        return { url: `/api/podcasts/episodes/${media.episodeId}/position`, body: (position) => ({ position }), every: EPISODE_SAVE_SECONDS };
    }
    const track = queue[index];
    if (media || !track) return null;
    return { url: "/api/playback/position", body: (position) => ({ path: track.path, position, duration: track.duration }), every: TRACK_SAVE_SECONDS };
}

export function savePosition(position: number) {
    const target = resumable();
    if (!target || Math.abs(position - savedPosition) < target.every) return;
    savedPosition = position;
    void sendJson(target.url, "PUT", target.body(position));
}

/** Pause ou page quittée : la position exacte, sans attendre le prochain enregistrement. */
export async function flushPosition() {
    const { position, duration } = get(time);
    const target = resumable();
    // Au tout début ou à la toute fin, il n'y a rien à reprendre
    if (!target || position < 1 || (duration > 0 && duration - position < 5)) return;
    savedPosition = position;
    // `keepalive` : la requête part même si l'onglet se ferme
    await apiFetch(target.url, {
        method: "PUT",
        keepalive: true,
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(target.body(position)),
    }).catch(() => {});
}

// ─── Reprise à la prochaine ouverture ───
// La radio ou l'épisode du lecteur est gardé à côté de la file ; `null` : la file.

let remembered: string | null = null;
let rememberTimer: ReturnType<typeof setTimeout> | null = null;

const mediaRef = (media: Media | null) => ({
    radio_url: media?.kind === "radio" ? (media.streamUrl ?? null) : null,
    episode_id: media?.kind === "episode" ? (media.episodeId ?? null) : null,
});

/** Ce média vient du serveur : inutile de le lui renvoyer. */
export function alreadyRemembered(media: Media) {
    remembered = JSON.stringify(mediaRef(media));
}

export function rememberMedia(media: Media | null) {
    const ref = mediaRef(media);
    const key = JSON.stringify(ref);
    if (rememberTimer) clearTimeout(rememberTimer);
    if (key === remembered) return;
    rememberTimer = setTimeout(() => {
        remembered = key;
        void sendJson("/api/playback/media", "PUT", ref);
    }, 500);
}

/** Tout ce qui attendait part maintenant : on change de profil ou de compte. */
export async function flushAll() {
    const queue = queueTimer !== null;
    if (queueTimer) clearTimeout(queueTimer);
    await Promise.all([flushPosition(), queue ? sendQueue() : null]);
}
