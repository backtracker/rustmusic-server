import { describe, expect, it } from "vitest";

import { inTurn } from "./inTurn";

const later = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

describe("inTurn", () => {
    it("deux envois rapprochés : le second part avec ce que le premier a enregistré", async () => {
        const turn = inTurn();
        let saved = { a: 0, b: 0 };
        const save = (changes: Partial<typeof saved>, ms: number) => turn(async () => {
            const body = { ...saved, ...changes };
            await later(ms);
            saved = body;
        });
        await Promise.all([save({ a: 1 }, 15), save({ b: 1 }, 1)]);
        expect(saved).toEqual({ a: 1, b: 1 });
    });

    it("un échec se transmet à son appelant et laisse passer la suite", async () => {
        const turn = inTurn();
        const failed = turn(async () => { throw new Error("non"); });
        const next = turn(async () => "oui");
        await expect(failed).rejects.toThrow("non");
        await expect(next).resolves.toBe("oui");
    });
});
