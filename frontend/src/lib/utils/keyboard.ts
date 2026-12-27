/**
 * La touche sert à l'élément qui a le focus (saisie, curseur) : les raccourcis de la page n'y
 * touchent pas. Un curseur (volume, position) ne garde que ses touches de déplacement.
 */
export function keyTaken(event: KeyboardEvent): boolean {
    if (event.defaultPrevented) return true;
    const el = event.target as HTMLElement;
    const slider = el.getAttribute?.("role") === "slider" || (el.tagName === "INPUT" && (el as HTMLInputElement).type === "range");
    if (slider) return /^(Arrow|Page|Home|End)/.test(event.key);
    return ["INPUT", "TEXTAREA", "SELECT"].includes(el.tagName) || el.isContentEditable;
}
