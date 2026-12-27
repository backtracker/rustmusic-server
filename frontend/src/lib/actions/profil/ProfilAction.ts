// Quitter un profil ou le compte. Le lecteur se tait d'abord et enregistre sa file : elle est à ce
// profil. La page est ensuite rechargée, comme pour un changement de langue : file, favoris, mixes
// et réglages gardés en mémoire sont tous ceux du profil quitté.

import { apiFetch } from "#lib/api/http.ts";
import { player } from "#lib/stores/player/player.store.ts";
import { activeProfil } from "#lib/stores/profil/profil.store.ts";

/** Page propre à un profil (sa bibliothèque, sa playlist, son podcast) : l'autre ne la trouverait pas. */
export const isProfilPage = (pathname: string) => /^\/(library|playlist|podcasts)\/(smart\/)?\d/.test(pathname);

/** `null` : le premier profil du compte. */
export async function switchProfil(id: number | null) {
    await player.leave();
    activeProfil.set(id);
    if (isProfilPage(location.pathname)) location.assign("/account");
    else location.reload();
}

export async function logout() {
    await player.leave();
    try {
        // Le serveur révoque la session et efface le cookie ; même s'il ne répond pas,
        // on renvoie au login (la garde de l'application tranchera)
        await apiFetch("/api/auth/logout", { method: "POST" });
    } catch {
        // ignoré : la redirection suffit
    }
    location.assign("/auth/login");
}
