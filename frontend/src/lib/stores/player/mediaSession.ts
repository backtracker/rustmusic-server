// Commandes multimédia du système (Media Session) : touches du clavier, écran de
// verrouillage, casque. Coupées dans les réglages (Général), l'onglet ne s'annonce plus.

import { settingsStore } from "#lib/stores/settings/settings.store.ts";

export type SystemCommands = {
    play: () => void;
    pause: () => void;
    next: () => void;
    previous: () => void;
    seek: (seconds: number) => void;
};

/** Ce que le système affiche ; `null` : rien en cours. */
export type NowPlaying = { title: string; artist?: string | null; album?: string | null; image?: string | null };

let commands: SystemCommands | null = null;
let announced: NowPlaying | null = null;

const supported = () => "mediaSession" in navigator;
const enabled = () => settingsStore.get("system_media_controls") !== "false";

function applyCommands() {
    if (!supported()) return;
    const on = enabled() ? commands : null;
    const session = navigator.mediaSession;
    session.setActionHandler("play", on && (() => on.play()));
    session.setActionHandler("pause", on && (() => on.pause()));
    session.setActionHandler("nexttrack", on && (() => on.next()));
    session.setActionHandler("previoustrack", on && (() => on.previous()));
    session.setActionHandler("seekto", on && ((details) => {
        if (details.seekTime !== undefined) on.seek(details.seekTime);
    }));
}

function applyMetadata() {
    if (!supported()) return;
    navigator.mediaSession.metadata = announced && enabled()
        ? new MediaMetadata({
              title: announced.title,
              artist: announced.artist ?? "",
              album: announced.album ?? "",
              artwork: announced.image ? [{ src: announced.image, sizes: "300x300" }] : [],
          })
        : null;
}

/** Branche les commandes du système sur le lecteur. */
export function setupMediaSession(handlers: SystemCommands) {
    commands = handlers;
    applyCommands();
}

/** Annonce au système ce qui joue. */
export function announce(what: NowPlaying | null) {
    announced = what;
    applyMetadata();
}

let wasEnabled: boolean | null = null;
settingsStore.subscribe(() => {
    if (enabled() === wasEnabled) return;
    wasEnabled = enabled();
    // Avant le premier son, il n'y a rien à brancher
    if (!commands) return;
    applyCommands();
    applyMetadata();
});
