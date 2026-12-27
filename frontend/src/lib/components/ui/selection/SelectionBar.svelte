<script lang="ts">
  // Barre d'actions de la sélection multiple (0.4) : lire, tags, atelier, file, playlist.
  // Réécrire les fichiers du serveur est réservé aux administrateurs : tags et atelier
  // ne s'affichent que pour eux.
  import Icon from "@iconify/svelte";
  import { fly } from "svelte/transition";
  import { goto, refreshAll } from "$app/navigation";
  import { page } from "$app/state";
  import { t, tc, lang } from "#lib/i18n/i18n.ts";
  import { sendJson } from "#lib/api/json.ts";
  import { addToPlaylist } from "#lib/actions/playlist/PlaylistAction.ts";
  import { selectionStore } from "#lib/stores/library/selection.store.ts";
  import { tagWorkshop } from "#lib/stores/library/tagWorkshop.store.ts";
  import { player } from "#lib/stores/player/player.store.ts";
  import { popinStore } from "#lib/stores/ui/popin/popin.store.ts";
  import { toasts } from "#lib/stores/ui/popin/toast/toast.store.ts";
  import TagEditor from "#lib/components/tags/TagEditor.svelte";
  import type { Playlist } from "#lib/types/response/playlist.ts";
  import { closeOnOutside } from "#lib/utils/portal.ts";
  import { toastFailure } from "#lib/api/notify.ts";

  const selection = $derived($selectionStore);
  const canSelectAll = selectionStore.canSelectAll;
  const isAdmin = $derived(page.data.me?.user.role === "admin");
  // Hors d'une bibliothèque (playlist, recherche), `params.id` n'est pas une bibliothèque
  const libraryId = $derived(page.route.id?.startsWith("/(app)/library/") && page.params.id ? Number(page.params.id) : null);
  const playlists = $derived(((page.data.playlists ?? []) as Playlist[]).filter((p) => !p.is_smart));
  let showPlaylistMenu = $state(false);
  let barre = $state<HTMLElement | null>(null);
  let boutonPlaylists = $state<HTMLElement | null>(null);
  let menuPlaylists = $state<HTMLElement | null>(null);
  let menuLeft = $state(0);

  function togglePlaylistMenu() {
    if (barre && boutonPlaylists) {
      const bord = barre.getBoundingClientRect();
      menuLeft = Math.max(0, Math.min(boutonPlaylists.getBoundingClientRect().left - bord.left, bord.width - 192));
    }
    showPlaylistMenu = !showPlaylistMenu;
  }
  $effect(() => {
    if (showPlaylistMenu) return closeOnOutside(() => [boutonPlaylists, menuPlaylists], () => (showPlaylistMenu = false));
  });
  let busy = $state(false);

  /** « 1 morceau » / « n morceaux », nombre au format de la langue. */
  function count(n: number, one: string, many: string, extra: Record<string, string> = {}): string {
    return $tc(n, one, many, { n: n.toLocaleString($lang), ...extra });
  }

  function handlePlayAll() {
    const tracks = selectionStore.getSelectedTracks();
    if (tracks.length === 0) return;
    player.playList(tracks, 0, libraryId);
    selectionStore.stop();
  }

  /** Les chemins que le serveur sait réécrire (il seul connaît les conteneurs gérés) ; `null` si la demande échoue. */
  async function writablePaths(): Promise<{ all: string[]; writable: string[] } | null> {
    const all = selectionStore.getSelectedTracks().map((tk) => tk.path).filter(Boolean);
    busy = true;
    const outcome = await sendJson<string[]>("/api/tags/writable", "POST", { paths: all });
    busy = false;
    if (!toastFailure(outcome)) return null;
    return { all, writable: outcome.result?.data ?? [] };
  }

  async function handleEditTags() {
    const paths = await writablePaths();
    if (!paths) return;
    const { all, writable } = paths;
    if (writable.length === 0) {
      toasts.push({ type: "info", title: $t("tags.edit"), message: $t("tags.none_writable") });
      return;
    }
    if (writable.length < all.length) {
      toasts.push({ type: "info", title: $t("tags.edit"), message: `${all.length - writable.length} ${$t("tags.skipped_unsupported")}` });
    }
    selectionStore.stop();
    popinStore.open($t("tags.edit"), TagEditor, { paths: writable, onsaved: () => refreshAll() }, { size: "xl", icon: "lucide:tags" });
  }

  /** Le jeu de travail passe par le magasin : cinquante chemins ne tiennent pas dans une URL. */
  async function handleOpenWorkshop() {
    if (!libraryId) return;
    const paths = await writablePaths();
    if (!paths) return;
    const { writable } = paths;
    if (writable.length === 0) {
      toasts.push({ type: "info", title: $t("workshop.title"), message: $t("tags.none_writable") });
      return;
    }
    tagWorkshop.set({ paths: writable, label: $t("workshop.from_selection"), from: page.url.pathname + page.url.search });
    selectionStore.stop();
    await goto(`/library/${libraryId}/tags`);
  }

  function handleAddToQueue() {
    const tracks = selectionStore.getSelectedTracks();
    if (tracks.length === 0) return;
    player.enqueue(tracks);
    toasts.push({ type: "success", title: $t("notify.queued"), message: count(tracks.length, "notify.queued_one", "notify.queued_n") });
    selectionStore.stop();
  }

  async function handleAddToPlaylist(pl: Playlist) {
    const tracks = selectionStore.getSelectedTracks();
    if (tracks.length === 0) return;
    showPlaylistMenu = false;
    busy = true;
    const done = await addToPlaylist(pl, tracks);
    busy = false;
    // Un échec : la sélection reste pour réessayer
    if (done) selectionStore.stop();
  }

  const action = "flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer transition-colors disabled:opacity-40 disabled:cursor-not-allowed text-neutral-600 dark:text-neutral-300 hover:text-neutral-900 dark:hover:text-white hover:bg-neutral-100 dark:hover:bg-white/8";
