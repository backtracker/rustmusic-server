<script lang="ts">
  // Un compte d'écoutes relié (ListenBrainz ou Last.fm) : nom, écoutes en attente, « En cours
  // d'écoute » et déconnexion. La connexion, propre à chaque service, reste dans sa page.
  import Icon from "@iconify/svelte";
  import { t, lang } from "#lib/i18n/i18n.ts";
  import { sendOrToast } from "#lib/api/notify.ts";
  import type { ScrobbleStatus } from "#lib/types/response/online.ts";
  import OptionItem from "#lib/components/ui/input/OptionItem.svelte";
  import OptionBlock from "#lib/components/ui/input/OptionBlock.svelte";
  import ToggleSwitch from "#lib/components/ui/input/ToggleSwitch.svelte";
  import GhostButton from "#lib/components/ui/button/GhostButton.svelte";

  let {
    status = $bindable(),
    service,
    icon,
    iconSize = 22,
    tint,
    profileUrl,
    keptText,
    nowPlayingDesc,
    keywords,
  }: {
    /** Remis à `null` une fois le compte retiré. */
    status: ScrobbleStatus | null;
    service: "listenbrainz" | "lastfm";
    icon: string;
    iconSize?: number;
    /** Classes de couleur de la pastille. */
    tint: string;
    profileUrl: string;
    /** Ce qui reste sur le service une fois le compte retiré. */
    keptText: string;
    nowPlayingDesc: string;
    keywords: string;
  } = $props();

  let confirming = $state(false);

  // Deux temps : le premier clic prévient (les écoutes en attente partent avec le compte).
  async function disconnect() {
    if (!confirming) {
      confirming = true;
      return;
    }
    confirming = false;
    const { result } = await sendOrToast(`/api/scrobble/${service}`, "DELETE");
    if (result?.valid) status = null;
  }

  async function toggleNowPlaying() {
    if (!status) return;
    const on = !status.now_playing;
    status = { ...status, now_playing: on };
    const { result } = await sendOrToast(`/api/scrobble/${service}/now-playing`, "PUT", { on });
    if (!result?.valid && status) status = { ...status, now_playing: !on };
  }
</script>

{#if status}
  <OptionBlock {keywords} class="flex items-center gap-3.5 px-5 py-4">
    <span class="w-10 h-10 shrink-0 rounded-xl flex items-center justify-center border {tint}">
      <Icon {icon} width={iconSize} />
    </span>
    <div class="flex-1 min-w-0">
      <p class="text-[15px] font-semibold truncate text-(--rg-tx)">
        {$t("scrobble.connected_as").replace("{user}", status.user_name)}
      </p>
      {#if confirming}
        <p class="mt-0.5 text-[12.5px] font-medium text-red-600 dark:text-red-400 text-pretty">
          {status.pending
            ? $t("scrobble.disconnect_pending").replace("{n}", status.pending.toLocaleString($lang))
            : keptText}
        </p>
      {:else}
        <p class="mt-0.5 text-[12.5px] text-(--rg-mu)">
          {status.pending
            ? $t("scrobble.pending").replace("{n}", status.pending.toLocaleString($lang))
            : $t("scrobble.up_to_date")}
          {#if status.own_key}· {$t("lastfm.own_key_used")}{/if}
          · <a href={profileUrl} target="_blank" rel="noreferrer"
               class="font-semibold text-(--rg-gtx) hover:underline underline-offset-2">{$t("scrobble.see_profile")}</a>
        </p>
      {/if}
    </div>
    {#if confirming}
      <GhostButton label={$t("common.cancel")} onclick={() => (confirming = false)} />
    {/if}
    <GhostButton icon="material-symbols:link-off-rounded" label={$t("scrobble.disconnect")} danger={confirming} onclick={disconnect} />
  </OptionBlock>
  <OptionItem title={$t("scrobble.now_playing")} desc={nowPlayingDesc} keywords="{service} en cours" onclick={toggleNowPlaying}>
    <ToggleSwitch checked={status.now_playing} label={$t("scrobble.now_playing")} onclick={toggleNowPlaying} />
  </OptionItem>
{/if}
