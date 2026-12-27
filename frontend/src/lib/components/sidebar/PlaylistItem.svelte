<script lang="ts">
    // Une playlist de la barre latérale (repris de la 0.4) : vignette en mosaïque, nombre
    // de titres, et son menu (lire, épingler, modifier, exporter, supprimer).
    import { goto } from "$app/navigation";
    import { page } from "$app/state";

    import { lang, t, tc } from "#lib/i18n/i18n.ts";
    import EditPlaylistPopin from "#lib/components/playlist/popin/EditPlaylistPopin.svelte";
    import SmartPlaylistPopin from "#lib/components/playlist/smart/SmartPlaylistPopin.svelte";
    import { player } from "#lib/stores/player/player.store.ts";
    import { popinStore } from "#lib/stores/ui/popin/popin.store.ts";
    import { sidebarOpen } from "#lib/stores/ui/sidebar.store.ts";
    import type { Playlist } from "#lib/types/response/playlist.ts";
    import SidebarMenu, { type MenuItem } from "./SidebarMenu.svelte";
    import SidebarRow from "./SidebarRow.svelte";
    import SidebarThumbnail from "./SidebarThumbnail.svelte";
    import { exportM3u, playlistTracks, removePlaylist, setPinned } from "#lib/actions/playlist/PlaylistAction.ts";

    let { playlist, couvertures = [], replie = false }: { playlist: Playlist; couvertures?: string[]; replie?: boolean } = $props();

    const actif = $derived(page.url.pathname === `/playlist/${playlist.id}` || page.url.pathname === `/playlist/smart/${playlist.id}`);
    let menu = $state<{ x: number; y: number } | null>(null);

    const sousTitre = $derived.by(() => {
        const n = playlist.track_count;
        const genre = playlist.is_smart ? $t("sidebar.playlist_auto") : $t("sidebar.playlist");
        // Une playlist auto pas encore évaluée compte 0 : ne pas la dire vide.
        if (n === 0) return playlist.is_smart ? genre : `${genre} · ${$t("sidebar.empty")}`;
        const titres = $tc(n, "home.track_one", "home.tracks_n", { n: n.toLocaleString($lang) });
        return `${genre} · ${titres}`;
    });

    async function play() {
        const tracks = await playlistTracks(playlist.id);
        if (tracks.length) player.playList(tracks, 0);
    }

    function edit() {
        // Comme dans la 0.4 : les règles ou la fiche, en popin
        if (playlist.is_smart) popinStore.open($t("playlist.new_smart"), SmartPlaylistPopin, { playlistId: playlist.id }, { size: "xl", icon: "lucide:sparkles", flush: true });
        else popinStore.open($t("playlist.edit"), EditPlaylistPopin, { playlist }, { icon: "material-symbols:edit-outline-rounded" });
    }

    async function remove() {
        if (!confirm(`${$t("playlist.delete")} « ${playlist.name} » ?`)) return;
        const ici = actif;
        if ((await removePlaylist(playlist)) && ici) await goto("/account");
    }

    const items = $derived<MenuItem[]>([
        { icon: "material-symbols:play-arrow-rounded", label: $t("playlist.play"), action: play, disabled: playlist.track_count === 0 && !playlist.is_smart },
        { icon: playlist.pinned ? "material-symbols:keep-off-outline-rounded" : "material-symbols:keep-outline-rounded", label: playlist.pinned ? $t("sidebar.unpin") : $t("sidebar.pin"), action: () => setPinned(playlist.id, !playlist.pinned) },
        null,
        { icon: playlist.is_smart ? "material-symbols:auto-awesome-outline-rounded" : "material-symbols:edit-outline-rounded", label: playlist.is_smart ? $t("playlist.edit_rules") : $t("playlist.edit"), action: edit },
        { icon: "material-symbols:download-rounded", label: $t("playlist.export_m3u"), action: () => exportM3u(playlist) },
        null,
        { icon: "material-symbols:delete-outline-rounded", label: $t("playlist.delete"), action: remove, danger: true },
    ]);
</script>

<SidebarRow
    titre={playlist.name}
    {sousTitre}
    {replie}
    {actif}
    onclick={() => { goto(`/playlist/${playlist.id}`); sidebarOpen.set(false); }}
    onmenu={(x, y) => (menu = { x, y })}
>
    {#snippet vignette()}
        <SidebarThumbnail {couvertures} couleur={playlist.color} icone={playlist.is_smart ? "material-symbols:auto-awesome-outline-rounded" : playlist.icon || "material-symbols:queue-music-rounded"} />
    {/snippet}
</SidebarRow>

{#if menu}
    <SidebarMenu x={menu.x} y={menu.y} title={playlist.name} {items} onclose={() => (menu = null)} />
{/if}
