import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { get } from "svelte/store";

const calls: string[] = [];
vi.mock("#lib/stores/player/player.store.ts", () => ({ player: { leave: async () => void calls.push(`leave avec le profil ${get(activeProfil)}`) } }));
vi.mock("#lib/api/http.ts", () => ({ apiFetch: async () => { calls.push("logout"); throw new TypeError("panne"); } }));

import { activeProfil } from "#lib/stores/profil/profil.store.ts";
import { isProfilPage, logout, switchProfil } from "./ProfilAction";

describe("changement de profil", () => {
    beforeEach(() => {
        calls.length = 0;
        activeProfil.set(1);
        vi.stubGlobal("location", {
            pathname: "/account",
            reload: () => calls.push("reload"),
            assign: (url: string) => calls.push(url),
        });
    });
    afterEach(() => vi.unstubAllGlobals());

    it("la file est enregistrée pour le profil quitté, puis la page est rechargée", async () => {
        await switchProfil(2);
        expect(get(activeProfil)).toBe(2);
        expect(calls).toEqual(["leave avec le profil 1", "reload"]);
    });

    it("depuis la bibliothèque du profil quitté, retour à l'accueil", async () => {
        location.pathname = "/library/12/albums";
        await switchProfil(null);
        expect(calls.at(-1)).toBe("/account");
    });

    it("pages propres à un profil", () => {
        expect(isProfilPage("/playlist/smart/4")).toBe(true);
        expect(isProfilPage("/podcasts/7")).toBe(true);
        expect(isProfilPage("/playlist/liked")).toBe(false);
        expect(isProfilPage("/podcasts/downloads")).toBe(false);
    });

    it("déconnexion : la musique s'arrête, puis la page de connexion même si le serveur se tait", async () => {
        await logout();
        expect(calls).toEqual(["leave avec le profil 1", "logout", "/auth/login"]);
    });
});
