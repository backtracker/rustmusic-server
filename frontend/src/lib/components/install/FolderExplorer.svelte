<script lang="ts">
    import { t } from "#lib/i18n/i18n.ts";
    import Icon from "@iconify/svelte";
    import Button from "#lib/components/ui/button/Button.svelte";

    import { FolderBrowser, folderIcons } from "#lib/utils/folderBrowser.svelte.ts";

    // L'explorateur de la gestion d'une bibliothèque : `onadd` reçoit le dossier ouvert.
    let { onadd }: { onadd: (path: string) => void } = $props();

    const folders = new FolderBrowser("/api/admin/browse");
</script>


<div
    class="flex flex-col
           rounded-xl overflow-hidden
           border
           border-neutral-200 dark:border-neutral-700
           bg-neutral-50 dark:bg-neutral-800/80"
>

    <!-- Barre de chemin -->
    <div
        class="flex items-center gap-2
               px-3 py-2
               border-b
               border-neutral-200/80 dark:border-neutral-700/80
               bg-white/60 dark:bg-neutral-900/40"
    >

        <Button
            icon="lucide:arrow-up"
            variant="ghost"
            size="sm"
            aria-label={$t("common.parent_folder")}
            disabled={!folders.canGoUp}
            onclick={() => folders.up()}
            class="shrink-0"
        />

        <p
            class="flex-1 min-w-0 truncate
                   text-xs font-medium
                   text-neutral-600 dark:text-neutral-300"
        >
            {folders.path ?? $t("msg.ordinateur")}
        </p>

        {#if folders.loading}
            <Icon
                icon="lucide:loader-circle"
                width={14}
                class="shrink-0 animate-spin text-emerald-500"
            />
        {/if}

    </div>


    <!-- Liste des sous-dossiers -->
    <div class="h-44 overflow-y-auto scrollbar-app">

        {#if folders.error}

            <p class="flex items-center gap-1.5 px-3 py-3 text-xs text-red-500">
                <Icon icon="heroicons:exclamation-circle" class="w-3.5 h-3.5 shrink-0" />
                {folders.error}
            </p>

        {:else if folders.dirs.length === 0 && !folders.loading}

            <p class="px-3 py-3 text-xs text-neutral-400 dark:text-neutral-500">
                {$t("ui.aucun_sous_dossier")}
            </p>

        {:else}

            <ul class="p-1.5 flex flex-col gap-0.5">
                {#each folders.dirs as dir}
                    <li>
                        <button
                            type="button"
                            onclick={() => folders.open(dir.path)}
                            class="w-full flex items-center gap-2.5
                                   px-2.5 py-1.5 rounded-lg
                                   text-left text-[13px]
                                   cursor-pointer

                                   text-neutral-700 dark:text-neutral-200
                                   hover:bg-neutral-100 dark:hover:bg-white/8

                                   transition-colors duration-150"
                        >
                            <Icon
                                icon={folderIcons[dir.kind] ?? "lucide:folder"}
                                width={15}
                                class="shrink-0 text-emerald-500/70"
                            />

                            <span class="truncate">{dir.name}</span>

                            <Icon
                                icon="lucide:chevron-right"
                                width={13}
                                class="ml-auto shrink-0 text-neutral-300 dark:text-neutral-600"
                            />
                        </button>
                    </li>
                {/each}
            </ul>

        {/if}

    </div>


    <!-- Action -->
    <div
        class="flex items-center justify-end
               px-3 py-2
               border-t
               border-neutral-200/80 dark:border-neutral-700/80
               bg-white/60 dark:bg-neutral-900/40"
    >
        <Button
            label={$t("ui.ajouter_ce_dossier")}
            icon="lucide:folder-plus"
            variant="soft"
            size="sm"
            disabled={folders.path === null || folders.loading}
            onclick={() => folders.path && onadd(folders.path)}
        />
    </div>

</div>
