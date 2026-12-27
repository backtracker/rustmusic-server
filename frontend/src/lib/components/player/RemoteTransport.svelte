<script lang="ts">
    // Progression, commandes et volume d'une lecture à distance : la carte son du serveur
    // (/api/local) ou l'appareil du réseau (/api/network), aux mêmes routes.
    import Icon from "@iconify/svelte";

    import { t } from "#lib/i18n/i18n.ts";
    import PlayerProgressBar from "#lib/components/player/PlayerProgressBar.svelte";
    import { minutesSeconds } from "#lib/utils/audioChain.ts";

    type Props = {
        /** En secondes. */
        position: number;
        duration: number;
        playing: boolean;
        /** De 0 à `volumeMax` ; `null` : l'appareil ne donne pas le sien. */
        volume: number | null;
        volumeMax: number;
        /** Un direct n'a pas de position. */
        live?: boolean;
        command: (url: string, method?: "POST" | "PUT" | "DELETE", body?: unknown) => Promise<unknown>;
    };
    let { position, duration, playing, volume, volumeMax, live = false, command }: Props = $props();

    // Pendant qu'on déplace le curseur, sa valeur prime sur l'état relu (sinon il sauterait).
    let chosen = $state<number | null>(null);
    async function setVolume(value: number) {
        await command("/volume", "PUT", { volume: value });
        chosen = null;
    }

    const ib = "w-9 h-9 rounded-full flex items-center justify-center cursor-pointer transition-colors text-(--lc-ic-fort) hover:bg-(--lc-survol)";
</script>

{#if !live}
    <div class="flex items-center gap-2 font-mono text-[10.5px] tabular-nums text-(--lc-mu)">
        <span class="min-w-8 text-right">{minutesSeconds(position)}</span>
        <div class="flex-1 min-w-0">
            <PlayerProgressBar position={duration ? (position * 100) / duration : 0} disabled={!duration}
                               onseek={(p) => command("/seek", "PUT", { seconds: (p / 100) * duration })} />
        </div>
        <span class="min-w-8">{minutesSeconds(duration)}</span>
    </div>
{/if}

<div class="flex items-center justify-center gap-1.5">
    <button type="button" aria-label={$t("player.stop")} title={$t("player.stop")} class={ib} onclick={() => command("/stop")}><Icon icon="material-symbols-light:stop-outline-rounded" width="22" /></button>
    <button type="button" aria-label={$t("player.prev")} title={$t("player.prev")} class={ib} onclick={() => command("/previous")}><Icon icon="material-symbols-light:skip-previous-rounded" width="28" /></button>
    <button type="button" aria-label={$t("ui.lecture_pause")} class="lecteur-lecture w-11 h-11 rounded-full flex items-center justify-center cursor-pointer bg-(--lc-play) text-(--lc-play-tx) transition-transform hover:scale-105 active:scale-95"
            onclick={() => command("/toggle")}>
        <Icon icon={playing ? "material-symbols-light:pause-rounded" : "material-symbols-light:play-arrow-rounded"} width="28" />
    </button>
    <button type="button" aria-label={$t("player.next")} title={$t("player.next")} class={ib} onclick={() => command("/next")}><Icon icon="material-symbols-light:skip-next-rounded" width="28" /></button>
    {#if volume !== null}
        <input type="range" min="0" max={volumeMax} step={volumeMax / 100} value={chosen ?? volume} aria-label={$t("common.volume")} class="w-20 accent-(--lc-acc)"
               oninput={(e) => (chosen = Number(e.currentTarget.value))}
               onchange={(e) => setVolume(Number(e.currentTarget.value))} />
    {/if}
</div>
