/**
 * Glisser-déposer d'une liste par la poignée, qui capture le pointeur. Les lignes portent
 * leur rang dans `data-qi`. `move(from, to)` : le titre lâché prend la place `to`.
 */
export class QueueDrag {
    from = $state<number | null>(null);
    private over = $state<number | null>(null);

    constructor(private move: (from: number, to: number) => void) {}

    grab(e: PointerEvent, i: number) {
        if (e.button !== 0) return;
        e.preventDefault();
        e.stopPropagation();
        this.from = i;
        (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    }

    drag = (e: PointerEvent) => {
        if (this.from === null) return;
        // Le document de la liste : le mini-lecteur vit dans sa propre fenêtre
        const doc = (e.currentTarget as HTMLElement).ownerDocument;
        const row = doc.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>("[data-qi]");
        if (row) this.over = Number(row.dataset.qi);
    };

    drop = () => {
        const { from, over } = this;
        this.cancel();
        if (from !== null && over !== null && from !== over) this.move(from, over);
    };

    cancel = () => {
        this.from = null;
        this.over = null;
    };

    /** Le bord de la ligne `i` où le titre tombera : au-dessus en remontant, au-dessous en descendant. */
    mark(i: number): "above" | "below" | null {
        if (this.from === null || this.over !== i || this.from === i) return null;
        return this.from < i ? "below" : "above";
    }
}
