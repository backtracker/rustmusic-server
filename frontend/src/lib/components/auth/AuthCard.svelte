<script lang="ts">
    import type { Snippet } from "svelte";

    // La carte centrée des pages de connexion, d'oubli et de choix du mot de passe.
    let { children }: { children: Snippet } = $props();
</script>

<div class="relative flex-1 flex items-center justify-center px-4 md:px-10 pb-8 min-h-0">
    <div
        class="w-full max-w-md
               rounded-2xl
               px-6 md:px-10 py-8 md:py-10
               bg-white/70 dark:bg-neutral-900/60
               backdrop-blur-xl
               border
               border-neutral-200/60
               dark:border-neutral-800/60
               shadow-2xl shadow-emerald-500/5"
    >
        {@render children()}
    </div>
</div>
