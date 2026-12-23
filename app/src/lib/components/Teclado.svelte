<script lang="ts">
  // Letras del idioma que no están en un teclado básico: se escriben en el último campo de `raiz` que tuvo el foco.
  import { curso } from "#lib/curso.svelte.ts";
  import { letrasEspeciales } from "#lib/idiomas.ts";

  let { raiz }: { raiz: HTMLElement | undefined } = $props();
  let ultimo: HTMLInputElement | null = null;
  const letras = $derived(letrasEspeciales(curso.lang, curso.datos.objetivo.alfabeto));

  $effect(() => {
    if (!raiz) return;
    const r = raiz;
    const alEnfocar = (e: FocusEvent) => {
      const el = e.target;
      if (el instanceof HTMLInputElement && el.type === "text") ultimo = el;
    };
    r.addEventListener("focusin", alEnfocar);
    return () => r.removeEventListener("focusin", alEnfocar);
  });

  function escribir(ch: string) {
    if (!ultimo?.isConnected || ultimo.readOnly) return;
    ultimo.setRangeText(ch, ultimo.selectionStart ?? 0, ultimo.selectionEnd ?? 0, "end");
    ultimo.dispatchEvent(new Event("input", { bubbles: true }));
    ultimo.focus();
  }
</script>

{#if letras.length}
  <div class="teclado" role="group" aria-label="Letras del {curso.objetivo}" lang={curso.lang}>
    {#each letras as ch}
      <!-- mousedown no quita el foco al campo; el clic sirve también con el teclado. -->
      <button type="button" class="btn" onmousedown={(e) => e.preventDefault()} onclick={() => escribir(ch)}>{ch}</button>
    {/each}
  </div>
{/if}

<style>
  .teclado { display: flex; gap: 4px; flex-wrap: wrap; padding: 8px 0; }
  .btn { padding: 4px 10px; font-family: var(--read); }
</style>
