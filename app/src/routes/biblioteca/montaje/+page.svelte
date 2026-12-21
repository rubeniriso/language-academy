<script lang="ts">
  import { onMount, tick } from "svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { api } from "#lib/api.ts";
  import { banderaDe } from "#lib/idiomas.ts";
  import Bandera from "#lib/components/Bandera.svelte";
  import type { EstadoMontaje } from "#lib/types.ts";

  const id = page.url.searchParams.get("id") ?? "";
  let e = $state<EstadoMontaje | null>(null);
  let error = $state("");
  let log: HTMLElement | undefined = $state();

  const PASOS = [
    ["idioma", "Análisis del idioma", "idioma.md: escritura, sonidos, cómo funciona, trampas desde tu idioma"],
    ["escritura", "Escritura", "solo si no usa tu alfabeto: cómo aprenderla y con qué recursos gratuitos"],
    ["curriculo", "Currículo A1–C2", "qué gramática se aprende en cada nivel, en orden"],
    ["vocabulario", "Vocabulario por nivel", "las palabras más frecuentes, por temas"],
    ["gramatica", "Guías de gramática", "un tema por punto: completos los de A1–A2"],
    ["iceberg", "Iceberg", "lo más representativo de cada nivel, para que marques lo que sabes"],
    ["test", "Test de nivel", "20 preguntas de lectura, 4 por nivel"],
  ] as const;

  async function refrescar() {
    try {
      e = await api.estadoMontaje(id);
      await tick();
      log?.scrollTo({ top: log.scrollHeight });
    } catch (x) {
      error = String(x);
    }
  }

  onMount(() => {
    refrescar();
    const t = setInterval(refrescar, 1500);
    return () => clearInterval(t);
  });

  async function continuar() {
    error = "";
    try {
      await api.montarAcademia(id);
      await refrescar();
    } catch (x) {
      error = String(x);
    }
  }

  async function copiar() {
    await navigator.clipboard.writeText(await api.instrucciones(id));
    error = "Instrucciones copiadas: pégalas en Cursor u otro agente abierto en la carpeta de la academia.";
  }

  const a = $derived(e?.academia);
  const lista = $derived(a && a.estado !== "montando");
  const escrituraHace = $derived(a?.objetivo.escritura ? a.objetivo.escritura !== "latina" : null);
</script>

<a class="volver" href="/biblioteca">← Biblioteca</a>

{#if a}
  <div class="cab">
    <Bandera codigo={a.banderas?.origen ?? banderaDe(a.origen.codigo)} ancho={40} />
    <span>→</span>
    <Bandera codigo={a.banderas?.objetivo ?? banderaDe(a.objetivo.codigo)} ancho={40} />
    <div>
      <h1>{lista ? "Academia montada" : `Montando ${a.origen.nombre} → ${a.objetivo.nombre}`}</h1>
      <p class="sub">Claude Code trabaja en <code>{a.ruta}</code>. Puedes cerrar esta pantalla: el montaje sigue y aquí verás dónde va.</p>
    </div>
  </div>

  <div class="grid">
    <div class="card">
      <ul class="pasos">
        {#each PASOS as [k, t, d]}
          {@const hecho = e?.pasos[k]}
          {@const omitido = k === "escritura" && escrituraHace === false}
          <li class:hecho class:omitido>
            <span class="ic">{hecho ? "✓" : omitido ? "–" : e?.corriendo ? "·" : "○"}</span>
            <div>{t}<small>{omitido ? "no hace falta: mismo alfabeto" : d}</small></div>
          </li>
        {/each}
      </ul>
      <div class="botones">
        {#if lista}
          <button class="btn primary" onclick={() => goto(`/biblioteca/nivel?id=${id}`)}>Elegir mi nivel</button>
        {:else if e?.corriendo}
          <button class="btn" onclick={() => api.cancelarMontaje(id).then(refrescar)}>Cancelar</button>
        {:else}
          <button class="btn primary" onclick={continuar}>{e?.lineas.length || e?.pasos.idioma ? "Continuar el montaje" : "Empezar el montaje"}</button>
          <button class="btn" onclick={copiar}>Copiar instrucciones</button>
        {/if}
      </div>
      {#if error}<p class="aviso">{error}</p>{/if}
    </div>

    <div>
      <div class="log" bind:this={log}>
        {#each e?.lineas ?? [] as l}<div class:err={l.startsWith("!")}>{l}</div>{/each}
        {#if e?.corriendo}<div class="vivo">Claude está trabajando…</div>{/if}
        {#if !e?.lineas.length && !e?.corriendo}<div class="gris">Sin montaje en marcha.</div>{/if}
      </div>
      {#if e?.fin && !e.corriendo}
        <div class="card fin">
          {#if e.fin.ok && !e.problemas.length}
            <b>Listo.</b> {e.fin.coste_usd != null ? `Coste estimado: ${e.fin.coste_usd.toFixed(2)} $ (con suscripción, cuenta como uso).` : ""}
          {:else}
            <b>{e.problemas.length ? "Faltan cosas" : "Claude se ha parado"}.</b> Dale a «Continuar el montaje»: Claude ve lo que hay y termina lo que falte.
          {/if}
          {#if e.fin.resultado}<p class="res">{e.fin.resultado}</p>{/if}
        </div>
      {/if}
      {#if e?.problemas.length && !e.corriendo}
        <div class="card fin">
          <b>La app aún no puede abrirla:</b>
          <ul>{#each e.problemas.slice(0, 12) as p}<li>{p}</li>{/each}</ul>
          {#if e.problemas.length > 12}<p>… y {e.problemas.length - 12} más.</p>{/if}
        </div>
      {/if}
    </div>
  </div>
{:else if error}
  <p class="error">{error}</p>
{/if}

<style>
  .volver { color: var(--muted); text-decoration: none; font-size: 13px; display: inline-block; margin-bottom: 14px; }
  .cab { display: flex; gap: 10px; align-items: center; margin-bottom: 18px; }
  .cab > span { color: var(--muted); }
  .cab > div { margin-left: 10px; }
  .cab .sub { margin: 0; }
  code { font-size: 12px; background: var(--surface-2); padding: 1px 5px; border-radius: 5px; }
  .grid { display: grid; grid-template-columns: .9fr 1.1fr; gap: 22px; align-items: start; }
  @media (max-width: 900px) { .grid { grid-template-columns: 1fr; } }
  .pasos { list-style: none; padding: 0; margin: 0; }
  .pasos li { display: flex; gap: 10px; padding: 9px 0; border-bottom: 1px solid var(--line); color: var(--muted); }
  .pasos li.hecho { color: var(--ink); }
  .pasos li.hecho .ic { color: var(--ok); }
  .pasos li.omitido { opacity: .6; }
  .pasos small { display: block; font-size: 12px; color: var(--muted); }
  .ic { width: 18px; text-align: center; flex: none; }
  .botones { display: flex; gap: 10px; margin-top: 16px; flex-wrap: wrap; }
  .aviso { font-size: 13px; color: var(--ink-2); }
  .log { font-family: ui-monospace, monospace; font-size: 12px; background: #15181b; color: #c9d1c7; border-radius: 12px; padding: 14px; height: 340px; overflow-y: auto; line-height: 1.6; }
  .log .err { color: #ec8d76; }
  .log .vivo { color: #7cc2a9; }
  .log .gris { color: #8c9198; }
  .fin { margin-top: 14px; font-size: 14px; }
  .fin ul { margin: 6px 0 0; padding-left: 18px; color: var(--ink-2); }
  .res { white-space: pre-wrap; color: var(--ink-2); font-size: 13px; }
</style>
