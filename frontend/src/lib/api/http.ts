// Client HTTP de l'API (Karbon côté serveur).
//
// Ce que chaque appel doit faire, centralisées ici :
// - CSRF : Karbon pose un cookie `csrf_token` (lisible) sur les GET et exige
//   sa copie dans l'en-tête `X-CSRF-Token` sur les POST/PUT/PATCH/DELETE ;
// - profil : le profil d'écoute actif part dans l'en-tête `X-Profil-Id` ;
// - session : l'access token (cookie HttpOnly) dure 15 minutes. Une réponse
//   401 déclenche un renouvellement (POST /api/auth/refresh, cookie de
//   refresh) puis la requête est rejouée une fois.

import { get } from "svelte/store";
import { activeProfil } from "#lib/stores/profil/profil.store.ts";
import { readLocal, writeLocal } from "#lib/utils/storage.ts";

const SAFE_METHODS = ["GET", "HEAD", "OPTIONS"];

// Routes où un 401 est une réponse, pas une session expirée à renouveler.
const NO_REFRESH = [
    "/api/auth/login",
    "/api/auth/refresh",
    "/api/auth/logout",
    "/api/auth/password/",
    "/api/install/",
];

function csrfToken(): string {
    const match = document.cookie.match(/(?:^|;\s*)csrf_token=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : "";
}

function withCsrf(init: RequestInit): RequestInit {
    const method = (init.method ?? "GET").toUpperCase();
    const headers = new Headers(init.headers);

    // Le profil d'écoute actif de cet appareil (bibliothèques, playlists…)
    const profil = get(activeProfil);
    if (profil !== null && !headers.has("X-Profil-Id")) {
        headers.set("X-Profil-Id", String(profil));
    }

    if (!SAFE_METHODS.includes(method)) {
        const token = csrfToken();
        if (token) {
            headers.set("X-CSRF-Token", token);
        }
    }

    return { ...init, headers };
}

// Un seul renouvellement à la fois : plusieurs requêtes qui expirent ensemble
// attendent le même. Le refresh token tourne à chaque usage, deux
// renouvellements simultanés s'invalideraient l'un l'autre.
type Renewal = "renewed" | "refused" | "unreachable";
let refreshing: Promise<Renewal> | null = null;

// Les onglets partagent les mêmes cookies : l'heure du dernier renouvellement leur est commune.
const RENEWED_KEY = "rustmusic.session_renewed";

async function askRenewal(fetchFn: typeof fetch): Promise<Renewal> {
    const res = await fetchFn("/api/auth/refresh", withCsrf({ method: "POST" })).catch(() => null);
    if (!res) return "unreachable";
    if (res.ok) writeLocal(RENEWED_KEY, String(Date.now()));
    return res.ok ? "renewed" : res.status === 401 ? "refused" : "unreachable";
}

/** Un onglet à la fois (verrou du navigateur, en HTTPS) ; ceux qui attendaient profitent du premier. */
async function renewOnce(fetchFn: typeof fetch): Promise<Renewal> {
    if (typeof navigator === "undefined" || !navigator.locks) return askRenewal(fetchFn);
    const asked = Date.now();
    return navigator.locks.request("rustmusic.session", () =>
        Number(readLocal(RENEWED_KEY, "0")) >= asked ? "renewed" : askRenewal(fetchFn),
    );
}

function renew(fetchFn: typeof fetch): Promise<Renewal> {
    refreshing ??= renewOnce(fetchFn).finally(() => {
        refreshing = null;
    });
    return refreshing;
}

/** Renouvelle la session ; rend vrai si le serveur l'a acceptée. */
export async function renewSession(): Promise<boolean> {
    return (await renew(fetch)) === "renewed";
}

// Un compte a été ouvert dans cette page (GET /api/account/me a répondu).
let signedIn = false;

/** Un compte est ouvert : un échec se raconte à l'écran. Sinon, la page de connexion arrive. */
export const isSignedIn = () => signedIn;

/** La session ne vaut plus rien (expirée, révoquée d'un autre appareil) : retour à la connexion. */
function sessionLost() {
    if (!signedIn) return;
    signedIn = false;
    window.location.assign("/auth/login");
}

/**
 * `fetch` vers l'API : en-tête CSRF ajouté, session renouvelée sur un 401.
 * Dans un `load`, passer le `fetch` de SvelteKit en troisième argument.
 */
export async function apiFetch(
    input: string,
    init: RequestInit = {},
    fetchFn: typeof fetch = fetch,
): Promise<Response> {
    const res = await fetchFn(input, withCsrf(init));
    if (input === "/api/account/me" && res.ok) signedIn = true;

    if (res.status !== 401 || NO_REFRESH.some((prefix) => input.startsWith(prefix))) {
        return res;
    }

    const renewal = await renew(fetchFn);
    if (renewal === "renewed") return fetchFn(input, withCsrf(init));
    if (renewal === "refused") sessionLost();
    return res;
}
