<script lang="ts">
  import { curso } from "#lib/curso.svelte.ts";
  // Paso «Corrección» con la hoja corregida: nota, fallos primero y aciertos plegados (docs/formato-json.md §3).
  import { api, etiquetaDia } from "#lib/api.ts";
  import { diferencia, type Trozo } from "#lib/diferencia.ts";
  import { avisos } from "#lib/avisos.svelte.ts";
  import Reintento from "#lib/components/Reintento.svelte";
  import Teclado from "#lib/components/Teclado.svelte";
  import type { Dia, DiaCorregido, Item } from "#lib/types.ts";
  import ImportarCorreccion from "#lib/components/ImportarCorreccion.svelte";

  let { dia, extra = null, corr, respuestas, oncambio }: {
    dia: Dia;
    extra?: number | null;
    corr: DiaCorregido;
    respuestas: Record<string, string>;
    oncambio: () => void;
  } = $props();

  let importando = $state(false);

  // Fallos que se están volviendo a intentar: la forma buena y la explicación quedan tapadas.
  let intentando = $state<Record<string, boolean>>({});
  let zonaFallos: HTMLElement | undefined = $state();

  async function quitar() {
    const [n, x, copia] = [dia.dia, extra, JSON.stringify(corr.correccion)];
    await api.borrarCorreccion(n, x);
    oncambio();
    avisos.mostrar(`Corrección del día ${etiquetaDia({ dia: n, extra: x })} quitada.`, async () => {
      await api.importarCorreccion(copia, n, x);
      oncambio();
    });
  }

  function texto(it: Item, v: unknown): string {
    if (v == null || v === "") return "—";
    if (it.opciones && typeof v === "string" && /^[a-z]$/.test(v)) return it.opciones[v.charCodeAt(0) - 97] ?? v;
    return String(v);
  }

  const c = $derived(corr.correccion);
  const bloques = $derived(
    dia.ejercicios
      .map((b) => ({
        titulo: b.titulo,
        items: b.items
          .filter((it) => c.items[it.id])
          .map((it) => {
            const r = c.items[it.id];
            const sol = corr.soluciones[it.id];
            const dada = texto(it, r.dada ?? respuestas[it.id] ?? (r.ok ? sol?.respuesta : null));
            const buena = texto(it, r.correcta ?? sol?.respuesta);
            const [mal, bien]: [Trozo[], Trozo[]] =
              it.opciones || dada === "—" ? [[{ t: dada, cambia: false }], [{ t: buena, cambia: false }]] : diferencia(dada, buena);
            return { it, r, dada, buena, mal, bien, explicacion: r.comentario ?? sol?.explicacion };
          }),
      }))
      .filter((b) => b.items.length)
      .map((b) => ({ ...b, bien: b.items.filter((i) => i.r.ok), ...tabla(b.items.filter((i) => i.r.ok)) })),
  );
  const fallos = $derived(bloques.flatMap((b) => b.items.filter((i) => !i.r.ok)));
  const alguno = $derived(fallos.some((f) => intentando[f.it.id]));
  const corregidas = $derived(bloques.reduce((s, b) => s + b.items.length, 0));

  /** Los paradigmas («kalkmak · ben») se enseñan en columnas, una por verbo. */
  function tabla<T extends { it: Item; dada: string }>(items: T[]) {
    const v = items.map((i) => i.it.enunciado.split(" · "));
    if (!v.length || v.some((p) => p.length !== 2)) return { columnas: null };
    const m = new Map<string, { persona: string; forma: string }[]>();
    items.forEach((i, n) => m.set(v[n][0], [...(m.get(v[n][0]) ?? []), { persona: v[n][1], forma: i.dada }]));
    return { columnas: [...m] };
  }
</script>

