import { describe, expect, it } from "vitest";

import { LANGUAGES } from "#lib/i18n/i18n.ts";
import { SERVER_STRINGS } from "#lib/i18n/serverStrings.ts";
import { UI_STRINGS } from "#lib/i18n/ui.ts";
import { MESSAGE_STRINGS } from "#lib/i18n/messages.ts";
import { ERROR_STRINGS } from "#lib/i18n/errors.ts";

// Chaque langue a toutes les clés : sinon le français de repli s'affiche sans bruit.
// Seul le russe peut en avoir en plus, ses formes `_one`, `_few` et `_many`.

const LOCALES = import.meta.glob<Record<string, unknown>>("./locales/*.json", { import: "default", eager: true });

function flatten(tree: Record<string, unknown>, prefix = "", out: Record<string, string> = {}): Record<string, string> {
    for (const [key, value] of Object.entries(tree)) {
        const path = prefix ? `${prefix}.${key}` : key;
        if (value && typeof value === "object") flatten(value as Record<string, unknown>, path, out);
        else if (typeof value === "string") out[path] = value;
    }
    return out;
}

const locale = (code: string) => flatten(LOCALES[`./locales/${code}.json`] ?? {});
const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).filter((name) => name !== "n").sort();
const isForm = (key: string) => /_(one|few|many)$/.test(key);

describe("dictionnaires", () => {
    it("chaque langue proposée a son dictionnaire", () => {
        for (const { code } of LANGUAGES) expect(Object.keys(locale(code)).length, code).toBeGreaterThan(2000);
        expect(LANGUAGES.some((l) => l.code === "ru" && l.name === "Русский")).toBe(true);
    });

    it.each(LANGUAGES.map((l) => l.code).filter((c) => c !== "en"))("toutes les clés de en.json (%s)", (code) => {
        const own = locale(code);
        expect(Object.keys(locale("en")).filter((key) => !(key in own))).toEqual([]);
    });

    it.each(LANGUAGES.map((l) => l.code).filter((c) => c !== "en"))("seules les formes du nombre russe s'ajoutent à en.json (%s)", (code) => {
        const en = locale("en");
        expect(Object.keys(locale(code)).filter((key) => !(key in en) && !(code === "ru" && isForm(key))), code).toEqual([]);
    });

    it.each(LANGUAGES.map((l) => l.code).filter((c) => c !== "en"))("garde les paramètres de l'anglais (hors {n}), sans texte vide (%s)", (code) => {
        const en = locale("en");
        const own = locale(code);
        const wrong = Object.keys(en).filter((key) => !own[key]?.trim() || placeholders(own[key]).join() !== placeholders(en[key]).join());
        expect(wrong, code).toEqual([]);
    });
});

describe("libellés propres au serveur", () => {
    const catalogs = { server: SERVER_STRINGS, ui: UI_STRINGS, msg: MESSAGE_STRINGS, errors: ERROR_STRINGS } as Record<string, Record<string, Record<string, Record<string, string>>>>;

    it.each(Object.keys(catalogs))("%s : un bloc par langue proposée, mêmes clés qu'en français", (name) => {
        const catalog = catalogs[name];
        const french = Object.keys(catalog.fr[name]);
        for (const { code } of LANGUAGES) {
            const own = catalog[code]?.[name] ?? {};
            expect(french.filter((key) => !(key in own)), `${name} ${code}`).toEqual([]);
            expect(Object.keys(own).filter((key) => !french.includes(key) && !(code === "ru" && isForm(key))), `${name} ${code}`).toEqual([]);
        }
    });

    it.each(Object.keys(catalogs))("%s : chaque langue garde les paramètres de l'anglais", (name) => {
        const en = catalogs[name].en[name];
        for (const { code } of LANGUAGES.filter((l) => l.code !== "en")) {
            const own = catalogs[name][code]?.[name] ?? {};
            const wrong = Object.keys(en).filter((key) => !own[key]?.trim() || placeholders(own[key]).join() !== placeholders(en[key]).join());
            expect(wrong, `${name} ${code}`).toEqual([]);
        }
    });
});
