<script lang="ts">
    // Menus « … » de la bibliothèque et de « Fichier · Dossier », comme ceux de la 0.5
    // (LibraryZoneMenu, OpenZoneMenu) : emplacement des onglets en trois schémas, puis
    // « Modifier les tuiles » ou les onglets à interrupteur, et les raccourcis de la zone.
    import Icon from "@iconify/svelte";

    import { t } from "#lib/i18n/i18n.ts";
    import { ONGLETS_CHOISISSABLES, type PlacementOnglets } from "#lib/config/libraryLayout.ts";
    import type { LibraryTabKey } from "#lib/config/libraryTabs.ts";
    import SidebarMenuShell from "./SidebarMenuShell.svelte";

    type Raccourci = { icon: string; label: string; path: string };

    let {
        zone,
        x,
        y,
        placement,
        tabs,
        collapsed,
        shortcuts,
        onplacement,
        ontoggletab,
        onedittiles,
        onhideopen,
        oncollapse,
        onnavigate,
        onclose,
    }: {
        zone: "library" | "open";
        x: number;
        y: number;
        placement: PlacementOnglets;
        tabs: LibraryTabKey[];
        collapsed: boolean;
        /** Entrées vers une page (gérer, statistiques, audit…), avant « Réglages d'affichage ». */
        shortcuts: Raccourci[];
        onplacement: (p: PlacementOnglets) => void;
        ontoggletab: (k: LibraryTabKey) => void;
        onedittiles: () => void;
        onhideopen: () => void;
        /** Bouton du haut masqué : « Replier la barre latérale » passe ici (#89). */
        oncollapse?: () => void;
        onnavigate: (path: string) => void;
        onclose: () => void;
    } = $props();

    function go(path: string) {
        onclose();
        onnavigate(path);
    }

    // Schéma de chaque emplacement : barre latérale (colonne) et / ou haut (bande).
    const PLACEMENTS: { valeur: PlacementOnglets; labelKey: string; cote: boolean; haut: boolean }[] = [
        { valeur: "sidebar", labelKey: "settings.library_tabs_sidebar", cote: true, haut: false },
        { valeur: "top", labelKey: "settings.library_tabs_top", cote: false, haut: true },
        { valeur: "both", labelKey: "settings.library_tabs_both", cote: true, haut: true },
    ];
    const dansLaBarre = $derived(placement !== "top" && !collapsed);
</script>

