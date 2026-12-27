<script lang="ts">
  // Last.fm (0.4) : le profil autorise RustMusic dans le navigateur ; ses écoutes y partent ensuite.
  // Clé d'API intégrée au serveur s'il en a une, sinon (ou au choix) celle de l'utilisateur.
  // Le serveur garde le compte par profil : /api/scrobble/lastfm/begin, finish, cancel.
  import Icon from "@iconify/svelte";
  import { onDestroy } from "svelte";
  import { t } from "#lib/i18n/i18n.ts";
  import { sendJson } from "#lib/api/json.ts";
  import { failureOf } from "#lib/api/notify.ts";
  import { activeProfil } from "#lib/stores/profil/profil.store.ts";
  import { toasts } from "#lib/stores/ui/popin/toast/toast.store.ts";
  import type { ScrobbleState, ScrobbleStatus } from "#lib/types/response/online.ts";
  import OptionGroup from "#lib/components/ui/input/OptionGroup.svelte";
  import OptionBlock from "#lib/components/ui/input/OptionBlock.svelte";
  import FormInput from "#lib/components/ui/input/FormInput.svelte";
  import GhostButton from "#lib/components/ui/button/GhostButton.svelte";
  import ScrobbleAccount from "#lib/components/settings/ScrobbleAccount.svelte";

  let status = $state<ScrobbleStatus | null>(null);
  let integree = $state(true);
  let propre = $state(false);
  let cle = $state("");
  let secret = $state("");
  let busy = $state(false);
  let attente = $state<string | null>(null); // page d'autorisation ouverte
  let erreur = $state<string | null>(null);
  let sondage: ReturnType<typeof setInterval> | null = null;
  // Sans clé intégrée, la clé personnelle est obligatoire.
  const avecCle = $derived(propre || !integree);
  const pret = $derived(!avecCle || (cle.trim() !== "" && secret.trim() !== ""));

  async function load() {
    const { result } = await sendJson<ScrobbleState>("/api/scrobble");
    status = result?.data?.lastfm ?? null;
    integree = result?.data?.lastfm_builtin_key ?? false;
  }
  // Changer de profil : son propre compte
  $effect(() => {
    void $activeProfil;
    void load();
  });

  function arreter() {
    if (sondage) clearInterval(sondage);
    sondage = null;
    attente = null;
  }
  let quitte = false;
  onDestroy(() => {
    quitte = true;
    if (attente) void sendJson("/api/scrobble/lastfm/cancel", "POST");
    arreter();
  });

  async function connect() {
    if (!pret) return;
    busy = true;
    erreur = null;
    // L'onglet est ouvert tout de suite, dans le geste : sinon le navigateur le bloque.
    const onglet = window.open("about:blank", "_blank");
    const outcome = await sendJson<string>("/api/scrobble/lastfm/begin", "POST", avecCle ? { api_key: cle.trim(), api_secret: secret.trim() } : {});
    busy = false;
    const adresse = outcome.result?.valid ? outcome.result.data : null;
    // Page quittée avant la réponse : personne ne suivrait l'autorisation.
    if (!adresse || quitte) {
      onglet?.close();
      if (adresse) void sendJson("/api/scrobble/lastfm/cancel", "POST");
      else erreur = failureOf(outcome) ?? $t("lastfm.error_unreachable");
      return;
    }
    attente = adresse;
    if (onglet) onglet.location.href = adresse;
    else window.open(adresse, "_blank", "noopener");
    // L'utilisateur autorise dans son navigateur : on demande toutes les 3 s, 10 min au plus.
    const debut = Date.now();
    const suivi = setInterval(async () => {
      if (Date.now() - debut > 10 * 60_000) {
        arreter();
        void sendJson("/api/scrobble/lastfm/cancel", "POST");
        erreur = $t("lastfm.error_expired");
        return;
      }
      const fini = await sendJson<string | null>("/api/scrobble/lastfm/finish", "POST");
      // Annulé, ou déjà conclu par la demande d'avant, pendant celle-ci.
      if (sondage !== suivi) return;
      const echec = failureOf(fini, $t("lastfm.error_expired"));
      if (echec) {
        arreter();
        erreur = echec;
        return;
      }
      const user = fini.result?.data;
      if (!user) return;
      arreter();
      cle = secret = "";
      propre = false;
      await load();
      toasts.push({ type: "success", title: "Last.fm", message: $t("scrobble.connected_as").replace("{user}", user) });
    }, 3000);
    sondage = suivi;
  }

  function annuler() {
    arreter();
    void sendJson("/api/scrobble/lastfm/cancel", "POST");
  }

  const lien = "font-semibold text-(--rg-gtx) hover:underline underline-offset-2";
