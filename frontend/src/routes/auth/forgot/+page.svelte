<script lang="ts">
    import { t } from "#lib/i18n/i18n.ts";
    import Icon from "@iconify/svelte";
    import { goto } from "$app/navigation";

    import Input from "#lib/components/ui/input/Input.svelte";
    import Button from "#lib/components/ui/button/Button.svelte";
    import CardTitle from "#lib/components/install/CardTitle.svelte";
    import AuthCard from "#lib/components/auth/AuthCard.svelte";

    import { sendJson } from "#lib/api/json.ts";

    let email = $state("");
    let errors = $state<Record<string, string>>({});

    let submitting = $state(false);
    let serverError = $state<string | null>(null);

    // Le serveur répond pareil qu'un compte existe ou non : on affiche donc
    // toujours le même message une fois la demande envoyée.
    let sent = $state(false);

    async function handleSubmit(event: SubmitEvent) {
        event.preventDefault();

        errors = {};
        serverError = null;

        if (!email.trim()) {
            errors.email = $t("server.auth_email_required");
            return;
        }

        submitting = true;

        const { result, error } = await sendJson<boolean>("/api/auth/password/forgot", "POST", { email });
        submitting = false;

        if (!result) serverError = error;
        else if (!result.valid) errors = result.errors;
        else sent = true;
    }
</script>

<AuthCard>
    {#if sent}
        <CardTitle
            title={$t("ui.verifiez_votre_boite_mail")}
            description={$t("server.forgot_sent", { email: email.trim() })}
        />

        <Button label={$t("ui.retour_a_la_connexion")} icon="lucide:arrow-left" variant="ghost" onclick={() => goto("/auth/login")} />
    {:else}
        <form class="flex flex-col" onsubmit={handleSubmit} novalidate>

            <CardTitle
                title={$t("ui.mot_de_passe_oublie")}
                description={$t("ui.indiquez_l_adresse_email_de_votre_compte")}
            />

            <Input
                label={$t("ui.email")}
                name="email"
                type="email"
                icon="lucide:mail"
                autocomplete="email"
                required
                bind:value={email}
                error={errors.email}
            />

            {#if serverError}
                <p class="mt-4 flex items-center gap-1.5 text-xs text-red-500">
                    <Icon icon="heroicons:exclamation-circle" class="w-3.5 h-3.5 shrink-0" />
                    {serverError}
                </p>
            {/if}

            <Button
                type="submit"
                label={$t("ui.envoyer_le_lien")}
                icon="lucide:send"
                size="lg"
                block
                loading={submitting}
                class="mt-8"
            />

            <a
                href="/auth/login"
                class="mt-4 self-center text-xs font-medium
                       text-neutral-500 dark:text-neutral-400
                       hover:text-neutral-700 dark:hover:text-neutral-200"
            >
                {$t("ui.retour_a_la_connexion")}
            </a>
        </form>
    {/if}
</AuthCard>
