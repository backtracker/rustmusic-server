/**
 * Copie un texte ; rend faux si le navigateur refuse. L'API du presse-papiers n'existe qu'en
 * HTTPS ou sur localhost : sur le réseau local (http://nas:3000), l'ancienne commande prend le relais.
 */
export async function copyText(text: string): Promise<boolean> {
    try {
        await navigator.clipboard.writeText(text);
        return true;
    } catch {
        const area = Object.assign(document.createElement("textarea"), { value: text, readOnly: true });
        area.style.cssText = "position:fixed;opacity:0";
        // Dans la fenêtre ouverte s'il y en a une : ailleurs, elle reprendrait le focus
        const focused = document.activeElement as HTMLElement | null;
        (focused?.closest('[role="dialog"]') ?? document.body).append(area);
        area.select();
        const copied = document.execCommand("copy");
        area.remove();
        focused?.focus({ preventScroll: true });
        return copied;
    }
}