</script>

{#if selection.active}
  <div bind:this={barre} class="fixed bottom-38 left-1/2 -translate-x-1/2 z-50 max-w-[calc(100vw-1rem)]" transition:fly={{ y: 20, duration: 200 }}>
    <!-- Hors de la rangée, qui défile et le couperait. -->
    {#if showPlaylistMenu}
      <div bind:this={menuPlaylists} class="absolute bottom-full mb-2 z-20 w-48 py-1 bg-white/95 dark:bg-neutral-950/95 backdrop-blur-xl border border-neutral-200 dark:border-white/10
                  rounded-xl shadow-2xl shadow-black/30 max-h-48 overflow-y-auto scrollbar-app" style:left="{menuLeft}px" transition:fly={{ y: 8, duration: 150 }}>
        {#each playlists as pl (pl.id)}
          <button type="button" class="w-full flex items-center gap-2.5 px-3 py-2 text-xs text-left cursor-pointer text-neutral-600 dark:text-neutral-300 hover:bg-neutral-100 dark:hover:bg-white/8 transition-colors"
                  onclick={() => handleAddToPlaylist(pl)}>
            <Icon icon={pl.icon || "lucide:list-music"} width="13" style="color: {pl.color || '#22c55e'};" class="opacity-70" />
            <span class="truncate">{pl.name}</span>
            <span class="ml-auto text-[10px] text-neutral-500">{pl.track_count}</span>
          </button>
        {:else}
          <p class="text-xs text-neutral-500 text-center py-3">{$t("menu.no_playlist")}</p>
        {/each}
      </div>
    {/if}
    <div class="flex items-center gap-2 px-4 py-2.5 rounded-2xl overflow-x-auto scrollbar-none
                bg-white/95 dark:bg-neutral-950/95 backdrop-blur-xl border border-neutral-200 dark:border-white/10
                shadow-[0_8px_32px_rgba(0,0,0,0.4)]">
      <span class="shrink-0 text-xs font-semibold text-emerald-600 dark:text-emerald-400 tabular-nums px-2">
        {count(selection.count, "actions.selected_one", "actions.selected_n")}
      </span>

      {#if selection.count > 0}
      <div class="shrink-0 w-px h-5 bg-neutral-200 dark:bg-white/10"></div>

      <button type="button" class="shrink-0 flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer transition-colors
                                  text-emerald-700 dark:text-white bg-emerald-500/10 dark:bg-emerald-500/15 hover:bg-emerald-500/20 dark:hover:bg-emerald-500/25"
              onclick={handlePlayAll}>
        <Icon icon="lucide:play" width={13} />
        {$t("albums_view.play")}
      </button>

      {#if isAdmin}
        <button type="button" class="shrink-0 {action}" onclick={handleEditTags} disabled={busy} title={$t("tags.edit")}>
          <Icon icon="lucide:tags" width={13} />
          {$t("tags.edit_short")}
        </button>
        <button type="button" class="shrink-0 {action}" onclick={handleOpenWorkshop} disabled={busy || !libraryId} title={$t("workshop.title")}>
          <Icon icon="lucide:table-properties" width={13} />
          {$t("workshop.short")}
        </button>
      {/if}

      <button type="button" class="shrink-0 {action}" onclick={handleAddToQueue}>
        <Icon icon="lucide:list-end" width={13} />
        {$t("mini.queue_tab")}
      </button>

      <div class="relative shrink-0">
        <button type="button" bind:this={boutonPlaylists} class={action} onclick={togglePlaylistMenu} aria-expanded={showPlaylistMenu} disabled={busy}>
          <Icon icon="lucide:list-music" width={13} />
          {$t("sidebar.playlist")}
        </button>
      </div>

      {/if}

      <div class="shrink-0 w-px h-5 bg-neutral-200 dark:bg-white/10"></div>

      {#if $canSelectAll}
        <button type="button" class="shrink-0 flex items-center gap-1.5 px-2 py-1.5 rounded-lg text-xs cursor-pointer transition-colors text-neutral-500 hover:text-neutral-800 dark:hover:text-neutral-300 hover:bg-neutral-100 dark:hover:bg-white/5"
                onclick={() => selectionStore.selectEverything()}>
          {$t("actions.select_all")}
        </button>
      {/if}
      {#if selection.count > 0}
        <button type="button" class="shrink-0 flex items-center gap-1.5 px-2 py-1.5 rounded-lg text-xs cursor-pointer transition-colors text-neutral-500 hover:text-neutral-800 dark:hover:text-neutral-300 hover:bg-neutral-100 dark:hover:bg-white/5"
                onclick={() => selectionStore.deselectAll()}>
          {$t("actions.deselect_all")}
        </button>
      {/if}
      <button type="button" class="shrink-0 flex items-center justify-center w-7 h-7 rounded-lg cursor-pointer transition-colors text-neutral-500 hover:text-neutral-900 dark:hover:text-white hover:bg-neutral-100 dark:hover:bg-white/8"
              onclick={() => selectionStore.stop()} aria-label={$t("actions.exit_selection")}>
        <Icon icon="lucide:x" width={14} />
      </button>
    </div>
  </div>
{/if}
