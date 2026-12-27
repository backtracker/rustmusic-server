// Lecteur hls.js attaché à l'élément audio (radio HLS), chargé à la demande.

let attached: { destroy(): void } | null = null;
// Change à chaque lancement : une radio dont le lecteur finit de se charger trop tard est abandonnée.
let turn = 0;

export function detachHls() {
    turn++;
    attached?.destroy();
    attached = null;
}

/**
 * Lit la liste `src` avec hls.js. Rend faux si le navigateur doit la lire lui-même, `null`
 * si autre chose a été lancé pendant le chargement. `onFatal` : la station ne répond plus.
 */
export async function attachHls(el: HTMLAudioElement, src: string, onFatal: () => void): Promise<boolean | null> {
    detachHls();
    const mine = turn;
    if (el.canPlayType("application/vnd.apple.mpegurl")) return false;
    const { default: Hls } = await import("hls.js");
    if (mine !== turn) return null;
    if (!Hls.isSupported()) return false;
    const reader = new Hls();
    reader.on(Hls.Events.ERROR, (_event, data) => {
        if (data.fatal && mine === turn) onFatal();
    });
    reader.loadSource(src);
    reader.attachMedia(el);
    attached = reader;
    return true;
}
