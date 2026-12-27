/** Enregistre un contenu dans le dossier de téléchargement du navigateur. */
export function downloadBlob(blob: Blob, name: string): void {
    const url = URL.createObjectURL(blob);
    const link = Object.assign(document.createElement("a"), { href: url, download: name });
    document.body.append(link);
    link.click();
    link.remove();
    // Certains navigateurs lisent encore l'adresse après le clic
    setTimeout(() => URL.revokeObjectURL(url), 1000);
}

/** Nom de fichier sans les caractères refusés par les systèmes de fichiers. */
export const safeFileName = (name: string) =>
    // eslint-disable-next-line no-control-regex
    name.replace(/[<>:"/\\|?*\u0000-\u001f]/g, "_").trim().slice(0, 180);
