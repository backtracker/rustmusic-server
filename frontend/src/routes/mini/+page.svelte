<script lang="ts">
    import { goto } from "$app/navigation";
    import { onMount } from "svelte";

    import MiniPlayer from "#lib/components/player/MiniPlayer.svelte";
    import { player } from "#lib/stores/player/player.store.ts";
    import { versions } from "#lib/stores/library/versions.store.ts";
    import { liked } from "#lib/stores/playlist/like.store.ts";
    import { restoreMedia } from "#lib/components/online/play.ts";
    import { keyTaken } from "#lib/utils/keyboard.ts";

    // Mini-lecteur de l'application installée (raccourci « Mini-lecteur ») : la file du
    // profil, reprise dans une petite fenêtre, au dessin du mini-lecteur de la 0.4.
    onMount(() => {
        void versions.load();
        void liked.load();
        void player.restore().then(restoreMedia);
    });
</script>

<svelte:window onkeydown={(e) => { if (e.code === "Space" && !keyTaken(e)) { e.preventDefault(); player.toggle(); } }} />

<MiniPlayer fenetre onrestore={() => goto("/account")} onclose={() => window.close()} />
