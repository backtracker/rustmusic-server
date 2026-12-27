<script lang="ts">
  // Le corps commun des popins « Nouvelle playlist » et « Modifier » (0.4) : l'aperçu tel qu'il
  // apparaîtra, le nom, la description, puis la couleur et l'icône.
  import Icon from "@iconify/svelte";
  import { t } from "#lib/i18n/i18n.ts";
  import { PLAYLIST_COLORS, PLAYLIST_ICONS } from "../playlistConfig";
  import PlaylistLook from "./PlaylistLook.svelte";

  let {
    name = $bindable(""),
    description = $bindable(""),
    colorIndex = $bindable(0),
    iconIndex = $bindable(0),
    apercuNom,
    apercuSous,
    namePlaceholder,
    error = "",
    disabled = false,
    onsubmit,
  }: {
    name?: string;
    description?: string;
    colorIndex?: number;
    iconIndex?: number;
    /** Nom affiché tant que le champ est vide. */
    apercuNom: string;
    /** Taille et nature, sous le nom. */
    apercuSous: string;
    namePlaceholder: string;
    /** Message déjà traduit. */
    error?: string;
    disabled?: boolean;
    /** Entrée dans le champ du nom. */
    onsubmit: () => void;
  } = $props();

  const color = $derived(PLAYLIST_COLORS[colorIndex]);
  const icon = $derived(PLAYLIST_ICONS[iconIndex]);

  const champ = "w-full px-4 rounded-xl text-sm outline-none transition-colors disabled:opacity-60 bg-(--rg-champ) text-(--rg-tx) placeholder:text-(--rg-ph) border";
  const bordNormal = "border-(--rg-bd) hover:border-(--rg-bd2) rg-field";
  const etiquette = "text-[11px] font-bold uppercase tracking-[0.1em] text-(--rg-mu)";
</script>

<div class="space-y-6">
  <!-- La playlist telle qu'elle apparaîtra -->
  <div class="flex items-center gap-4 p-3.5 rounded-2xl border transition-colors"
       style="border-color: color-mix(in oklab, {color} 30%, transparent); background: linear-gradient(135deg, color-mix(in oklab, {color} 12%, transparent), transparent);">
    <span class="w-12 h-12 shrink-0 rounded-xl flex items-center justify-center transition-colors"
          style="background: color-mix(in oklab, {color} 16%, transparent); border: 1px solid color-mix(in oklab, {color} 30%, transparent); color: {color};">
      <Icon icon={icon.id} width="24" />
    </span>
    <div class="min-w-0">
      <p class="text-[15px] font-bold truncate text-(--rg-tx)">{name.trim() || apercuNom}</p>
      <p class="mt-0.5 text-xs text-(--rg-mu)">{apercuSous}</p>
    </div>
  </div>

  <div class="flex flex-col gap-2">
    <label for="pl_name" class={etiquette}>{$t("forms.name")} <span class="text-red-500">*</span></label>
    <!-- svelte-ignore a11y_autofocus -->
    <input id="pl_name" type="text" autocomplete="off" autofocus bind:value={name} placeholder={namePlaceholder} {disabled}
           onkeydown={(e) => { if (e.key === "Enter") onsubmit(); }} class="{champ} h-11 {error ? 'border-red-500/60 focus:border-red-500' : bordNormal}" />
    {#if error}
      <p class="flex items-center gap-1.5 text-xs text-red-600 dark:text-red-400">
        <Icon icon="material-symbols:error-outline-rounded" width="15" class="shrink-0" />{error}
      </p>
    {/if}
  </div>

  <div class="flex flex-col gap-2">
    <label for="pl_desc" class={etiquette}>
      {$t("forms.description")} <span class="normal-case font-medium tracking-normal text-(--rg-mu2)">{$t("forms.optional")}</span>
    </label>
    <textarea id="pl_desc" rows="2" bind:value={description} placeholder={$t("forms.description_placeholder")} {disabled}
              class="{champ} {bordNormal} py-3 resize-none"></textarea>
  </div>

  <PlaylistLook bind:colorIndex bind:iconIndex />
</div>
