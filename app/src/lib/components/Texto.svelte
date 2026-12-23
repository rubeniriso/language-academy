<script lang="ts">
  // Pinta tokens: hover → traducción; subrayado de puntos si es vocabulario y no está dominada;
  // clic → popover con «Ya la domino» y «Repasar»; punto pequeño si ya está en el repaso.
  import type { Token } from "#lib/types.ts";
  import { dominadas } from "#lib/dominadas.svelte.ts";

  let { tokens, onpalabra, enRepaso }: { tokens: Token[]; onpalabra: (t: Token, el: HTMLElement) => void; enRepaso?: Set<string> } = $props();
</script>

{#each tokens as t}{#if t.lema}<span
      class="w"
      class:v={t.vocab && !dominadas.tiene(t.lema)}
      class:r={enRepaso?.has(t.lema) && !dominadas.tiene(t.lema)}
      role="button"
      tabindex="0"
      onclick={(e) => onpalabra(t, e.currentTarget)}
      onkeydown={(e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), onpalabra(t, e.currentTarget))}
      >{t.t}<span class="tip" role="tooltip" data-nocopy>{t.es}<small>{t.lema}{t.gram ? ` · ${t.gram}` : ""}</small></span></span
    >{:else}{t.t}{/if}{/each}

<style>
  .w { position: relative; border-radius: 3px; cursor: pointer; }
  .w:hover, .w:focus-visible { background: var(--mark); color: var(--mark-ink); outline: none; }
  .w.v { text-decoration: underline dotted var(--dots); text-decoration-thickness: 2px; text-underline-offset: 5px; text-decoration-skip-ink: none; }
  .w.r::after { content: ""; position: absolute; top: .2em; right: -3px; width: 4px; height: 4px; border-radius: 50%; background: var(--accent); opacity: .7; }
  .tip { position: absolute; left: 50%; bottom: calc(100% + 8px); transform: translateX(-50%); background: var(--tip-bg); color: var(--tip-ink); font-family: var(--ui); font-size: 13px; line-height: 1.35; padding: 7px 10px; border-radius: 8px; white-space: nowrap; pointer-events: none; opacity: 0; transition: opacity .1s .15s; z-index: 5; font-style: normal; -webkit-user-select: none; user-select: none; text-decoration: none; }
  .tip small { display: block; opacity: .7; font-size: 11px; }
  .w:hover .tip, .w:focus-visible .tip { opacity: 1; }
  @media (max-width: 860px) { .tip { white-space: normal; width: max-content; max-width: 200px; } }
  :global(body.popping) .tip { opacity: 0 !important; }
</style>
