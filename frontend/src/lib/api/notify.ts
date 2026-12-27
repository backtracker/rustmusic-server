// Écritures « silencieuses » (enregistrer, supprimer, épingler…) : l'interface
// n'a rien à en faire si tout va bien, mais un échec ne doit pas passer
// inaperçu. `sendOrToast` envoie, et montre l'erreur dans une notification.

import { get } from "svelte/store";

import { t } from "#lib/i18n/i18n.ts";
import { isSignedIn } from "#lib/api/http.ts";
import { sendJson, type JsonOutcome } from "#lib/api/json.ts";
import { toasts } from "#lib/stores/ui/popin/toast/toast.store.ts";

/**
 * Le message d'un échec (erreur générale, sinon première erreur de validation) ; `null` si l'appel
 * a réussi. `fallback` : ce qui est dit d'un refus sans message.
 */
export function failureOf<T>(outcome: JsonOutcome<T>, fallback?: string): string | null {
    if (outcome.error !== null) return outcome.error;
    if (outcome.result.valid) return null;
    return Object.values(outcome.result.errors ?? {})[0] ?? fallback ?? get(t)("msg.operation_impossible");
}

/** Notification d'erreur pour un appel qui a échoué ; rend `true` si l'appel a réussi. */
export function toastFailure<T>(outcome: JsonOutcome<T>, title?: string): boolean {
    const message = failureOf(outcome);
    if (message === null) return true;
    const heading = title ?? get(t)("notify.error");
    // Plusieurs appels d'un même écran échouent ensemble (serveur coupé) : un seul avis.
    if (!get(toasts).some((x) => x.type === "error" && x.title === heading && x.message === message)) {
        toasts.push({ type: "error", title: heading, message });
    }
    return false;
}

/**
 * `sendJson` dont l'échec (serveur injoignable, refus, validation) s'affiche
 * en notification. Rend la même issue que `sendJson`, pour qui veut la suite.
 */
export async function sendOrToast<T>(
    url: string,
    method: "POST" | "PUT" | "DELETE",
    body?: unknown,
    title?: string,
): Promise<JsonOutcome<T>> {
    const outcome = await sendJson<T>(url, method, body);
    toastFailure(outcome, title);
    return outcome;
}

/**
 * Une liste à afficher : vide si l'appel échoue, mais l'échec est annoncé (sinon une panne
 * passe pour une bibliothèque vide). Avec `body`, la demande part en POST.
 */
export async function fetchList<T>(url: string, fetchFn: typeof fetch = fetch, body?: unknown): Promise<T[]> {
    return listOf(await sendJson<T[]>(url, body === undefined ? "GET" : "POST", body, fetchFn));
}

/** La liste d'un appel déjà fait : vide s'il a échoué, et l'échec est annoncé. */
export function listOf<T>(outcome: JsonOutcome<T[]>): T[] {
    if (isSignedIn()) toastFailure(outcome);
    return outcome.result?.data ?? [];
}
