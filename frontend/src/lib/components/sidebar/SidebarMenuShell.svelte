<script lang="ts">
    // Coque des menus flottants de la barre latérale : portée au bout de <body>, recalée dans
    // la fenêtre (près du bas, elle s'ouvre vers le haut), fermée à côté ou sur Échap.
    import type { Snippet } from "svelte";
    import { scale } from "svelte/transition";

    import { dialogFocus } from "#lib/utils/dialogFocus.ts";
    import { menuKeys } from "#lib/utils/menuKeys.ts";
    import { motion } from "#lib/utils/motion.ts";
    import { closeOnOutside, portal } from "#lib/utils/portal.ts";

    type Props = {
        x: number;
        y: number;
        /** Le point donné est le bord droit du menu (bouton « … »), et non le gauche (clic droit). */
        alignRight?: boolean;
        label?: string;
        class?: string;
        onclose: () => void;
        children: Snippet;
    };
    let { x, y, alignRight = false, label, class: classes = "", onclose, children }: Props = $props();

    let el: HTMLElement | null = $state(null);
    let left = $state(0);
    let top = $state(0);

    $effect(() => {
        if (!el) return;
        const r = el.getBoundingClientRect();
        left = Math.max(8, Math.min(alignRight ? x - r.width : x, window.innerWidth - r.width - 8));
        top = y + r.height > window.innerHeight - 8 ? Math.max(8, y - r.height - 8) : y;
    });

    $effect(() => closeOnOutside(() => [el], onclose));
</script>

<div
    use:portal
    use:dialogFocus use:menuKeys
    bind:this={el}
    role="menu"
    tabindex="-1"
    aria-label={label}
    class="sb-menu fixed z-[9999] max-h-[calc(100vh-16px)] overflow-y-auto p-1.5 border backdrop-blur-xl shadow-xl shadow-black/10
           bg-(--mn-bg) border-(--mn-bd) text-(--mn-tx) {classes}"
    style="left: {left || x}px; top: {top || y}px;"
    transition:scale={{ duration: motion(120), start: 0.97 }}
>
    {@render children()}
</div>

<style>
    /* Rangées et tuiles des menus de zone (bibliothèque, ouvrir, playlists) */
    .sb-menu :global(.mn-ligne) {
        width: 100%;
        display: flex;
        align-items: center;
        gap: 0.625rem;
        padding: 0.5rem;
        border-radius: 0.75rem;
        text-align: left;
        cursor: pointer;
        transition: background-color 0.1s;
    }
    .sb-menu :global(.mn-ligne:hover:not(:disabled)),
    .sb-menu :global(.mn-ligne:focus-visible) {
        background: var(--mn-hover);
        outline: none;
    }
    .sb-menu :global(.mn-tuile) {
        width: 1.75rem;
        height: 1.75rem;
        border-radius: 0.5rem;
        flex-shrink: 0;
        display: flex;
        align-items: center;
        justify-content: center;
        border-width: 1px;
    }
    .sb-menu :global(.mn-neutre) {
        background: var(--mn-hover);
        border-color: var(--mn-bd);
        color: var(--mn-mu);
    }
</style>
