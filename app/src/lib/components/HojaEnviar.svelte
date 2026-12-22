<script lang="ts">
  // Paso «Corrección» antes de corregir: qué hay en la hoja y cómo corregirla fuera de la app.
  import type { Dia } from "#lib/types.ts";
  import ImportarCorreccion from "#lib/components/ImportarCorreccion.svelte";

  let { dia, extra = null, respuestas, fuera, onrepasar, onexportar, oncopiar, aviso, oncambio }: {
    dia: Dia;
    extra?: number | null;
    respuestas: Record<string, string>;
    /** Abre de entrada «Corregir fuera de la app» (sin Claude Code es la única manera). */
    fuera: boolean;
    onrepasar: () => void;
    onexportar: () => void;
    oncopiar: () => void;
    aviso: string;
    oncambio: () => void;
  } = $props();

  const llena = (id: string) => !!respuestas[id]?.trim();
  // La nota y el cierre son del alumno: no se corrigen.
  const bloques = $derived(
    dia.ejercicios
      .map((b) => ({ titulo: b.titulo, items: b.items.filter((i) => i.id !== "nota" && i.id !== "cierre") }))
      .filter((b) => b.items.length)
      .map((b) => ({ titulo: b.titulo, total: b.items.length, hechas: b.items.filter((i) => llena(i.id)).length })),
  );
  const total = $derived(bloques.reduce((s, b) => s + b.total, 0));
  const hechas = $derived(bloques.reduce((s, b) => s + b.hechas, 0));
  const faltan = $derived(total - hechas);
  const pideCierre = $derived(dia.ejercicios.some((b) => b.items.some((i) => i.id === "cierre")));
  const cierre = $derived.by(() => {
    const v = respuestas.cierre?.trim();
    const op = dia.ejercicios.flatMap((b) => b.items).find((i) => i.id === "cierre")?.opciones;
    return v && op && /^[a-z]$/.test(v) ? (op[v.charCodeAt(0) - 97] ?? v) : v;
  });
</script>

<div class="hoja">
  <section class="card" data-zona="Tu hoja">
    <header>
      <h2>{faltan === 0 ? "Tu hoja está completa" : hechas === 0 ? "Tu hoja está vacía" : faltan === 1 ? "Falta 1 respuesta" : `Faltan ${faltan} respuestas`}</h2>
      <p>
        {hechas} de {total} respondidas.
        {#if cierre}Te has visto en «{cierre}».{:else if pideCierre}Aún no has puesto cómo te ves en el cierre.{/if}
      </p>
    </header>
    {#each bloques as b}
      <div class="fila"><span>{b.titulo}</span><span class="num" class:falta={b.hechas < b.total}>{b.hechas} de {b.total}</span></div>
    {/each}
    <div class="fila"><button class="link" onclick={onrepasar}>{faltan ? "Completar la hoja" : "Repasar mis respuestas"}</button></div>
  </section>

  <details class="card fuera" open={fuera} data-zona="Corregir fuera de la app">
    <summary>Corregir fuera de la app</summary>
    <div class="cuerpo">
      <p>Exporta la hoja, pásala a Claude o Cursor e importa aquí la corrección que te devuelvan. Si la guardan en la academia, aparece sola.</p>
      <div class="botones">
        <button class="btn" onclick={onexportar}>Exportar respuestas</button>
        <button class="btn" onclick={oncopiar}>Copiar JSON</button>
      </div>
      {#if aviso}<p class="note" role="status">{aviso}</p>{/if}
      <ImportarCorreccion dia={dia.dia} {extra} {oncambio} />
    </div>
  </details>
</div>

<style>
  .hoja { display: grid; gap: 20px; }
  .card { padding: 0; }
  header { padding: 20px; }
  h2 { font-size: 20px; margin: 0 0 2px; }
  p { margin: 0; color: var(--ink-2); }
  .fila { display: flex; justify-content: space-between; gap: 12px; padding: 12px 20px; border-top: 1px solid var(--line); }
  .num { color: var(--muted); font-size: 13px; font-variant-numeric: tabular-nums; }
  .num.falta { color: var(--warn); font-weight: 600; }
  .link { border: 0; background: none; padding: 0; text-decoration: underline; text-underline-offset: 3px; }
  summary { padding: 14px 20px; font-weight: 500; cursor: pointer; }
  .cuerpo { display: grid; gap: 12px; padding: 0 20px 20px; }
  .botones { display: flex; flex-wrap: wrap; gap: 8px; }
</style>
