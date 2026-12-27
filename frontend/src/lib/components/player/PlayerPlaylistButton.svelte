<script lang="ts">
  // « Ajouter à une playlist » directement dans le lecteur (#61), sans passer par le menu
  // du morceau : les playlists classiques du profil, et « Nouvelle playlist ».
  import Icon from "@iconify/svelte";
  import { page } from "$app/state";
  import { t } from "#lib/i18n/i18n.ts";
  import { addToPlaylist } from "#lib/actions/playlist/PlaylistAction.ts";
  import { popinStore } from "#lib/stores/ui/popin/popin.store.ts";
  import Menu from "#lib/components/ui/menu/Menu.svelte";
  import MenuItem from "#lib/components/ui/menu/MenuItem.svelte";
  import PlaylistForm from "#lib/components/playlist/PlaylistForm.svelte";
  import type { TrackListRow } from "#lib/types/response/library.ts";
  import type { Playlist } from "#lib/types/response/playlist.ts";

  let { track, class: classes = "" }: { track: TrackListRow; class?: string } = $props();

  let open = $state(false);
  // Une intelligente se remplit seule : seules les classiques reçoivent un morceau.
  const playlists = $derived(((page.data.playlists ?? []) as Playlist[]).filter((p) => !p.is_smart && !p.is_mix));

  async function ajouter(pl: Playlist, morceau = track) {
    open = false;
    await addToPlaylist(pl, [morceau]);
  }

  function creer() {
    open = false;
    // Le temps de nommer la playlist, le lecteur a pu passer au suivant
    const morceau = track;
    popinStore.open($t("playlist.new"), PlaylistForm, { oncreated: (pl: Playlist) => ajouter(pl, morceau) }, { icon: "lucide:list-music" });
  }
</script>

<div class="relative">
  <button type="button" class={classes} title={$t("menu.add_to_playlist")} aria-label={$t("menu.add_to_playlist")}
          aria-haspopup="menu" aria-expanded={open} onclick={() => (open = !open)}>
    <Icon icon="material-symbols-light:playlist-add-rounded" width="22" />
  </button>
  <!-- Le lecteur est en bas de l'écran : le menu s'ouvre vers le haut. -->
  <Menu bind:open class="top-auto! mt-0! bottom-full mb-2 w-64 max-h-80 overflow-y-auto scrollbar-app">
    <MenuItem icon="lucide:plus" onclick={creer}>{$t("playlist.new")}</MenuItem>
    {#if playlists.length}<div class="h-px my-1 mx-1.5 bg-(--rg-bd) dark:bg-white/8"></div>{/if}
    {#each playlists as pl (pl.id)}
      <MenuItem icon={pl.icon || "lucide:list-music"} onclick={() => ajouter(pl)}>
        {pl.name}
        {#snippet fin()}<span class="shrink-0 text-[11px] tabular-nums text-(--rg-mu2)">{pl.track_count}</span>{/snippet}
      </MenuItem>
    {/each}
  </Menu>
</div>
