import { describe, expect, it } from "vitest";

import { menuTarget } from "./menuKeys";

describe("menuTarget", () => {
    it("les flèches passent d'une ligne à l'autre et font le tour", () => {
        expect(menuTarget("ArrowDown", -1, 3)).toBe(0);
        expect(menuTarget("ArrowDown", 0, 3)).toBe(1);
        expect(menuTarget("ArrowDown", 2, 3)).toBe(0);
        expect(menuTarget("ArrowUp", -1, 3)).toBe(2);
        expect(menuTarget("ArrowUp", 0, 3)).toBe(2);
        expect(menuTarget("ArrowUp", 2, 3)).toBe(1);
    });

    it("Début et Fin vont aux extrémités ; les autres touches et un menu vide ne font rien", () => {
        expect(menuTarget("Home", 2, 3)).toBe(0);
        expect(menuTarget("End", 0, 3)).toBe(2);
        expect(menuTarget("Enter", 0, 3)).toBeNull();
        expect(menuTarget("ArrowDown", -1, 0)).toBeNull();
    });
});
