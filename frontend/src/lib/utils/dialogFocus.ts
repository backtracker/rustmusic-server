/**
 * Action `use:dialogFocus` : la fenêtre (ou le menu) prend le focus à l'ouverture et le rend à la
 * fermeture à ce qui l'a ouverte. Le clavier y entre, au lieu de rester sur la page derrière.
 * Un champ `autofocus` à l'intérieur le reçoit : seul, il ne l'obtient pas quand un bouton a ouvert la fenêtre.
 */
export function dialogFocus(node: HTMLElement) {
    const doc = node.ownerDocument;
    const opener = doc.activeElement as HTMLElement | null;
    queueMicrotask(() => {
        if (!node.isConnected || (doc.activeElement !== opener && node.contains(doc.activeElement))) return;
        const field = node.querySelector<HTMLElement>("[autofocus]");
        if (!field) node.tabIndex = -1;
        node.style.outline = "none";
        (field ?? node).focus({ preventScroll: true });
    });
    return {
        destroy() {
            const now = doc.activeElement;
            if (now && now !== doc.body && !node.contains(now)) return; // déjà parti ailleurs
            if (opener?.isConnected) opener.focus({ preventScroll: true });
        },
    };
}