{#snippet marcado(trozos: Trozo[], clase: string)}{#each trozos as t}{#if t.cambia}<mark class={clase}>{t.t}</mark>{:else}{t.t}{/if}{/each}{/snippet}

<div class="corr">
  <section class="resumen" data-zona="Resumen de la corrección">
    <div class="nota" aria-label="Nota: {c.nota} de 10">{c.nota.toLocaleString("es-ES", { maximumFractionDigits: 1 })}</div>
    <div class="datos">
      <p class="titular">
        {c.aciertos ?? corregidas - fallos.length} de {c.total ?? corregidas} bien{fallos.length ? ` · ${fallos.length} ${fallos.length === 1 ? "fallo" : "fallos"}` : ""}
      </p>
      {#if c.comentario_general}<p>{c.comentario_general}</p>{/if}
      <p class="puntos">
        {#if c.error_mas_frecuente}<span>Error más frecuente: <b>{c.error_mas_frecuente}</b></span>{/if}
        {#each Object.entries(c.progreso ?? {}) as [punto, p]}
          <span>{punto} {#if p.antes === p.despues}se queda en <b>{p.despues}</b>{:else}pasa de {p.antes} a <b>{p.despues}</b>{/if}</span>
        {/each}
      </p>
    </div>
  </section>

  <div class="mapa">
    {#each bloques as b}
      <div>
        <div class="celdas" aria-hidden="true">{#each b.items as i}<span class:mal={!i.r.ok}></span>{/each}</div>
        <div class="pie">{b.titulo} · <b>{b.bien.length}/{b.items.length}</b></div>
      </div>
    {/each}
  </div>

  {#if fallos.length}
    <section class="card" data-zona="Tus fallos" bind:this={zonaFallos}>
      <div class="cabfallos">
        <h2>{fallos.length === 1 ? "Tu fallo" : `Tus ${fallos.length} fallos`}</h2>
        {#if fallos.length > 1 && !fallos.every((f) => intentando[f.it.id])}
          <button class="btn" onclick={() => (intentando = Object.fromEntries(fallos.map((f) => [f.it.id, true])))}>Volver a intentarlos todos</button>
        {/if}
      </div>
      {#if alguno}<div class="letras"><Teclado raiz={zonaFallos} /></div>{/if}
      {#each fallos as f (f.it.id)}
        <article>
          <div class="cab"><span>{f.it.enunciado}</span>{#if f.r.tipo_error}<span class="tipo">{f.r.tipo_error}</span>{/if}</div>
          {#if intentando[f.it.id]}
            <Reintento item={f.it} correcta={f.buena} ondescubrir={() => (intentando[f.it.id] = false)} />
          {:else}
          <div class="cambio" lang={curso.lang}>
            <span class="tuya">{@render marcado(f.mal, "mal")}</span>
            <span class="flecha" aria-label="corregido">→</span>
            <span class="buena">{@render marcado(f.bien, "bien")}</span>
          </div>
          {#if f.explicacion}<p class="expl">{f.explicacion}</p>{/if}
          <div><button class="btn otra" aria-label="Volver a intentarlo: {f.it.enunciado}" onclick={() => (intentando[f.it.id] = true)}>Volver a intentarlo</button></div>
          {/if}
        </article>
      {/each}
    </section>
  {/if}

  <section class="card" data-zona="Lo que está bien">
    <h2>{fallos.length ? "Lo que está bien" : "Todo está bien"}</h2>
    {#each bloques.filter((b) => b.bien.length) as b}
      <details>
        <summary>{b.titulo} <span class="pie">· {b.bien.length} de {b.items.length}</span></summary>
        {#if b.columnas}
          <div class="columnas" lang={curso.lang}>
            {#each b.columnas as [verbo, formas]}
              <div><div class="pie">{verbo}</div>{#each formas as f}<div class="forma" title={f.persona}>{f.forma}</div>{/each}</div>
            {/each}
          </div>
        {:else}
          <dl>
            {#each b.bien as i (i.it.id)}<div><dt>{i.it.enunciado}</dt><dd lang={curso.lang}>{i.dada}</dd></div>{/each}
          </dl>
        {/if}
      </details>
    {/each}
  </section>

  <p class="pie acciones">
    <span>{corr.origen === "importada" ? "Corrección importada" : "Corregido"}{c.corregido_por ? ` por ${c.corregido_por === "claude" ? "Claude" : c.corregido_por}` : ""}.</span>
    <button class="link" aria-expanded={importando} onclick={() => (importando = !importando)}>Importar otra corrección</button>
    {#if corr.origen === "importada"}<button class="link" onclick={quitar}>Quitar la importada</button>{/if}
  </p>
  {#if importando}
    <ImportarCorreccion dia={dia.dia} {extra} oncambio={() => ((importando = false), oncambio())} />
  {/if}
</div>

<style>
  .corr { display: grid; gap: 20px; }
  .resumen { display: flex; flex-wrap: wrap; gap: 16px 28px; align-items: flex-start; }
  .nota { font-family: var(--read); font-size: 72px; font-weight: 600; line-height: 1; letter-spacing: -.03em; }
  .datos { flex: 1 1 320px; display: grid; gap: 6px; }
  .datos p { margin: 0; color: var(--ink-2); max-width: 70ch; }
  .datos .titular { font-size: 17px; font-weight: 600; color: var(--ink); }
  .puntos { display: flex; flex-wrap: wrap; gap: 2px 18px; font-size: 14px; }
  .puntos b { color: var(--ink); }
  .mapa { display: flex; flex-wrap: wrap; gap: 16px 28px; }
  .celdas { display: flex; flex-wrap: wrap; gap: 3px; align-items: flex-end; min-height: 22px; }
  .celdas span { width: 12px; height: 12px; border-radius: 3px; background: color-mix(in srgb, var(--ok) 42%, var(--surface)); }
  .celdas .mal { height: 22px; background: var(--bad); }
  .pie { color: var(--muted); font-size: 13px; }
  .mapa .pie { margin-top: 5px; }
  .mapa b { color: var(--ink); }
  .card { padding: 0; }
  h2 { font-size: 16px; margin: 0; padding: 16px 20px 12px; }
  .cabfallos { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 0 12px; padding-right: 20px; }
  .cabfallos .btn, .otra { padding: 5px 12px; font-size: 13px; }
  .otra { margin-top: 4px; }
  .letras { padding: 0 20px 8px; }
  article { padding: 18px 20px; border-top: 1px solid var(--line); display: grid; gap: 6px; }
  .cab { display: flex; justify-content: space-between; gap: 12px; align-items: flex-start; color: var(--muted); font-size: 13px; }
  .tipo { background: var(--surface-2); color: var(--ink-2); border-radius: 99px; padding: 2px 10px; font-size: 12px; font-weight: 600; white-space: nowrap; }
  .cambio { font-family: var(--read); font-size: 23px; line-height: 1.35; display: flex; flex-wrap: wrap; gap: 4px 14px; align-items: baseline; }
  .tuya { color: var(--ink-2); }
  .buena { font-weight: 600; }
  .flecha { color: var(--muted); font-size: 17px; }
  mark { font-weight: 700; border-radius: 4px; padding: 0 2px; }
  mark.mal { background: var(--bad-soft); color: var(--bad); }
  mark.bien { background: var(--ok-soft); color: var(--ok); }
  .expl { margin: 0; color: var(--ink-2); font-size: 14px; max-width: 64ch; }
  details { border-top: 1px solid var(--line); }
  summary { padding: 12px 20px; font-weight: 500; cursor: pointer; }
  summary .pie { font-weight: 400; }
  .columnas { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 18px; padding: 2px 20px 18px; }
  .forma { font-family: var(--read); line-height: 1.7; }
  dl { margin: 0; padding: 2px 20px 18px; display: grid; gap: 10px; }
  dt { color: var(--muted); font-size: 13px; }
  dd { margin: 0; font-family: var(--read); font-size: 16px; }
  .acciones { display: flex; flex-wrap: wrap; gap: 4px 16px; margin: 0; }
  .link { border: 0; background: none; color: var(--ink-2); padding: 0; text-decoration: underline; text-underline-offset: 3px; }
</style>