<SidebarMenuShell {x} {y} alignRight label={zone === "open" ? $t("nav.open") : $t("sidebar.library_options")} class="w-66 rounded-2xl dark:shadow-2xl dark:shadow-black/50" {onclose}>
    <p class="px-2.5 pt-1.5 pb-2 text-[10px] font-semibold uppercase tracking-widest text-(--mn-mu)">{$t("settings.library_tabs")}</p>
    <div class="flex gap-1 px-1 pb-1">
        {#each PLACEMENTS as p (p.valeur)}
            {@const actif = placement === p.valeur}
            <button type="button" role="menuitemradio" aria-checked={actif} title={$t(p.labelKey)} onclick={() => onplacement(p.valeur)}
                    class="flex-1 flex flex-col items-center gap-1 py-1.5 rounded-lg cursor-pointer border transition-colors
                           {actif ? 'bg-emerald-500/10 border-emerald-500/30' : 'border-transparent hover:bg-(--mn-hover)'}">
                <span class="w-9 h-6 rounded flex gap-0.5 p-0.5 bg-(--mn-hover)">
                    <span class="w-1/4 h-full rounded-[2px] {p.cote ? 'bg-emerald-500/70' : 'bg-neutral-300 dark:bg-white/10'}"></span>
                    <span class="flex-1 flex flex-col gap-0.5">
                        <span class="h-1 rounded-[2px] {p.haut ? 'bg-emerald-500/70' : 'bg-neutral-300 dark:bg-white/10'}"></span>
                        <span class="flex-1 rounded-[2px] bg-neutral-200 dark:bg-white/4"></span>
                    </span>
                </span>
                <span class="text-[10px] leading-[14px] -my-0.5 {actif ? 'text-emerald-600 dark:text-emerald-400' : 'text-(--mn-mu)'}">{$t(p.labelKey)}</span>
            </button>
        {/each}
    </div>

    <div class="h-px mx-2 my-1.5 bg-(--mn-sep)" role="separator"></div>

    {#if dansLaBarre}
        <button type="button" role="menuitem" class="mn-ligne" onclick={() => { onclose(); onedittiles(); }}>
            <span class="mn-tuile mn-neutre"><Icon icon="material-symbols:apps-rounded" width="15" /></span>
            <span class="flex-1 min-w-0">
                <span class="block text-[13px]">{$t("sidebar.edit_tiles")}</span>
                <span class="block text-[11px] leading-snug text-(--mn-mu)">{$t("sidebar.edit_tiles_note")}</span>
            </span>
        </button>
    {:else}
        <p class="px-2.5 pt-1.5 pb-2 text-[10px] font-semibold uppercase tracking-widest text-(--mn-mu)">{$t("settings.library_tabs_shown")}</p>
        {#each ONGLETS_CHOISISSABLES as o (o.key)}
            {@const on = tabs.includes(o.key)}
            {@const dernier = on && tabs.length === 1}
            <button type="button" role="menuitemcheckbox" aria-checked={on} class="mn-ligne py-1.5! disabled:cursor-not-allowed!" disabled={dernier}
                    title={dernier ? $t("settings.library_tabs_last") : undefined} onclick={() => ontoggletab(o.key)}>
                <span class="mn-tuile mn-neutre transition-opacity" class:opacity-40={!on}><Icon icon={o.icon} width="13" /></span>
                <span class="flex-1 min-w-0 text-[13px] truncate" class:text-(--mn-mu)={!on}>{$t(o.labelKey)}</span>
                <span class="w-8 h-4.5 rounded-full shrink-0 relative transition-colors {on ? 'bg-emerald-500' : 'bg-neutral-300 dark:bg-neutral-700'}" class:opacity-50={dernier}>
                    <span class="absolute top-0.5 left-0.5 w-3.5 h-3.5 rounded-full bg-white shadow-sm transition-transform" class:translate-x-3.5={on}></span>
                </span>
            </button>
        {/each}
    {/if}

    {#if zone === "open"}
        <div class="h-px mx-2 my-1.5 bg-(--mn-sep)" role="separator"></div>
        <button type="button" role="menuitem" class="mn-ligne" onclick={() => { onclose(); onhideopen(); }}>
            <span class="mn-tuile mn-neutre"><Icon icon="lucide:eye-off" width="13" /></span>
            <span class="flex-1 text-[13px]">{$t("sidebar.hide_open_buttons")}</span>
        </button>
        <p class="px-2.5 pt-1 pb-2 text-[11px] leading-snug text-(--mn-mu)">{$t("sidebar.hide_open_buttons_note")}</p>
        <div class="h-px mx-2 mb-1.5 bg-(--mn-sep)" role="separator"></div>
    {:else}
        <div class="h-px mx-2 my-1.5 bg-(--mn-sep)" role="separator"></div>
    {/if}

    {#if oncollapse}
        <button type="button" role="menuitem" class="mn-ligne" onclick={() => { onclose(); oncollapse(); }}>
            <span class="mn-tuile mn-neutre"><Icon icon="material-symbols:left-panel-close-outline-rounded" width="15" /></span>
            <span class="flex-1 text-[13px]">{$t("sidebar.collapse_sidebar")}</span>
        </button>
    {/if}
    {#each shortcuts as s (s.path)}
        <button type="button" role="menuitem" class="mn-ligne" onclick={() => go(s.path)}>
            <span class="mn-tuile mn-neutre"><Icon icon={s.icon} width="14" /></span>
            <span class="flex-1 text-[13px]">{s.label}</span>
            <Icon icon="lucide:chevron-right" width="13" class="shrink-0 text-(--mn-mu)" />
        </button>
    {/each}
    <button type="button" role="menuitem" class="mn-ligne" onclick={() => go("/account/settings/appearance")}>
        <span class="mn-tuile mn-neutre"><Icon icon="lucide:sliders-horizontal" width="13" /></span>
        <span class="flex-1 text-[13px]">{$t("playlist.display_settings")}</span>
        <Icon icon="lucide:chevron-right" width="13" class="shrink-0 text-(--mn-mu)" />
    </button>
</SidebarMenuShell>
