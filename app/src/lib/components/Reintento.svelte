<script lang="ts">
  // Vuelve a pedir un ejercicio fallado, sin enseñar la respuesta. No cambia la nota ni las respuestas guardadas.
  import { curso } from "#lib/curso.svelte.ts";
  import { lower } from "#lib/idioma.ts";
  import { componer, partir } from "#lib/huecos.ts";
  import type { Item } from "#lib/types.ts";

  let { item, correcta, ondescubrir }: { item: Item; correcta: string; ondescubrir: () => void } = $props();

  // svelte-ignore state_referenced_locally
  const h = item.frase ? partir(item.frase) : null;
  let valores = $state<string[]>(h ? h.pistas.map(() => "") : [""]);
  let estado = $state<"" | "bien" | "mal">("");
  let form: HTMLFormElement | undefined = $state();

  // Al abrir varios a la vez, el foco va al primero.
  $effect(() => {
    if (!document.activeElement?.closest(".reintento")) form?.querySelector<HTMLElement>("input, button")?.focus();
  });

  const limpia = (s: string) => lower(s.normalize("NFC")).replace(/[’‘]/g, "'").replace(/\s+/g, " ").trim().replace(/[.!?…]+$/, "");
  const vacio = $derived(valores.some((v) => !v.trim()));

  function comprobar(valor = h ? componer(h, valores) : valores[0]) {
    estado = limpia(valor) === limpia(correcta) ? "bien" : "mal";
  }
</script>

<form class="reintento" bind:this={form} onsubmit={(e) => (e.preventDefault(), !vacio && comprobar())}>
  {#if item.opciones}
    <div class="opciones" lang={curso.lang}>
      {#each item.opciones as o}
        <button type="button" class="btn" class:elegida={valores[0] === o} aria-pressed={valores[0] === o} disabled={estado === "bien"} onclick={() => ((valores = [o]), comprobar(o))}>{o}</button>
      {/each}
    </div>
  {:else}
    <div class="frase" lang={curso.lang}>
      {#if h}
        {#each h.fijos as fijo, i}{fijo}{#if i < h.pistas.length}<input type="text" spellcheck="false" autocomplete="off" size={Math.max(h.pistas[i].length, 5) + 2} placeholder={h.pistas[i]} aria-label="Hueco {i + 1}: {h.pistas[i]}" readonly={estado === "bien"} bind:value={valores[i]} oninput={() => (estado = "")} />{/if}{/each}
      {:else}
        <input type="text" spellcheck="false" autocomplete="off" size="24" aria-label={item.enunciado} readonly={estado === "bien"} bind:value={valores[0]} oninput={() => (estado = "")} />
      {/if}
    </div>
  {/if}
  <div class="pie">
    {#if !item.opciones && estado !== "bien"}<button class="btn primary" disabled={vacio}>Comprobar</button>{/if}
    <button type="button" class="btn" onclick={ondescubrir}>{estado === "bien" ? "Ver la explicación" : "Ver la respuesta"}</button>
    <span role="status" class={estado}>{estado === "bien" ? "✓ Bien, esta vez sí." : estado === "mal" ? "✕ Todavía no. Prueba otra vez." : ""}</span>
  </div>
</form>

<style>
  form { display: grid; gap: 12px; padding: 4px 0; }
  .frase { font: 19px/2 var(--read); }
  input { scroll-margin: calc(var(--pasos, 0px) + 60px) 0 80px; font: 18px var(--read); padding: 5px 9px; border-radius: 8px; border: 1px solid var(--line); background: var(--bg); color: var(--ink); max-width: 100%; }
  input:focus { outline: 2px solid var(--accent); border-color: transparent; }
  .opciones, .pie { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .opciones .btn { font-family: var(--read); font-weight: 400; }
  .opciones .elegida { border-color: var(--accent); background: var(--accent-soft); }
  .bien { color: var(--ok); font-weight: 600; }
  .mal { color: var(--bad); font-weight: 600; }
</style>
