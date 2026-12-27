<script lang="ts" module>
    /** Une entrée du menu ; `null` trace un séparateur, `{ heading }` un intertitre (groupe d'options). */
    export type MenuItem = { heading: string } | {
        icon: string;
        label: string;
        action: () => void;
        /** Sous-titre discret (ce que fait l'entrée, ou où la retrouver). */
        hint?: string;
        danger?: boolean;
        /** Case cochée (afficher / masquer). */
        checked?: boolean;
        disabled?: boolean;
        /** Reste ouvert après le clic (options qu'on coche à la suite, comme dans la 0.4). */
        keepOpen?: boolean;
    } | null;
</script>

<script lang="ts">
    // Menu flottant de la barre latérale (« … », clic droit), comme les menus contextuels
    // de la 0.4 : porté au bout de <body>, recalé dans la fenêtre, fermé à côté ou sur Échap.
    import Icon from "@iconify/svelte";
    import SidebarMenuShell from "./SidebarMenuShell.svelte";


    let { x, y, items, title = null, onclose }: { x: number; y: number; items: MenuItem[]; title?: string | null; onclose: () => void } = $props();

    function run(item: Exclude<MenuItem, null | { heading: string }>) {
        if (item.disabled) return;
        if (!item.keepOpen) onclose();
        item.action();
    }
</script>

<SidebarMenuShell {x} {y} class="min-w-56 max-w-80 rounded-xl dark:shadow-black/40" {onclose}>
    {#if title}
        <p class="px-2.5 pt-1.5 pb-1.5 text-[10px] font-semibold uppercase tracking-widest text-(--mn-mu) truncate">{title}</p>
    {/if}
    {#each items as item, i (i)}
        {#if item === null}
            <div class="my-1 mx-1 h-px bg-(--mn-sep)" role="presentation"></div>
        {:else if "heading" in item}
            <p class="px-2.5 pt-1.5 pb-1 text-[10px] font-semibold uppercase tracking-widest text-(--mn-mu) truncate">{item.heading}</p>
        {:else}
            <button
                type="button"
                role={item.checked === undefined ? "menuitem" : "menuitemcheckbox"}
                aria-checked={item.checked}
                disabled={item.disabled}
                class="w-full flex items-center gap-2.5 px-2.5 py-2 rounded-lg text-left cursor-pointer transition-colors duration-100
                       disabled:opacity-45 disabled:cursor-default
                       {item.danger ? 'text-red-600 dark:text-red-400 hover:bg-red-500/10' : 'hover:bg-(--mn-hover)'}"
                onclick={() => run(item)}
            >
                <Icon icon={item.icon} width="17" class="shrink-0 {item.danger ? '' : 'text-(--mn-mu)'}" />
                <span class="flex-1 min-w-0">
                    <span class="block truncate text-[13px] font-medium">{item.label}</span>
                    {#if item.hint}<span class="block text-[11px] leading-snug text-(--mn-mu)">{item.hint}</span>{/if}
                </span>
                {#if item.checked !== undefined}
                    <Icon icon="material-symbols:check-rounded" width="17" class="shrink-0 text-emerald-600 dark:text-emerald-400 {item.checked ? '' : 'invisible'}" />
                {/if}
            </button>
        {/if}
    {/each}
</SidebarMenuShell>
