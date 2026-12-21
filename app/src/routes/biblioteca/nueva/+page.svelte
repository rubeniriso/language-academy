<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { api } from "#lib/api.ts";
  import { IDIOMAS, idioma } from "#lib/idiomas.ts";
  import Bandera from "#lib/components/Bandera.svelte";

  let origen = $state("es");
  let objetivo = $state("tr");
  let vo = $state(0);
  let vd = $state(0);
  let claude = $state<{ instalado: boolean; version?: string } | null>(null);
  let error = $state("");
  let copiado = $state("");
  let creando = $state(false);

  onMount(async () => {
    claude = await api.claude().catch(() => ({ instalado: false }));
    // Lo normal es aprender algo que aún no tienes: propone el primero que no esté en la biblioteca.
    const b = await api.biblioteca().catch(() => null);
    const hay = new Set(b?.academias.map((a) => a.id) ?? []);
    if (hay.has(`${origen}-${objetivo}`)) objetivo = IDIOMAS.find((i) => i.codigo !== origen && !hay.has(`${origen}-${i.codigo}`))?.codigo ?? objetivo;
  });

  const o = $derived(idioma(origen)!);
  const d = $derived(idioma(objetivo)!);
  const varO = $derived(o.variantes[Math.min(vo, o.variantes.length - 1)]);
  const varD = $derived(d.variantes[Math.min(vd, d.variantes.length - 1)]);
  const id = $derived(`${origen}-${objetivo}`);

  const datos = (i: typeof o, v: typeof varO) => ({
    codigo: i.codigo,
    nombre: i.nombre.toLowerCase(),
    nombre_en: i.nombre_en,
    variante: i.variantes.length > 1 ? v.nombre : null,
  });

  async function crear(conClaude: boolean) {
    error = copiado = "";
    creando = true;
    try {
      // Si ya existe a medio montar, se sigue con ella.
      const b = await api.biblioteca();
      const ya = b.academias.find((a) => a.id === id);
      if (ya && ya.estado !== "montando") throw new Error(`Ya tienes la academia ${id}. Ábrela desde la biblioteca.`);
      if (!ya) await api.crearAcademia(datos(o, varO), datos(d, varD), { origen: varO.bandera, objetivo: varD.bandera });
      if (conClaude) {
        await api.montarAcademia(id);
        goto(`/biblioteca/montaje?id=${id}`);
      } else {
        await navigator.clipboard.writeText(await api.instrucciones(id));
        copiado = `Copiado. Abre outputs/${id} en Cursor (u otro agente), pega las instrucciones y vuelve: la biblioteca verá la academia cuando esté.`;
      }
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      creando = false;
    }
  }
</script>

<a class="volver" href="/biblioteca">← Biblioteca</a>
<h1>Crear nueva academia</h1>
<p class="sub">Elige el idioma que ya hablas y el que quieres aprender. Claude monta la academia: gramática por niveles, vocabulario, test de nivel y, si hace falta, cómo aprender la escritura.</p>

