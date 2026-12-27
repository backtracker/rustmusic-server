<script lang="ts">
    // Menu « … » des playlists, comme celui de la 0.5 (PlaylistZoneMenu) : toutes les
    // playlists, organiser la barre, les raccourcis à interrupteur, réglages d'affichage.
    import Icon from "@iconify/svelte";

    import { t } from "#lib/i18n/i18n.ts";
    import { shellSettings } from "#lib/stores/ui/shellSettings.store.ts";
    import { settingsStore } from "#lib/stores/settings/settings.store.ts";
    import SidebarMenuShell from "./SidebarMenuShell.svelte";

    let {
        x,
        y,
        organizeDisabled = false,
        onnavigate,
        onorganize,
        onclose,
    }: {
        x: number;
        y: number;
        organizeDisabled?: boolean;
        onnavigate: (path: string) => void;
        onorganize: () => void;
        onclose: () => void;
    } = $props();

    function go(path: string) {
        onclose();
        onnavigate(path);
    }

    // « Titres likés » suit le cœur des favoris (réglage), comme dans la 0.5.
    const raccourcis = $derived([
        {
            key: "show_liked_in_playlists" as const,
            label: $t("playlist_page.liked_title"),
            icon: "mynaui:heart-solid",
            tuile: "from-rose-500/15 to-pink-500/25 border-rose-500/20 text-rose-400",
            actif: $shellSettings.show_liked_in_playlists,
        },
        {
            key: "show_recent_in_playlists" as const,
            label: $t("home.recently_played"),
            icon: "mynaui:clock-8",
            tuile: "from-sky-500/15 to-cyan-500/25 border-sky-500/20 text-sky-400",
            actif: $shellSettings.show_recent_in_playlists,
        },
    ].filter((r) => r.key !== "show_liked_in_playlists" || $settingsStore.show_favorites !== "false"));
</script>

<SidebarMenuShell {x} {y} alignRight label={$t("playlist.options")} class="w-66 rounded-2xl dark:shadow-2xl dark:shadow-black/50" {onclose}>
    <button type="button" role="menuitem" class="mn-ligne" onclick={() => go("/playlists")}>
        <span class="mn-tuile bg-emerald-500/12 border-emerald-500/25 text-emerald-600 dark:text-emerald-400">
            <Icon icon="material-symbols:queue-music-rounded" width="15" />
        </span>
        <span class="flex-1 text-[13px] font-semibold">{$t("playlists_view.all")}</span>
        <Icon icon="lucide:chevron-right" width="13" class="shrink-0 text-(--mn-mu)" />
    </button>
    <button
        type="button"
        role="menuitem"
        class="mn-ligne disabled:opacity-45 disabled:cursor-default!"
        disabled={organizeDisabled}
        onclick={() => {
            onclose();
            onorganize();
        }}
    >
        <span class="mn-tuile mn-neutre"><Icon icon="material-symbols:swap-vert-rounded" width="15" /></span>
        <span class="flex-1 text-[13px]">{$t("sidebar.organize_menu")}</span>
    </button>

    <div class="h-px mx-2 my-1.5 bg-(--mn-sep)" role="separator"></div>

    <p class="px-2.5 pt-1.5 pb-2 text-[10px] font-semibold uppercase tracking-widest text-(--mn-mu)">{$t("playlist.builtin")}</p>
    {#each raccourcis as r (r.key)}
        <button type="button" role="menuitemcheckbox" aria-checked={r.actif} class="mn-ligne" onclick={() => shellSettings.toggle(r.key)}>
            <span class="mn-tuile bg-linear-to-br transition-opacity {r.tuile}" class:opacity-40={!r.actif}>
                <Icon icon={r.icon} width="14" />
            </span>
            <span class="flex-1 min-w-0 text-[13px] truncate" class:text-(--mn-mu)={!r.actif}>{r.label}</span>
            <span class="w-8 h-4.5 rounded-full shrink-0 relative transition-colors {r.actif ? 'bg-emerald-500' : 'bg-neutral-300 dark:bg-neutral-700'}">
                <span class="absolute top-0.5 left-0.5 w-3.5 h-3.5 rounded-full bg-white shadow-sm transition-transform" class:translate-x-3.5={r.actif}></span>
            </span>
        </button>
    {/each}

    <div class="h-px mx-2 my-1.5 bg-(--mn-sep)" role="separator"></div>

    <button type="button" role="menuitem" class="mn-ligne" onclick={() => go("/account/settings/appearance")}>
        <span class="mn-tuile mn-neutre"><Icon icon="lucide:sliders-horizontal" width="13" /></span>
        <span class="flex-1 text-[13px]">{$t("playlist.display_settings")}</span>
        <Icon icon="lucide:chevron-right" width="13" class="shrink-0 text-(--mn-mu)" />
    </button>
</SidebarMenuShell>
