<script lang="ts" module>
    import type { ProfilData } from "#lib/types/response/account.ts";

    export const avatarUrl = (profil: Pick<ProfilData, "id" | "avatar">) =>
        profil.avatar ? `/api/account/profils/${profil.id}/avatar?v=${encodeURIComponent(profil.avatar)}` : null;
</script>

<script lang="ts">
    // Contenu d'une pastille de profil : son image, sinon son icône, sinon l'initiale du nom.
    // La pastille (taille, fond) est à l'appelant, qui centre et coupe ce qui dépasse.
    import ProfilIcon from "#lib/components/profil/ProfilIcon.svelte";

    let { profil, alt = "", iconClass = "w-[58%] h-[58%]" }: { profil: ProfilData | null; alt?: string; iconClass?: string } = $props();
</script>

{#if profil && avatarUrl(profil)}
    <img src={avatarUrl(profil)} {alt} class="w-full h-full object-cover" draggable="false" />
{:else if profil?.icon}
    <ProfilIcon id={profil.icon} class={iconClass} trait={2} />
{:else}
    {profil?.name?.charAt(0)?.toUpperCase() ?? "?"}
{/if}