<div class="grid">
  <div class="card">
    <label for="origen">Hablo</label>
    <select id="origen" bind:value={origen} onchange={() => (vo = 0)}>
      {#each IDIOMAS as i}<option value={i.codigo}>{i.nombre}</option>{/each}
    </select>
    {#if o.variantes.length > 1}
      <div class="variantes">
        {#each o.variantes as v, k}
          <button class:on={k === vo} onclick={() => (vo = k)}><Bandera codigo={v.bandera} ancho={22} />{v.nombre}</button>
        {/each}
      </div>
    {/if}

    <label for="objetivo">Quiero aprender</label>
    <select id="objetivo" bind:value={objetivo} onchange={() => (vd = 0)}>
      {#each IDIOMAS as i}<option value={i.codigo}>{i.nombre}</option>{/each}
    </select>
    {#if d.variantes.length > 1}
      <div class="variantes">
        {#each d.variantes as v, k}
          <button class:on={k === vd} onclick={() => (vd = k)}><Bandera codigo={v.bandera} ancho={22} />{v.nombre}</button>
        {/each}
      </div>
    {/if}

    {#if claude?.instalado}
      <div class="estado ok"><b>Claude Code encontrado</b> ({claude.version}). La academia se monta con tu cuenta de Claude, sin clave de API. Tarda unos 15–30 minutos y gasta bastante uso.</div>
    {:else if claude}
      <div class="estado no">
        <b>No encuentro Claude Code.</b> Instálalo (<button class="enlace" onclick={() => api.abrirEnlace("https://code.claude.com/docs/en/setup")}>guía oficial</button>) y ejecuta <code>claude</code> una vez en una terminal para iniciar sesión. Mientras, puedes copiar las instrucciones y usarlas en Cursor u otro agente.
      </div>
    {/if}

    {#if error}<p class="error">{error}</p>{/if}
    {#if copiado}<p class="okmsg">{copiado}</p>{/if}

    <div class="botones">
      <button class="btn primary" disabled={origen === objetivo || creando || !claude?.instalado} onclick={() => crear(true)}>
        {creando ? "Preparando…" : "Montar la academia con Claude"}
      </button>
      <button class="btn" disabled={origen === objetivo || creando} onclick={() => crear(false)}>Copiar instrucciones</button>
    </div>
  </div>

  <div class="card preview">
    <Bandera codigo={varO.bandera} titulo={o.nombre} />
    <span class="down">↓</span>
    <Bandera codigo={varD.bandera} titulo={d.nombre} />
    <b>{o.nombre} → {d.nombre}</b>
    <code>outputs/{id}</code>
    <p>
      {#if origen === objetivo}
        <span class="error">Elige dos idiomas distintos.</span>
      {:else if !d.latino && o.latino}
        El {d.nombre.toLowerCase()} no usa el alfabeto latino: la academia tendrá una sección «Escritura» con recursos gratuitos para aprender a leerlo antes de las historias.
      {:else if !d.latino}
        El {d.nombre.toLowerCase()} tiene su propia escritura: la academia dirá cómo aprenderla y con qué recursos.
      {:else}
        Mismo alfabeto que el {o.nombre.toLowerCase()}: Claude explicará lo propio del idioma (letras nuevas, pronunciación).
      {/if}
    </p>
  </div>
</div>

<style>
  .volver { color: var(--muted); text-decoration: none; font-size: 13px; display: inline-block; margin-bottom: 14px; }
  .grid { display: grid; grid-template-columns: 1.1fr .9fr; gap: 22px; }
  @media (max-width: 900px) { .grid { grid-template-columns: 1fr; } }
  label { display: block; font-size: 13px; font-weight: 600; color: var(--ink-2); margin: 14px 0 6px; }
  label:first-child { margin-top: 0; }
  select { width: 100%; padding: 10px 12px; border-radius: 10px; border: 1px solid var(--line); background: var(--surface); color: var(--ink); font: inherit; }
  .variantes { display: flex; gap: 6px; flex-wrap: wrap; margin-top: 8px; }
  .variantes button { border: 1px solid var(--line); background: var(--surface); border-radius: 8px; padding: 4px 10px 4px 6px; font-size: 13px; display: flex; gap: 6px; align-items: center; }
  .variantes button.on { border-color: var(--accent); background: var(--accent-soft); }
  .estado { padding: 12px 14px; border-radius: 10px; font-size: 13px; margin-top: 18px; }
  .estado.ok { background: var(--ok-soft); color: var(--ok); }
  .estado.no { background: var(--surface-2); color: var(--ink-2); }
  .enlace { background: none; border: 0; padding: 0; color: var(--accent); font-weight: 600; text-decoration: underline; }
  .okmsg { color: var(--ok); font-size: 14px; }
  .botones { display: flex; gap: 10px; margin-top: 18px; flex-wrap: wrap; }
  .preview { display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 30px 20px; text-align: center; }
  .preview .down { font-size: 22px; color: var(--muted); }
  .preview b { margin-top: 8px; }
  .preview p { color: var(--muted); font-size: 13px; max-width: 320px; }
  code { font-size: 12px; background: var(--surface-2); padding: 1px 5px; border-radius: 5px; }
</style>
