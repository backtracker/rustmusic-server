import { readLocal, writeLocal } from "#lib/utils/storage.ts";

// Liens de soutien du projet (0.4) : section « Soutenir » d'À propos et message après une mise à jour.
export const SUPPORT_LINKS = {
    patreon: "https://patreon.com/larevuegeek",
    kofi: "https://ko-fi.com/larevuegeek",
    paypal: "https://paypal.me/larevuegeek",
    github: "https://github.com/larevuegeek/rustmusic-desktop",
} as const;

/** Section « Soutenir » du site, dans la langue de l'interface (objectif de dons et moyens de soutien). */
export function supportPageUrl(locale: string): string {
    const prefix = ["en", "es", "it", "de"].includes(locale) ? `/${locale}` : "";
    return `https://rustmusic.dev${prefix}/#support`;
}

// Message de soutien : une seule fois par nouvelle version, jamais à la première visite,
// et plus jamais si on l'a demandé. Retenu par navigateur.
const CLE_VERSION = "rm-support-version";
const CLE_JAMAIS = "rm-support-never";

/** À appeler une fois à l'arrivée : vrai si le message doit s'afficher pour cette version. */
export function isSupportMessageDue(version: string): boolean {
    if (readLocal(CLE_JAMAIS, null) === "1") return false;
    const precedente = readLocal(CLE_VERSION, null);
    // Première visite : on retient la version, sans rien demander.
    if (precedente === null) {
        writeLocal(CLE_VERSION, version);
        return false;
    }
    return precedente !== version;
}

/** Le message a été vu (soutien, plus tard) : il ne revient qu'à la prochaine version. */
export function markSupportMessageSeen(version: string) {
    writeLocal(CLE_VERSION, version);
}

export function disableSupportMessage(version: string) {
    writeLocal(CLE_JAMAIS, "1");
    writeLocal(CLE_VERSION, version);
}
