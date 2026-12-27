<script lang="ts">
    import { t, tc } from "#lib/i18n/i18n.ts";
    import { untrack } from "svelte";
    import Icon from "@iconify/svelte";

    import { FolderBrowser, folderIcons } from "#lib/utils/folderBrowser.svelte.ts";

    // Explorateur de dossiers de l'assistant : barre d'emplacement, liste, et le
    // bouton qui ajoute le dossier ouvert. La liste prend la hauteur disponible.
    let {
        onadd,
        token = "",
        endpoint = "/api/install/browse",
        labelledby = "install_folders_label",
        error = undefined,
    }: {
        // Appelé quand l'utilisateur ajoute le dossier ouvert
        onadd: (path: string) => void;
        // Code d'installation, exigé par /api/install/browse
        token?: string;
        // /api/admin/browse hors installation (administrateurs, session)
        endpoint?: string;
        labelledby?: string;
        error?: string;
    } = $props();

    // Lus une fois : l'étape se remonte si le code change.
    const folders = untrack(() => new FolderBrowser(endpoint, token));

    const count = $derived(
        folders.path === null
            ? $tc(folders.dirs.length, "server.install_place", "server.install_places", { count: folders.dirs.length })
            : $tc(folders.dirs.length, "server.install_folder", "server.install_folders", { count: folders.dirs.length }),
    );
</script>

<div
    role="group"
    aria-labelledby={labelledby}
    class="flex-1 min-h-0 flex flex-col overflow-hidden rounded-2xl border
           bg-neutral-50 dark:bg-[#060707]
           {error ? 'border-red-500/50' : 'border-neutral-200 dark:border-white/10'}"
>
    <!-- Emplacement ouvert -->
    <div class="flex items-center gap-2.5 py-1.5 short:py-1 pl-1.5 pr-4 border-b border-neutral-200 dark:border-white/8 bg-neutral-100/60 dark:bg-white/3">
        <button
            type="button"
            aria-label={$t("common.parent_folder")}
            disabled={!folders.canGoUp}
            onclick={() => folders.up()}
            class="size-10 shrink-0 rounded-xl flex items-center justify-center cursor-pointer transition-colors
                   text-neutral-500 hover:bg-neutral-200/70 dark:text-[#A3ACA7] dark:hover:bg-white/6
                   disabled:opacity-35 disabled:cursor-not-allowed disabled:hover:bg-transparent"
        >
            <Icon icon="lucide:arrow-up" width={16} />
        </button>

        <Icon icon={folders.path === null ? "lucide:monitor" : "lucide:folder-open"} width={17} class="shrink-0 text-green-600 dark:text-green-400" />

        <span class="flex-1 min-w-0 truncate text-sm font-semibold" title={folders.path ?? undefined}>
            {folders.path ?? $t("msg.ordinateur")}
        </span>

        {#if folders.loading}
            <Icon icon="lucide:loader-circle" width={15} class="shrink-0 animate-spin text-green-500" />
        {:else if !folders.error}
            <span class="shrink-0 text-xs text-neutral-500 dark:text-[#97A09B]">{count}</span>
        {/if}
    </div>

    <!-- Contenu -->
    <div class="flex-1 min-h-0 overflow-y-auto scrollbar-app">
        {#if folders.error}
            <p class="flex items-center gap-1.5 px-4 py-3 text-xs text-red-500 dark:text-red-400">
                <Icon icon="lucide:circle-alert" width={14} class="shrink-0" />
                {folders.error}
            </p>
        {:else if folders.dirs.length === 0 && !folders.loading}
            <p class="px-4 py-3 text-xs text-neutral-500 dark:text-[#97A09B]">{$t("ui.aucun_sous_dossier")}</p>
        {:else}
            <ul class="p-1 flex flex-col">
                {#each folders.dirs as dir (dir.path)}
                    <li>
                        <button
                            type="button"
                            onclick={() => folders.open(dir.path)}
                            class="w-full min-h-11 flex items-center gap-3 px-3 rounded-xl text-left text-sm font-medium cursor-pointer transition-colors
                                   text-neutral-800 hover:bg-neutral-200/60 dark:text-neutral-100 dark:hover:bg-white/5"
                        >
                            <Icon icon={folderIcons[dir.kind] ?? "lucide:folder"} width={18} class="shrink-0 text-green-600 dark:text-green-400" />
                            <span class="flex-1 min-w-0 truncate">{dir.name}</span>
                            <Icon icon="lucide:chevron-right" width={15} class="shrink-0 text-neutral-400 dark:text-[#8F9893]" />
                        </button>
                    </li>
                {/each}
            </ul>
        {/if}
    </div>

    <!-- Ajout du dossier ouvert -->
    <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 py-1.5 pr-1.5 pl-4 border-t border-neutral-200 dark:border-white/8 bg-neutral-100/60 dark:bg-black/25">
        <span class="text-xs text-neutral-500 dark:text-[#97A09B] short:hidden">{$t("server.install_browse_hint")}</span>
        <button
            type="button"
            disabled={folders.path === null || folders.loading}
            onclick={() => folders.path && onadd(folders.path)}
            class="h-11 short:h-9 ml-auto shrink-0 px-4 rounded-xl flex items-center gap-2 text-[13px] font-semibold cursor-pointer transition-colors border
                   border-green-500/35 bg-green-500/10 text-green-700 hover:bg-green-500/15 dark:text-green-400
                   disabled:cursor-not-allowed disabled:border-neutral-200 disabled:bg-transparent disabled:text-neutral-400
                   dark:disabled:border-white/10 dark:disabled:bg-white/3 dark:disabled:text-[#8F9893]"
        >
            <Icon icon="lucide:folder-plus" width={16} />
            {$t("ui.ajouter_ce_dossier")}
        </button>
    </div>
</div>
