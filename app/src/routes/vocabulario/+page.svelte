<script lang="ts">
  import { curso } from "#lib/curso.svelte.ts";
  import { onMount } from "svelte";
  import { api, claveDia, etiquetaDia } from "#lib/api.ts";
  import { dominadas } from "#lib/dominadas.svelte.ts";
  import { repaso, tarjetaDe } from "#lib/repaso.svelte.ts";
  import type { Dia } from "#lib/types.ts";
  import { comparar, lower } from "#lib/idioma.ts";

  type Fila = { lema: string; es: string; dias: { dia: number; extra?: number | null }[] };
  let filas = $state<Fila[]>([]);
  const porDia = new Map<number, Dia>();
  let q = $state("");
  let listo = $state(false);
  let error = $state("");
  let filtro = $state<"todas" | "aprender" | "dominadas">("todas");

  onMount(() => cargar().catch((e) => (error = String(e))));

  async function cargar() {
    const resumen = await api.dias();
    const m = new Map<string, Fila>();
    for (const r of resumen) {
      const d = await api.dia(r.dia, r.extra);
      porDia.set(claveDia(r.dia, r.extra), d);
      for (const v of d.vocabulario) {
        const f = m.get(v.lema) ?? { lema: v.lema, es: v.es, dias: [] };
        f.dias.push({ dia: r.dia, extra: r.extra });
        m.set(v.lema, f);
      }
    }
    // Dominadas que no están en ninguna lista (marcadas desde el texto).
    await dominadas.cargar();
    for (const l of dominadas.lemas) if (!m.has(l)) m.set(l, { lema: l, es: "", dias: [] });
    filas = [...m.values()].sort((a, b) => comparar(a.lema, b.lema));
    listo = true;
  }

  /** La tarjeta sale del primer día en que aparece la palabra, con su frase. */
  function repasar(f: Fila) {
    const primero = [...f.dias].sort((a, b) => a.dia - b.dia || (a.extra ?? 0) - (b.extra ?? 0))[0];
    const d = primero && porDia.get(claveDia(primero.dia, primero.extra));
    repaso.anadir([d ? tarjetaDe(d, f.lema, f.es) : { lema: f.lema, es: f.es }]);
  }

  const visibles = $derived(
    filas.filter((f) => {
      const t = lower(q.trim());
      const ok = !t || lower(f.lema).includes(t) || f.es.toLowerCase().includes(t);
      const d = dominadas.tiene(f.lema);
      return ok && (filtro === "todas" || (filtro === "dominadas") === d);
    }),
  );
</script>

<div class="toolbar">
  <div>
    <h1>Vocabulario</h1>
    <p class="sub">Todas las palabras de las listas. Las dominadas forman tu diccionario y ya no se subrayan.</p>
  </div>
  <input class="search" placeholder={`Buscar en ${curso.objetivo} o en ${curso.origen}…`} bind:value={q} />
</div>
{#if error}<p class="error">No se pudo cargar el vocabulario: {error}</p>{/if}
<div class="filters">
  <button class="chip" class:on={filtro === "todas"} onclick={() => (filtro = "todas")}>Todas{listo ? ` · ${filas.length}` : ""}</button>
  <button class="chip" class:on={filtro === "aprender"} onclick={() => (filtro = "aprender")}>Por aprender</button>
  <button class="chip" class:on={filtro === "dominadas"} onclick={() => (filtro = "dominadas")}>Dominadas · {dominadas.lemas.size}</button>
</div>
<div class="card" data-zona="Vocabulario">
  <table>
    <thead><tr><th>Palabra</th><th class="idioma">{curso.origen}</th><th>Visto en</th><th>Repaso</th><th>Dominada</th></tr></thead>
    <tbody>
      {#each visibles as f (f.lema)}
        <tr>
          <td><b>{f.lema}</b></td>
          <td>{f.es}</td>
          <td>{f.dias.length ? f.dias.map((d) => `Día ${etiquetaDia(d)}`).join(", ") : "—"}</td>
          <td>
            {#if repaso.tiene(f.lema)}<span class="chip ok">En el repaso</span>
            {:else}<button class="btn mini" onclick={() => repasar(f)} aria-label="Añadir al repaso: {f.lema}">+ Repasar</button>{/if}
          </td>
          <td><button class="toggle" class:on={dominadas.tiene(f.lema)} aria-pressed={dominadas.tiene(f.lema)} aria-label="Dominada: {f.lema}" onclick={() => dominadas.toggle(f.lema)}><span class="switch"></span></button></td>
        </tr>
      {:else}
        <tr><td colspan="5" class="vacio">{error ? "No se pudo cargar." : listo ? "Ninguna palabra con ese filtro." : "Cargando palabras…"}</td></tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .toolbar { display: flex; justify-content: space-between; align-items: center; gap: 12px; }
  .search { border: 1px solid var(--line); background: var(--surface); border-radius: 9px; padding: 8px 12px; width: 280px; color: var(--ink); font: inherit; }
  table { width: 100%; border-collapse: collapse; font-size: 14px; }
  th { text-align: left; color: var(--muted); font-weight: 600; font-size: 12px; padding: 8px; border-bottom: 1px solid var(--line); }
  th.idioma::first-letter { text-transform: uppercase; }
  td { padding: 9px 8px; border-bottom: 1px solid var(--line); }
  td b { font-family: var(--read); font-size: 16px; font-weight: 600; }
  .mini { padding: 3px 10px; font-size: 12px; }
  .vacio { color: var(--muted); text-align: center; }
</style>
