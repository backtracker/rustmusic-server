// Ce que partagent la carte et la ligne d'un mix : le tirage du jour, fait à l'approche de
// l'écran, son résumé, la lecture, et le clic qui ouvre la fiche ou coche en sélection.
import { untrack } from "svelte";
import { fromStore } from "svelte/store";

import { mixGroupKey, playMix, toggleMixSelection } from "#lib/actions/mix/MixAction.ts";
import { t } from "#lib/i18n/i18n.ts";
import { selectionStore } from "#lib/stores/library/selection.store.ts";
import { draw, generationMix, preview, type SourceMix } from "#lib/stores/mix/mix.store.ts";
import type { TrackListRow } from "#lib/types/response/library.ts";

/** À appeler à la création du composant ; `mix` relit ses propriétés. */
export function mixDraw(mix: () => { libraryId: number; cle: string; source: SourceMix }) {
    const generation = fromStore(generationMix);
    const selection = fromStore(selectionStore);
    const tr = fromStore(t);

    const libraryId = $derived(mix().libraryId);
    const cle = $derived(mix().cle);
    let liste = $state<TrackListRow[] | null>(null);
    let visible = $state(false);

    $effect(() => {
        if (!visible) return;
        void generation.current;
        // La source suit la clé : relire l'objet (recréé à chaque calcul du parent) relancerait le tirage pour rien.
        const source = untrack(() => mix().source);
        let perime = false;
        // Le tirage d'une autre carte rejoue cet effet : le cache rend la même liste, sans clignotement.
        draw(libraryId, cle, source).then((l) => { if (!perime) liste = l; });
        return () => { perime = true; };
    });

    const apercu = $derived(liste ? preview(liste, tr.current) : null);
    const selecting = $derived(selection.current.active);
    const isSelected = $derived(selection.current.groupes.has(mixGroupKey(libraryId, cle)));
    const lien = $derived(`/library/${libraryId}/mixes/${encodeURIComponent(cle)}`);

    return {
        get liste() { return liste; },
        /** Le tirage est demandé : ce qui l'attend peut battre. */
        get visible() { return visible; },
        get apercu() { return apercu; },
        get selecting() { return selecting; },
        get isSelected() { return isSelected; },
        /** La fiche du mix. */
        get lien() { return lien; },

        /** Action `use:` : le tirage attend que l'élément approche de l'écran. */
        whenVisible(noeud: HTMLElement) {
            const io = new IntersectionObserver((e) => {
                if (e.some((x) => x.isIntersecting)) {
                    visible = true;
                    io.disconnect();
                }
            }, { root: noeud.closest(".overflow-y-auto"), rootMargin: "400px" });
            io.observe(noeud);
            return { destroy: () => io.disconnect() };
        },

        /** En sélection, un clic coche le mix (les titres de son tirage) au lieu d'ouvrir sa fiche. */
        open(e: MouseEvent) {
            if (!selecting) return;
            e.preventDefault();
            toggleMixSelection(libraryId, cle, mix().source);
        },

        /** Le lecteur du navigateur part tout de suite : pas d'attente à montrer, contrairement à la 0.4. */
        play() {
            if (liste?.length) playMix(liste, libraryId);
        },
    };
}
