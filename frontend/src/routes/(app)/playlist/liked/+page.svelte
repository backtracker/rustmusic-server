<script lang="ts">
  // Titres aimés (0.4) : la page commune des playlists ; « Retirer des likes » dans le menu des morceaux.
  import { page } from "$app/state";
  import { t } from "#lib/i18n/i18n.ts";
  import { liked } from "#lib/stores/playlist/like.store.ts";
  import { couverturesPlaylists } from "#lib/stores/playlist/covers.store.ts";
  import PlaylistTracksView from "#lib/components/playlist/PlaylistTracksView.svelte";
  import type { Library, TrackListRow } from "#lib/types/response/library.ts";

  let { data } = $props();

  // Un cœur ôté ici ou ailleurs (lecteur, autre page) : la ligne part tout de suite, et revient si le serveur refuse.
  const tracks = $derived($liked.loaded ? data.tracks.filter((x) => $liked.paths.has(x.path)) : data.tracks);

  const libraries = $derived((page.data.libraries ?? []) as Library[]);
  const libraryId = $derived(libraries.find((l) => l.is_default)?.id ?? libraries[0]?.id ?? 0);

  async function remove(track: TrackListRow) {
    if ($liked.paths.has(track.path)) await liked.toggle(track.path);
    void couverturesPlaylists.refresh();
  }
</script>

<PlaylistTracksView
  title={$t("playlist_page.liked_title")}
  kicker={$t("playlist_page.collection")}
  color="#f43f5e"
  icon="material-symbols:favorite-rounded"
  {tracks}
  {libraryId}
  emptyTitle={$t("playlist_page.empty_liked")}
  emptyDesc={$t("playlist_page.empty_liked_desc")}
  onremove={remove}
  removeLabel={$t("playlist_page.remove_liked")}
/>
