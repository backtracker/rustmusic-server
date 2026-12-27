import { get } from "svelte/store";

import { apiFetch } from "#lib/api/http.ts";
import { t } from "#lib/i18n/i18n.ts";
import type { HttpResponse } from "#lib/types/common/http-response.ts";
import type { BrowseData, BrowseEntryKind } from "#lib/types/request/install.ts";

/** L'icône de chaque entrée (dossier, disque, USB, réseau, CD). */
export const folderIcons: Record<BrowseEntryKind, string> = {
    dir: "lucide:folder",
    fixed: "lucide:hard-drive",
    removable: "lucide:usb",
    network: "lucide:network",
    cdrom: "lucide:disc",
};

/**
 * Le parcours des dossiers du serveur, sans son dessin : l'assistant d'installation et la
 * gestion d'une bibliothèque ont chacun le leur. `token` : le code d'installation, exigé par
 * `/api/install/browse` ; hors installation, la session suffit (`/api/admin/browse`).
 */
export class FolderBrowser {
    path = $state<string | null>(null);
    dirs = $state<BrowseData["dirs"]>([]);
    loading = $state(false);
    error = $state<string | null>(null);
    #parent = $state<string | null>(null);
    #turn = 0;

    /** Un dossier refusé cache la liste : « remonter » la fait revenir, même tout en haut. */
    readonly canGoUp = $derived(!this.loading && (this.#parent !== null || this.error !== null));

    constructor(private endpoint: string, private token = "") {
        void this.open(null);
    }

    up() {
        return this.open(this.error ? this.path : this.#parent);
    }

    /** `null` : la racine (les lecteurs sous Windows, / sous Unix). */
    async open(path: string | null) {
        // Un second clic pendant une lecture (un disque réseau qui se réveille) : la réponse
        // tardive du premier ne recouvre pas le dossier demandé ensuite.
        const turn = ++this.#turn;
        this.loading = true;
        this.error = null;

        try {
            const url = path ? `${this.endpoint}?path=${encodeURIComponent(path)}` : this.endpoint;
            const res = await apiFetch(url, { headers: this.token ? { "X-Install-Token": this.token } : {} });
            const result: HttpResponse<BrowseData> | null = res.ok ? await res.json() : null;
            if (turn !== this.#turn) return;

            if (!result?.valid || !result.data) {
                this.error = get(t)("server.install_browse_error");
                return;
            }

            this.path = result.data.path;
            this.#parent = result.data.parent;
            this.dirs = result.data.dirs;
        } catch {
            if (turn === this.#turn) this.error = get(t)("server.install_browse_offline");
        } finally {
            if (turn === this.#turn) this.loading = false;
        }
    }
}
