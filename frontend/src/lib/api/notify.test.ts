import { get } from "svelte/store";
import { describe, expect, it } from "vitest";

import { failureOf, toastFailure } from "./notify";
import { toasts } from "#lib/stores/ui/popin/toast/toast.store.ts";

const down = { result: null, error: "Serveur injoignable" } as const;

describe("failureOf", () => {
    it("rien pour un succès, l'erreur générale, sinon la première erreur de champ", () => {
        expect(failureOf({ result: { valid: true, data: 1, errors: {} }, error: null })).toBeNull();
        expect(failureOf(down)).toBe("Serveur injoignable");
        expect(failureOf({ result: { valid: false, data: null, errors: { name: "Nom pris" } }, error: null })).toBe("Nom pris");
        expect(failureOf({ result: { valid: false, data: null, errors: {} }, error: null }, "Refusé")).toBe("Refusé");
    });
});

describe("toastFailure", () => {
    it("un écran dont tous les appels échouent n'affiche l'avis qu'une fois", () => {
        expect(toastFailure(down)).toBe(false);
        expect(toastFailure(down)).toBe(false);
        expect(get(toasts)).toHaveLength(1);
        toastFailure(down, "Autre chose");
        expect(get(toasts)).toHaveLength(2);
    });
});
