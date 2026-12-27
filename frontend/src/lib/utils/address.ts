// L'adresse de la page comme mémoire : vue, tri, filtres. Remplacée sur place, sans étape
// de plus dans « Précédent », sans remonter la page ni perdre le champ en cours de saisie.
import { goto } from "$app/navigation";

export const replaceAddress = (url: URL) => goto(url.pathname + url.search, { replace: true, reset: false });

/** Change un seul paramètre de `current` ; `null` ou vide le retire. */
export function setAddressParam(current: Pick<URL, "href">, key: string, value: string | null) {
    const url = new URL(current.href);
    if (value) url.searchParams.set(key, value);
    else url.searchParams.delete(key);
    return replaceAddress(url);
}
