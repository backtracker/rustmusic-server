/** Où mène une touche dans un menu de `count` lignes, depuis la ligne `current` (-1 : aucune) ; `null` : touche sans effet. */
export function menuTarget(key: string, current: number, count: number): number | null {
    if (count === 0) return null;
    switch (key) {
        case "ArrowDown":
            return (current + 1) % count;
        case "ArrowUp":
            return current <= 0 ? count - 1 : current - 1;
        case "Home":
            return 0;
        case "End":
            return count - 1;
        default:
            return null;
    }
}

/**
 * Action `use:menuKeys` : les flèches, Début et Fin parcourent les lignes du menu. Sans elle, la
 * touche partait aux raccourcis du lecteur (le volume baissait derrière le menu ouvert).
 */
export function menuKeys(node: HTMLElement) {
    const onKeydown = (event: KeyboardEvent) => {
        // Un champ ou un curseur du menu garde ses flèches
        if (event.defaultPrevented || (event.target as HTMLElement).matches("input, select, textarea")) return;
        const rows = [...node.querySelectorAll<HTMLElement>("button:not(:disabled), a[href]")].filter((row) => row.getClientRects().length > 0);
        const target = menuTarget(event.key, rows.indexOf(node.ownerDocument.activeElement as HTMLElement), rows.length);
        if (target === null) return;
        event.preventDefault();
        rows[target].focus();
    };
    node.addEventListener("keydown", onKeydown);
    return { destroy: () => node.removeEventListener("keydown", onKeydown) };
}
