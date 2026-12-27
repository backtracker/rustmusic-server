<script lang="ts">
  // Couleur et icône d'une playlist, classique ou intelligente : les deux rangées de choix.
  import Icon from "@iconify/svelte";
  import { t } from "#lib/i18n/i18n.ts";
  import { PLAYLIST_COLORS, PLAYLIST_ICONS } from "../playlistConfig";

  let { colorIndex = $bindable(0), iconIndex = $bindable(0) }: { colorIndex?: number; iconIndex?: number } = $props();

  const etiquette = "text-[11px] font-bold uppercase tracking-[0.1em] text-(--rg-mu)";
</script>

<div class="grid grid-cols-[auto_1fr] items-center gap-x-5 gap-y-3.5">
  <span class={etiquette}>{$t("forms.color")}</span>
  <div class="flex flex-wrap gap-2">
    {#each PLAYLIST_COLORS as c, i (c)}
      <button type="button" aria-label={$t("forms.color_aria", { color: c })} aria-pressed={colorIndex === i}
              class="w-6 h-6 rounded-full cursor-pointer transition-transform hover:scale-110
                     {colorIndex === i ? 'ring-2 ring-offset-2 ring-(--rg-tx) ring-offset-(--rg-carte) scale-110' : ''}"
              style="background: {c}" onclick={() => (colorIndex = i)}></button>
    {/each}
  </div>
  <span class={etiquette}>{$t("forms.icon")}</span>
  <div class="flex flex-wrap gap-1">
    {#each PLAYLIST_ICONS as ic, i (ic.id)}
      <button type="button" title={$t(ic.cle)} aria-label={$t(ic.cle)} aria-pressed={iconIndex === i}
              class="w-9 h-9 flex items-center justify-center rounded-xl cursor-pointer transition-colors
                     {iconIndex === i ? 'text-white' : 'text-(--rg-mu) hover:bg-(--rg-hover) hover:text-(--rg-tx)'}"
              style={iconIndex === i ? `background: ${PLAYLIST_COLORS[colorIndex]}` : ""} onclick={() => (iconIndex = i)}>
        <Icon icon={ic.id} width="18" />
      </button>
    {/each}
  </div>
</div>
