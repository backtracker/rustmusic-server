import { describe, expect, it } from "vitest";

import { keyTaken } from "#lib/utils/keyboard.ts";

const press = (key: string, target: { tagName: string; type?: string; role?: string }, defaultPrevented = false) =>
    keyTaken({ key, defaultPrevented, target: { ...target, isContentEditable: false, getAttribute: () => target.role ?? null } } as unknown as KeyboardEvent);

describe("touches gardées par l'élément qui a le focus", () => {
    it("après un clic sur le volume, seuls ses déplacements lui reviennent", () => {
        const volume = { tagName: "INPUT", type: "range" };
        expect(press(" ", volume)).toBe(false);
        expect(press("m", volume)).toBe(false);
        expect(press("ArrowUp", volume)).toBe(true);
        expect(press("Home", { tagName: "DIV", role: "slider" })).toBe(true);
    });
    it("un champ de saisie garde tout", () => {
        expect(press("m", { tagName: "INPUT", type: "text" })).toBe(true);
        expect(press(" ", { tagName: "TEXTAREA" })).toBe(true);
    });
    it("une touche déjà utilisée ne sert pas deux fois", () => {
        expect(press(" ", { tagName: "DIV" }, true)).toBe(true);
        expect(press(" ", { tagName: "BUTTON" })).toBe(false);
    });
});
