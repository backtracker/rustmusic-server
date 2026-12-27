import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { apiFetch } from "#lib/api/http.ts";

const reply = (status: number) => new Response("{}", { status });
const assign = vi.fn();

/** Un serveur qui répond par adresse ; les appels sont retenus. */
function server(answers: Record<string, () => Response>) {
    const calls: string[] = [];
    vi.stubGlobal("fetch", async (input: string) => {
        calls.push(input);
        return answers[input]();
    });
    return calls;
}

beforeEach(() => {
    assign.mockClear();
    vi.stubGlobal("document", { cookie: "" });
    vi.stubGlobal("window", { location: { assign } });
});
afterEach(() => vi.unstubAllGlobals());

describe("session perdue", () => {
    it("jamais ouverte dans cette page : la garde des pages s'en charge", async () => {
        server({ "/api/x": () => reply(401), "/api/auth/refresh": () => reply(401) });
        expect((await apiFetch("/api/x")).status).toBe(401);
        expect(assign).not.toHaveBeenCalled();
    });

    it("ouverte puis refusée : retour à la connexion", async () => {
        server({ "/api/account/me": () => reply(200), "/api/x": () => reply(401), "/api/auth/refresh": () => reply(401) });
        await apiFetch("/api/account/me");
        await apiFetch("/api/x");
        expect(assign).toHaveBeenCalledExactlyOnceWith("/auth/login");
    });

    it("serveur injoignable pendant le renouvellement : on reste sur la page", async () => {
        server({
            "/api/account/me": () => reply(200),
            "/api/x": () => reply(401),
            "/api/auth/refresh": () => {
                throw new TypeError("Failed to fetch");
            },
        });
        await apiFetch("/api/account/me");
        expect((await apiFetch("/api/x")).status).toBe(401);
        expect(assign).not.toHaveBeenCalled();
    });

    it("plusieurs requêtes expirées ensemble : un seul renouvellement", async () => {
        let renewed = false;
        const calls = server({
            "/api/x": () => reply(renewed ? 200 : 401),
            "/api/auth/refresh": () => {
                renewed = true;
                return reply(200);
            },
        });
        const all = await Promise.all([apiFetch("/api/x"), apiFetch("/api/x"), apiFetch("/api/x")]);
        expect(all.map((r) => r.status)).toEqual([200, 200, 200]);
        expect(calls.filter((c) => c === "/api/auth/refresh")).toHaveLength(1);
    });
});
