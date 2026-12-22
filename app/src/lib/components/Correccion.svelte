<script lang="ts">
  import { curso } from "#lib/curso.svelte.ts";
  // Paso «Corrección» del día: nota, resumen y la hoja corregida (docs/formato-json.md §3).
  import { api } from "#lib/api.ts";
  import type { Dia, DiaCorregido, Item } from "#lib/types.ts";

  let { dia, extra = null, corr, respuestas, oncambio }: {
    dia: Dia;
    extra?: number | null;
    corr: DiaCorregido | null;
    respuestas: Record<string, string>;
    oncambio: () => void;
  } = $props();

  const nn = $derived(extra ? `${String(dia.dia).padStart(2, "0")}-${extra}` : String(dia.dia).padStart(2, "0"));
  let pegado = $state("");
  let aviso = $state("");
  let soloFallos = $state(false);
  let importando = $state(false);

  async function importar(texto: string) {
    aviso = "";
    try {
      await api.importarCorreccion(texto, dia.dia, extra);
      pegado = "";
      importando = false;
      oncambio();
    } catch (e) {
      aviso = String(e instanceof Error ? e.message : e);
    }
  }

  async function desdeArchivo(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const f = input.files?.[0];
    input.value = "";
    if (f) await importar(await f.text());
  }

  async function quitar() {
    await api.borrarCorreccion(dia.dia, extra);
    oncambio();
  }

  function texto(it: Item, v: unknown): string {
    if (v == null || v === "") return "—";
    if (it.opciones && typeof v === "string" && /^[a-z]$/.test(v)) {
      const i = v.charCodeAt(0) - 97;
      return it.opciones[i] ? `${v}) ${it.opciones[i]}` : v;
    }
    return String(v);
  }

  const c = $derived(corr?.correccion);
  const fallos = $derived(c ? Object.values(c.items).filter((i) => !i.ok).length : 0);
  const bloques = $derived(
    c
      ? dia.ejercicios
          .map((b) => ({ ...b, items: b.items.filter((it) => c.items[it.id] && (!soloFallos || !c.items[it.id].ok)) }))
          .filter((b) => b.items.length)
      : [],
  );
  const tono = $derived(!c ? "" : c.nota >= 8.5 ? "alta" : c.nota >= 6 ? "media" : "baja");
</script>

