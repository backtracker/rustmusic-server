<script lang="ts">
    import { t } from "#lib/i18n/i18n.ts";
    import Icon from "@iconify/svelte";
    import { onDestroy, onMount } from "svelte";

    import { sendJson } from "#lib/api/json.ts";
    import RemoteTransport from "#lib/components/player/RemoteTransport.svelte";
    import { fileLabel } from "#lib/utils/trackPath.ts";

    // Lecture sur l'appareil réseau choisi (UPnP/DLNA ou AirPlay) : état toutes les secondes.
    type Player = { device: { name: string; kind: string } | null; volume: number | null; radio: string | null; radio_title?: string | null; queue: string[]; index: number; playing: boolean; paused: boolean; position: number; duration: number };

    let player = $state<Player | null>(null);
    let error = $state<string | null>(null);
    let timer: ReturnType<typeof setInterval> | null = null;

    const name = fileLabel;

    async function refresh() {
        const { result } = await sendJson<{ player: Player }>("/api/network");
        // Une panne d'une seconde ne fait pas disparaître l'appareil
        if (result?.data) player = result.data.player;
    }

    async function command(url: string, method: "POST" | "PUT" | "DELETE" = "POST", body?: unknown) {
        const { result, error: e } = await sendJson<{ player: Player }>(`/api/network${url}`, method, body);
        error = e;
        if (result?.data) player = result.data.player;
    }

    onMount(() => {
        refresh();
        timer = setInterval(refresh, 1000);
    });
    onDestroy(() => timer && clearInterval(timer));
</script>

<div class="p-4 flex flex-col gap-3 min-h-0">
    {#if !player?.device}
        <p class="text-[13px] text-(--lc-mu)">{$t("ui.aucun_appareil_choisi_reglages_appareils")}</p>
    {:else}
        <p class="flex items-center gap-1.5 text-xs font-semibold text-(--lc-mu)">
            <Icon icon={player.device.kind === "airplay" ? "material-symbols-light:airplay-rounded" : "material-symbols-light:cast-rounded"} width="16" /> {player.device.name}
        </p>
        <p class="text-sm font-bold truncate">{player.radio ?? (player.queue[player.index] ? name(player.queue[player.index]) : $t("msg.rien_en_lecture"))}</p>
        {#if player.radio && player.radio_title}<p class="text-xs text-(--lc-acc) truncate">{player.radio_title}</p>{/if}
        <RemoteTransport position={player.position} duration={player.duration} playing={player.playing && !player.paused}
                         volume={player.volume} volumeMax={100} {command} />
        {#if error}<p class="text-xs text-red-500">{error}</p>{/if}
        <ul class="max-h-48 overflow-y-auto scrollbar-app -mx-2.5 text-[13px]">
            {#each player.queue as path, i (i)}
                <li>
                    <button type="button" class="w-full text-left truncate px-2.5 py-1.5 rounded-[10px] cursor-pointer {i === player.index ? 'bg-(--lc-acc)/12 text-(--lc-acc) font-semibold' : 'hover:bg-(--lc-survol)'}"
                            onclick={() => command(`/queue/${i}`)}>{name(path)}</button>
                </li>
            {/each}
        </ul>
    {/if}
</div>
