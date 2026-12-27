import { get } from "svelte/store";
import { refreshAll } from "$app/navigation";

import { t, tc, lang } from "#lib/i18n/i18n.ts";
import { apiFetch } from "#lib/api/http.ts";
import { sendJson } from "#lib/api/json.ts";
import { fetchList, failureOf, sendOrToast, toastFailure } from "#lib/api/notify.ts";
import { couverturesPlaylists } from "#lib/stores/playlist/covers.store.ts";
import { toasts } from "#lib/stores/ui/popin/toast/toast.store.ts";
import type { TrackListRow } from "#lib/types/response/library.ts";
import type { BulkAdded, M3uImport, Playlist } from "#lib/types/response/playlist.ts";
import { downloadBlob, safeFileName } from "#lib/utils/download.ts";

// Les actions sur une playlist (repris du playlistStore de la 0.4). Le serveur
// garde la liste : après chaque changement, le layout la relit (barre latérale,
// accueil, page « Playlists ») et les mosaïques suivent.

/** Les playlists ont changé : tout ce qui les affiche se relit. */
export async function refreshPlaylists() {
    await Promise.all([refreshAll(), couverturesPlaylists.refresh()]);
}

/** Ce que renvoie le serveur après une passe d'export automatique (miroir de ExportReport). */
type ExportReport = { no_dir: boolean; playlists: number; written: number; tracks: number; absolute: number; skipped: number; errors: string[] };

/** Les morceaux d'une playlist (règles évaluées pour une intelligente). */
export async function playlistTracks(id: number): Promise<TrackListRow[]> {
    return fetchList<TrackListRow>(`/api/playlists/${id}/tracks`);
}

/** Morceaux par requête d'un ajout groupé. */
const BATCH = 5000;

/**
 * Envoie des morceaux dans une playlist, dans l'ordre, sans rien afficher. `asked` : les
 * morceaux demandés, sans les répétés ; `failure` : le message qui a arrêté l'envoi, ou `null`.
 */
export async function sendTracks(playlistId: number, tracks: Pick<TrackListRow, "id">[]) {
    const ids = [...new Set(tracks.map((track) => track.id))];
    const total = { asked: ids.length, added: 0, missing: 0, failure: null as string | null };
    for (let i = 0; i < ids.length; i += BATCH) {
        const outcome = await sendJson<BulkAdded>(`/api/playlists/${playlistId}/tracks/batch`, "POST", { track_ids: ids.slice(i, i + BATCH) });
        total.failure = failureOf(outcome);
        if (total.failure !== null) break;
        total.added += outcome.result?.data?.added ?? 0;
        total.missing += outcome.result?.data?.missing ?? 0;
    }
    return total;
}

/** « Ajouter à une playlist », et ce que ça a donné dans une notification. Rend faux si l'envoi a échoué. */
export async function addToPlaylist(playlist: Pick<Playlist, "id" | "name">, tracks: Pick<TrackListRow, "id">[]): Promise<boolean> {
    const { asked, added, missing, failure } = await sendTracks(playlist.id, tracks);
    // Compteurs de la barre latérale et mosaïques
    if (added > 0) await refreshPlaylists();

    const tr = get(t);
    const fmt = (n: number) => n.toLocaleString(get(lang));
    if (failure !== null) toasts.push({ type: "error", title: tr("notify.error"), message: failure });
    if (failure !== null && added === 0) return false;

    const already = failure === null ? asked - added - missing : 0;
    if (asked > 0 && already === asked) {
        toasts.push({ type: "info", title: playlist.name, message: tr("notify.already_in", { name: playlist.name }) });
        return true;
    }
    const message = [
        asked === 1 && added === 1
            ? tr("notify.added_to", { name: playlist.name })
            : get(tc)(added, "notify.added_to_one", "notify.added_to_n", { n: fmt(added), name: playlist.name }),
        already > 0 ? tr("notify.already_there", { n: fmt(already) }) : null,
        missing > 0 ? tr("playlists_view.import_m3u_missing", { n: fmt(missing) }) : null,
    ].filter(Boolean).join(" · ");
    toasts.push(added > 0
        ? { type: "success", title: tr("notify.added"), message }
        : { type: "error", title: playlist.name, message });
    return failure === null;
}