{#if c && corr && !importando}
  <div class="resumen card" data-zona="Resumen de la corrección">
    <div class="nota {tono}">
      <span class="num">{c.nota.toLocaleString("es-ES", { maximumFractionDigits: 1 })}</span><span class="de">/ 10</span>
    </div>
    <div class="datos">
      <p class="linea">
        {#if c.aciertos != null && c.total != null}<b>{c.aciertos} de {c.total}</b> bien · {fallos} {fallos === 1 ? "fallo" : "fallos"}{/if}
        {#if c.corregido_por}<span class="muted"> · corregido por {c.corregido_por}</span>{/if}
      </p>
      <dl>
        {#if c.error_mas_frecuente}<dt>Error más frecuente</dt><dd>{c.error_mas_frecuente}</dd>{/if}
        {#each Object.entries(c.progreso ?? {}) as [punto, p]}
          <dt>{punto}</dt><dd>{p.antes === p.despues ? `se queda en ${p.despues}` : `${p.antes} → ${p.despues}`}</dd>
        {/each}
        {#if c.siguiente_foco}<dt>Foco siguiente</dt><dd>{c.siguiente_foco}</dd>{/if}
      </dl>
      {#if c.comentario_general}<p class="comentario">{c.comentario_general}</p>{/if}
    </div>
  </div>

  <div class="filters">
    <button class="chip" class:on={!soloFallos} onclick={() => (soloFallos = false)}>Toda la hoja</button>
    <button class="chip" class:on={soloFallos} onclick={() => (soloFallos = true)}>Solo fallos · {fallos}</button>
  </div>

  {#each bloques as b}
    <section class="card bloque" data-zona={b.titulo}>
      <h3>{b.titulo}</h3>
      {#each b.items as it (it.id)}
        {@const r = c.items[it.id]}
        {@const sol = corr.soluciones[it.id]}
        {@const dada = r.dada ?? respuestas[it.id] ?? (r.ok ? sol?.respuesta : null)}
        <div class="item" class:mal={!r.ok}>
          <span class="marca" aria-label={r.ok ? "Bien" : "Mal"}>{r.ok ? "✓" : "✗"}</span>
          <div>
            <div class="enunciado">{it.enunciado}</div>
            <div class="resp">
              <span class="tuya" lang={curso.lang}>{texto(it, dada)}</span>
              {#if r.correcta && r.correcta !== dada}
                <span class="flecha">→</span><span class="buena" lang={curso.lang}>{texto(it, r.correcta)}</span>
              {:else if !r.ok}
                <span class="flecha">→</span><span class="buena" lang={curso.lang}>{texto(it, sol?.respuesta)}</span>
              {/if}
            </div>
            {#if r.comentario || (!r.ok && sol?.explicacion)}
              <p class="expl">{#if r.tipo_error}<span class="tipo">{r.tipo_error}</span>{/if}{r.comentario ?? sol?.explicacion}</p>
            {/if}
          </div>
        </div>
      {/each}
    </section>
  {/each}

  <p class="note pie">
    {corr.origen === "importada" ? "Corrección importada en la app." : `Corrección leída del repositorio (dia-${nn}/correccion-dia-${nn}.json).`}
    <button class="link" onclick={() => (importando = true)}>Importar otra</button>
    {#if corr.origen === "importada"}· <button class="link" onclick={quitar}>Quitar la importada</button>{/if}
  </p>
{:else}
  <div class="card importar" data-zona="Importar corrección">
    <h3>{c ? "Importar otra corrección" : "Aún no hay corrección"}</h3>
    <p>
      Exporta tus respuestas en Ejercicios y pásalas a Claude o Cursor. Si guardan la corrección en
      <code>dia-{nn}/correccion-dia-{nn}.json</code> del repositorio, aparece aquí sola. Si te la dan en el chat, impórtala:
    </p>
    <label class="btn primary archivo">
      Elegir archivo .json…
      <input type="file" accept=".json,application/json" onchange={desdeArchivo} />
    </label>
    <p class="o">o pega el JSON:</p>
    <textarea bind:value={pegado} rows="8" spellcheck="false" placeholder={`{ "formato": "turkish-academy/correccion@1", "dia": ${dia.dia}, … }`}></textarea>
    <div class="acciones">
      <button class="btn primary" disabled={!pegado.trim()} onclick={() => importar(pegado)}>Importar</button>
      {#if c}<button class="btn" onclick={() => ((importando = false), (aviso = ""))}>Cancelar</button>{/if}
    </div>
    {#if aviso}<p class="error">{aviso}</p>{/if}
  </div>
{/if}

<style>
  .resumen { display: grid; grid-template-columns: auto 1fr; gap: 28px; align-items: start; margin-bottom: 16px; }
  .nota { display: flex; align-items: baseline; gap: 4px; padding: 14px 20px; border-radius: 14px; background: var(--surface-2); }
  .nota .num { font-family: var(--read); font-size: 48px; font-weight: 600; line-height: 1; }
  .nota .de { color: var(--muted); font-size: 16px; }
  .nota.alta { background: var(--ok-soft); }
  .nota.alta .num { color: var(--ok); }
  .linea { margin: 2px 0 10px; }
  .muted { color: var(--muted); }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 4px 16px; margin: 0 0 10px; font-size: 14px; }
  dt { color: var(--muted); }
  dd { margin: 0; font-weight: 500; }
  .comentario { font-family: var(--read); font-size: 16px; line-height: 1.6; margin: 0; color: var(--ink-2); max-width: 70ch; }
  .bloque { margin-bottom: 14px; }
  .bloque h3 { margin: 0 0 8px; }
  .item { display: grid; grid-template-columns: 22px 1fr; gap: 8px; padding: 8px 0; border-bottom: 1px solid var(--line); }
  .item:last-child { border-bottom: 0; }
  .marca { font-weight: 700; color: var(--ok); }
  .item.mal .marca { color: var(--bad); }
  .enunciado { font-size: 13px; color: var(--muted); }
  .resp { font-family: var(--read); font-size: 17px; display: flex; flex-wrap: wrap; gap: 8px; align-items: baseline; }
  .item.mal .tuya { text-decoration: line-through; text-decoration-color: var(--bad); color: var(--ink-2); }
  .flecha { color: var(--muted); }
  .buena { color: var(--ok); font-weight: 600; }
  .expl { margin: 4px 0 0; font-size: 14px; color: var(--ink-2); line-height: 1.5; }
  .tipo { display: inline-block; font-size: 11px; font-weight: 600; background: var(--surface-2); border-radius: 99px; padding: 1px 8px; margin-right: 8px; color: var(--ink-2); }
  .pie { display: flex; gap: 6px; align-items: center; flex-wrap: wrap; }
  .link { border: 0; background: none; color: var(--accent); padding: 0; font: inherit; cursor: pointer; text-decoration: underline; }
  .importar { max-width: 720px; }
  .importar h3 { margin: 0 0 6px; }
  .importar p { color: var(--ink-2); line-height: 1.5; }
  .importar code { font-size: .9em; background: var(--surface-2); padding: 1px 5px; border-radius: 5px; }
  .archivo { position: relative; display: inline-flex; cursor: pointer; }
  .archivo input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
  .o { margin: 14px 0 6px; font-size: 13px; color: var(--muted); }
  textarea { width: 100%; box-sizing: border-box; font-family: ui-monospace, monospace; font-size: 13px; border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 8px; padding: 10px; resize: vertical; }
  .acciones { display: flex; gap: 8px; margin-top: 10px; }
  .importar .error { color: var(--bad); }
</style>
