// Boutons posés dans une carte ou une ligne qui est elle-même un lien.

/** Fait l'action du bouton sans suivre le lien qui l'entoure. */
export function withoutNavigating(e: Event, action: () => void) {
    e.preventDefault();
    e.stopPropagation();
    action();
}

/** Où ouvrir un menu : sous la souris ; au clavier (l'événement n'a pas de position), sous le bouton. */
export function menuPoint(e: MouseEvent): { x: number; y: number } {
    if (e.clientX || e.clientY) return { x: e.clientX, y: e.clientY };
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    return { x: r.left, y: r.bottom + 6 };
}
