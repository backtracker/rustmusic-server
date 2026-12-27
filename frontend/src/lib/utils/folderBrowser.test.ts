import { afterEach, describe, expect, it, vi } from "vitest";

import { FolderBrowser } from "./folderBrowser.svelte";

const page = (path: string | null, parent: string | null) =>
    new Response(JSON.stringify({ valid: true, errors: {}, data: { path, parent, dirs: [] } }));
const idle = (folders: FolderBrowser) => vi.waitFor(() => expect(folders.loading).toBe(false));

afterEach(() => vi.unstubAllGlobals());

describe("FolderBrowser", () => {
    it("lecteur vide ouvert depuis la racine : « remonter » fait revenir la liste", async () => {
        vi.stubGlobal("fetch", async (url: string) => (url.includes("path=") ? new Response("{}", { status: 400 }) : page(null, null)));
        const folders = new FolderBrowser("/api/admin/browse");
        await idle(folders);
        expect(folders.canGoUp).toBe(false);

        await folders.open("D:\\");
        expect(folders.error).not.toBeNull();
        expect(folders.canGoUp).toBe(true);

        await folders.up();
        expect(folders.error).toBeNull();
        expect(folders.path).toBeNull();
    });

    it("la réponse tardive du premier dossier ne recouvre pas le second", async () => {
        const answers: Record<string, (r: Response) => void> = {};
        vi.stubGlobal("fetch", (url: string) => new Promise<Response>((resolve) => (answers[url] = resolve)));
        const folders = new FolderBrowser("/b");
        await vi.waitFor(() => expect(answers["/b"]).toBeDefined());
        answers["/b"](page(null, null));
        await idle(folders);

        void folders.open("lent");
        const second = folders.open("vite");
        await vi.waitFor(() => expect(answers["/b?path=vite"]).toBeDefined());
        answers["/b?path=vite"](page("vite", ""));
        await second;
        answers["/b?path=lent"](page("lent", ""));
        await new Promise((r) => setTimeout(r, 5));
        expect(folders.path).toBe("vite");
        expect(folders.loading).toBe(false);
    });
});