</script>

<OptionGroup foldKey="online-lastfm" title="Last.fm" hint={$t("lastfm.group_hint")}>
  {#if status}
    <ScrobbleAccount bind:status service="lastfm" icon="simple-icons:lastdotfm" iconSize={20}
                     tint="bg-red-500/12 border-red-500/30 text-red-600 dark:text-red-300"
                     profileUrl="https://www.last.fm/user/{encodeURIComponent(status.user_name)}"
                     keptText={$t("lastfm.disconnect_kept")} nowPlayingDesc={$t("lastfm.now_playing_desc")}
                     keywords="last.fm lastfm scrobble écoutes historique compte" />

  {:else if attente}
    <!-- En attente de l'autorisation dans le navigateur. -->
    <OptionBlock keywords="last.fm lastfm autoriser" class="flex items-center gap-3.5 px-5 py-4">
      <Icon icon="material-symbols:progress-activity" width="22" class="shrink-0 animate-spin text-(--rg-gtx)" />
      <div class="flex-1 min-w-0">
        <p class="text-[15px] font-semibold text-(--rg-tx)">{$t("lastfm.waiting_title")}</p>
        <p class="mt-0.5 text-[12.5px] text-(--rg-mu) text-pretty">{$t("lastfm.waiting_desc")}</p>
      </div>
      <GhostButton icon="material-symbols:open-in-new-rounded" label={$t("lastfm.reopen")} onclick={() => attente && window.open(attente, "_blank", "noopener")} />
      <GhostButton label={$t("common.cancel")} onclick={annuler} />
    </OptionBlock>

  {:else}
    <OptionBlock keywords="last.fm lastfm scrobble écoutes historique compte clé api" class="flex flex-col gap-3 px-5 py-4">
      <div>
        <p class="text-[15px] font-semibold text-(--rg-tx)">{$t("lastfm.connect_title")}</p>
        <p class="mt-0.75 text-[13px] text-(--rg-mu) text-pretty">{$t("lastfm.connect_desc")}</p>
      </div>

      {#if avecCle}
        <!-- Clé personnelle : obligatoire sans clé intégrée, sinon au choix. -->
        <div class="rounded-xl border border-(--rg-bd) bg-(--rg-s2)/50 px-4 py-3 flex flex-col gap-2.5">
          {#if !integree}<p class="text-[13px] font-medium text-(--rg-tx2) text-pretty">{$t("lastfm.no_builtin")}</p>{/if}
          <ol class="list-decimal pl-5 text-[13px] text-(--rg-mu) space-y-1 marker:text-(--rg-mu2)">
            <li>
              <a href="https://www.last.fm/api/account/create" target="_blank" rel="noreferrer" class={lien}>{$t("lastfm.step_create")}</a>
              {$t("lastfm.step_create_hint")}
            </li>
            <li>{$t("lastfm.step_paste")}</li>
            <li>{$t("lastfm.step_connect")}</li>
          </ol>
          <div class="flex flex-wrap gap-2.5">
            <div class="flex-1 min-w-52">
              <FormInput id="lfm_key" bind:value={cle} mono placeholder={$t("lastfm.api_key")} disabled={busy} invalid={!!erreur} oninput={() => (erreur = null)} />
            </div>
            <div class="flex-1 min-w-52">
              <FormInput id="lfm_secret" bind:value={secret} mono password placeholder={$t("lastfm.api_secret")} disabled={busy} invalid={!!erreur} oninput={() => (erreur = null)} onenter={connect} />
            </div>
          </div>
        </div>
      {/if}

      <div class="flex flex-wrap items-center gap-2.5">
        <GhostButton icon="material-symbols:link-rounded" label={$t("lastfm.connect")} busy={busy} disabled={!pret} onclick={connect} />
        {#if integree}
          <button type="button" class="text-[13px] {lien} cursor-pointer" onclick={() => { propre = !propre; erreur = null; }}>
            {propre ? $t("lastfm.use_builtin") : $t("lastfm.use_own_key")}
          </button>
        {/if}
      </div>
      {#if erreur}
        <p class="flex items-center gap-1.5 text-xs text-red-600 dark:text-red-400"><Icon icon="material-symbols:error-outline-rounded" width="15" />{erreur}</p>
      {/if}
    </OptionBlock>
  {/if}
</OptionGroup>
