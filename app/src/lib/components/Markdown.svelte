<script lang="ts">
  // Contenido de gramatica/*.md: es del propio repositorio, no de terceros.
  import { marked } from "marked";
  import { api } from "#lib/api.ts";

  let { md }: { md: string } = $props();
  const html = $derived(marked.parse(md, { async: false }) as string);
</script>

<!-- Los enlaces se abren en el navegador del sistema, no dentro de la app. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div
  class="md"
  onclick={(e) => {
    const a = (e.target as HTMLElement).closest("a");
    if (a && /^https?:/.test(a.href)) {
      e.preventDefault();
      api.abrirEnlace(a.href);
    }
  }}
>{@html html}</div>

<style>
  .md { font-family: var(--read); font-size: 17px; line-height: 1.7; max-width: 74ch; }
  .md :global(h2) { font-family: var(--ui); font-size: 18px; font-weight: 600; color: var(--ink); margin: 1.6em 0 .5em; }
  .md :global(p), .md :global(ul) { margin: 0 0 .9em; }
  .md :global(li) { margin-bottom: .3em; }
  .md :global(em) { font-style: normal; color: var(--accent); font-weight: 500; }
  .md :global(strong) { font-weight: 600; }
  .md :global(a) { color: var(--accent); }
  .md :global(em strong), .md :global(strong em) { text-decoration: underline; text-decoration-thickness: 2px; text-underline-offset: 4px; }
  .md :global(code) { font-family: ui-monospace, monospace; font-size: .85em; background: var(--surface-2); padding: 1px 5px; border-radius: 5px; }
  .md :global(table) { border-collapse: collapse; width: 100%; margin: .4em 0 1.2em; font-size: 15px; }
  .md :global(th) { text-align: left; font-family: var(--ui); font-size: 13px; font-weight: 600; color: var(--muted); padding: 6px 10px; border-bottom: 1px solid var(--line); }
  .md :global(td) { padding: 7px 10px; border-bottom: 1px solid var(--line); vertical-align: top; }
</style>
