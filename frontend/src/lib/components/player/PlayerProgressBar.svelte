<script lang="ts">
    import { onDestroy } from "svelte";

    import { t } from "#lib/i18n/i18n.ts";

    // Barre de progression du lecteur : rail fin qui s'épaissit au survol, remplissage à la couleur du morceau.
    // `marks` (en %) : débuts de chapitres, découpés dans le rail. `disabled` : durée inconnue, rien à déplacer.
    let { position = 0, marks = [], disabled = false, onseek }: { position?: number; marks?: number[]; disabled?: boolean; onseek?: (percent: number) => void } = $props();

    const masque = $derived.by(() => {
        const stops = marks
            .filter((m) => m > 0.5 && m < 99.5)
            .flatMap((m) => [`#000 calc(${m}% - 1.5px)`, `transparent calc(${m}% - 1.5px)`, `transparent calc(${m}% + 1.5px)`, `#000 calc(${m}% + 1.5px)`]);
        if (!stops.length) return "";
        const g = `linear-gradient(to right, #000 0, ${stops.join(", ")}, #000 100%)`;
        return `mask-image: ${g}; -webkit-mask-image: ${g}`;
    });

    let localPosition = $state(0);
    let seeking = $state(false);
    let seekTarget = $state(-1);
    let waiting: ReturnType<typeof setTimeout> | undefined;
    onDestroy(() => clearTimeout(waiting));

    function release() {
        clearTimeout(waiting);
        seeking = false;
        seekTarget = -1;
    }

    // Pendant un saut, on attend que la position réelle rattrape la cible.
    $effect(() => {
        if (seeking) {
            if (seekTarget >= 0 && Math.abs(position - seekTarget) < 2) {
                release();
                localPosition = position;
            }
        } else {
            localPosition = position;
        }
    });

    function handleInput(e: Event) {
        seeking = true;
        seekTarget = -1;
        clearTimeout(waiting);
        localPosition = Number((e.target as HTMLInputElement).value);
    }

    function handleChange(e: Event) {
        const value = Number((e.target as HTMLInputElement).value);
        localPosition = value;
        seekTarget = value;
        onseek?.(value);
        // Saut refusé, ou morceau changé entre-temps : la barre reprend la vraie position
        clearTimeout(waiting);
        waiting = setTimeout(release, 2000);
    }

    // Relâché à la valeur de départ : le navigateur n'envoie pas de `change`
    function handleRelease() {
        if (!seeking || seekTarget >= 0) return;
        clearTimeout(waiting);
        waiting = setTimeout(release, 100);
    }
</script>

<div class="group/progress relative w-full h-4.5 flex items-center">
    <div class="relative w-full h-0.75 group-hover/progress:h-1.25 transition-[height] duration-150">
        <div class="absolute inset-0 rounded-full overflow-hidden bg-(--lc-rail)" style={masque}>
            <div class="absolute inset-y-0 left-0 rounded-full bg-(--lc-acc)" style:width="{localPosition}%"></div>
        </div>
        <div
            class="absolute top-1/2 w-3 h-3 -mt-1.5 -ml-1.5 rounded-full bg-white shadow-[0_1px_4px_rgba(0,0,0,0.5)]
                   opacity-0 group-hover/progress:opacity-100 transition-opacity duration-150 pointer-events-none"
            style:left="{localPosition}%"
        ></div>
    </div>
    <input
        type="range"
        min="0"
        max="100"
        step="0.1"
        value={localPosition}
        oninput={handleInput}
        onchange={handleChange}
        onpointerup={handleRelease}
        onpointercancel={handleRelease}
        onblur={handleRelease}
        {disabled}
        class="absolute inset-0 w-full h-full opacity-0 {disabled ? '' : 'cursor-pointer'}"
        aria-label={$t("common.progress")}
    />
</div>