export async function setPinned(id: number, pinned: boolean) {
    await sendOrToast(`/api/playlists/${id}/pinned`, "PUT", { pinned });
    await refreshPlaylists();
}

/** Supprime la playlist ; rend vrai si le serveur l'a fait. */
export async function removePlaylist(playlist: Playlist): Promise<boolean> {
    if (!toastFailure(await sendJson(`/api/playlists/${playlist.id}`, "DELETE"))) return false;
    await refreshPlaylists();
    toasts.push({ type: "success", title: playlist.name, message: get(t)("playlist.deleted") });
    return true;
}

/**
 * Export automatique : le serveur écrit la playlist en .m3u8 dans le dossier
 * choisi par l'administrateur (Réglages › Export). Rend vrai si c'est fait.
 */
export async function setAutoExport(playlist: Playlist, enabled: boolean): Promise<boolean> {
    const tr = get(t);
    const outcome = await sendJson<ExportReport>(`/api/playlists/${playlist.id}/auto-export`, "PUT", { enabled });
    if (!toastFailure(outcome, tr("playlist_export.title")) || !outcome.result?.data) return false;
    await refreshPlaylists();
    const report = outcome.result.data;
    if (enabled && report.no_dir) {
        // Le dossier se règle côté serveur : la playlist reste marquée, l'export partira dès qu'il existe
        toasts.push({ type: "warning", title: tr("playlist_export.title"), message: tr("server.playlist_export_no_dir") });
    } else if (report.errors.length) {
        toasts.push({ type: "error", title: tr("playlist_export.title"), message: report.errors.join(" · ") });
    } else {
        toasts.push({ type: "success", title: playlist.name, message: tr(enabled ? "playlist_export.enabled" : "playlist_export.disabled") });
    }
    return true;
}

/** Télécharge la playlist en .m3u (via apiFetch : le profil actif part avec). */
export async function exportM3u(playlist: Pick<Playlist, "id" | "name">) {
    const tr = get(t);
    try {
        const res = await apiFetch(`/api/playlists/${playlist.id}/m3u`);
        if (!res.ok) throw new Error(String(res.status));
        downloadBlob(await res.blob(), `${safeFileName(playlist.name)}.m3u`);
    } catch {
        toasts.push({ type: "error", title: tr("playlist.export_m3u"), message: tr("msg.le_serveur_ne_repond_pas_reessayez_dans") });
        return;
    }
    toasts.push({ type: "success", title: playlist.name, message: tr("server.playlist_m3u_downloaded") });
}

/**
 * Listes .m3u / .m3u8 / .xspf d'un autre lecteur : une playlist chacune. Le serveur les
 * reçoit une par une et retrouve leurs morceaux dans les bibliothèques du profil.
 */
export async function importM3u(files: File[]) {
    const tr = get(t);
    const fmt = (n: number) => n.toLocaleString(get(lang));
    for (const file of files) {
        const body = new FormData();
        body.append("file", file, file.name);
        const outcome = await sendJson<M3uImport[]>("/api/playlists/m3u", "POST", body);
        const r = outcome.result?.valid ? outcome.result.data?.[0] : null;
        if (!r) {
            toasts.push({ type: "error", title: file.name, message: failureOf(outcome) ?? tr("forms.error_generic") });
            continue;
        }
        const message =
            tr("playlists_view.import_m3u_done").replace("{n}", fmt(r.added)) +
            (r.missing ? " · " + tr("playlists_view.import_m3u_missing").replace("{n}", fmt(r.missing)) : "");
        toasts.push({ type: r.added ? "success" : "error", title: r.name, message });
    }
    await refreshPlaylists();
}
