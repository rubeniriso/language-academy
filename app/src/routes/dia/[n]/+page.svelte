<script lang="ts">
  import { curso } from "#lib/curso.svelte.ts";
  import { page } from "$app/state";
  import { onDestroy, tick } from "svelte";
  import { api } from "#lib/api.ts";
  import { dominadas } from "#lib/dominadas.svelte.ts";
  import { repaso, tarjetaDe } from "#lib/repaso.svelte.ts";
  import { comparar } from "#lib/idioma.ts";
  import type { Dia, DiaCorregido, Tema, Token } from "#lib/types.ts";
  import Texto from "#lib/components/Texto.svelte";
  import Ejercicios from "#lib/components/Ejercicios.svelte";
  import Markdown from "#lib/components/Markdown.svelte";
  import Correccion from "#lib/components/Correccion.svelte";
  import HojaEnviar from "#lib/components/HojaEnviar.svelte";
  import ClaudeDia from "#lib/components/ClaudeDia.svelte";
  import { etiquetaDia } from "#lib/api.ts";

  type Paso = "intro" | "historia" | "guia" | "ejercicios" | "correccion";
  const param = $derived(page.params.n ?? "");
  const partes = $derived.by(() => {
    const m = /^(\d+)-(\d+)$/.exec(param);
    if (m) return { dia: Number(m[1]), extra: Number(m[2]) };
    return { dia: Number(param), extra: null as number | null };
  });
  const etiqueta = $derived(etiquetaDia(partes));
  let dia = $state<Dia | null>(null);
  let imagenes = $state<Record<string, string>>({});
  let guia = $state<{ tema: Tema; cuerpo: string }[]>([]);
  let respuestas = $state<Record<string, string>>({});
  let corr = $state<DiaCorregido | null>(null);
  let paso = $state<Paso>("intro");
  let leido = $state(false);
  let error = $state("");
  let aviso = $state("");
  // Sin Claude Code en el equipo no hay panel: la hoja se corrige fuera y se importa.
  let conClaude = $state<boolean | null>(api.enTauri ? null : false);
  if (api.enTauri) api.claude().then((c) => (conClaude = c.instalado)).catch(() => (conClaude = false));
  let pop = $state<{ t: Token; x: number; y: number; el: HTMLElement } | null>(null);
  let ficha: HTMLElement | undefined = $state();
  let hoja: Ejercicios | undefined = $state();
  let guardado = $state<"" | "guardando" | "guardado" | "error">("");

  // Minutos por sección, para tiempos_min del JSON exportado.
  let tiempos: Record<string, number> = {};
  let desde = Date.now();
  function anotarTiempo() {
    const ms = Date.now() - desde;
    desde = Date.now();
    if (ms < 5 * 60_000 * 6) tiempos[paso] = (tiempos[paso] ?? 0) + ms; // descarta saltos de más de 30 min
    localStorage.setItem(`ta-tiempos-${etiqueta}`, JSON.stringify(tiempos));
  }

  $effect(() => {
    const { dia: num, extra } = partes;
    const et = etiqueta;
    dia = null;
    guia = [];
    corr = null;
    error = "";
    aviso = "";
    guardado = "";
    if (!Number.isInteger(num) || num < 1) {
      error = `Día no válido: ${param}`;
      return;
    }
    tiempos = JSON.parse(localStorage.getItem(`ta-tiempos-${et}`) ?? "{}");
    leido = localStorage.getItem(`ta-leido-${et}`) === "1";
    Promise.all([api.dia(num, extra), api.respuestas(num, extra)])
      .then(([d, r]) => {
        dia = d;
        respuestas = r;
        if (Object.keys(r).length) leido = true;
        paso = pasoGuardado(d, r);
        cargarCorreccion(num, extra, true);
        Promise.all((d.guia ?? []).map((id) => api.tema(id))).then((g) => (guia = g));
        for (const b of d.historia)
          if (b.tipo === "imagen") api.imagen(num, b.src, extra).then((u) => (imagenes[b.src] = u));
      })
      .catch((e) => (error = String(e)));
  });

  const clavePaso = () => `ta-paso-${curso.clave}-${etiqueta}`;
  /** Donde se dejó el día. Sin nada guardado, los ejercicios si ya hay respuestas. */
  function pasoGuardado(d: Dia, r: Record<string, string>): Paso {
    const p = localStorage.getItem(clavePaso());
    if (p === "historia" || p === "intro" || p === "correccion") return p;
    if (p === "guia" && d.guia?.length) return p;
    if (p === "ejercicios" && leido) return p;
    return Object.values(r).some((v) => v.trim()) ? "ejercicios" : "intro";
  }

  function cargarCorreccion(num = partes.dia, extra = partes.extra, abrir = false) {
    api.correccion(num, extra)
      .then((c) => {
        corr = c;
        if (c) leido = true;
        if (c && abrir) paso = "correccion";
      })
      .catch((e) => (aviso = `No se pudo leer la corrección: ${e}`));
  }

  onDestroy(() => {
    anotarTiempo();
    document.body.classList.remove("popping");
  });

  // Alto de la barra de pasos, que se queda arriba al hacer scroll: lo demás que es sticky va debajo.
  let altoPasos = $state(0);
  $effect(() => document.documentElement.style.setProperty("--pasos", `${altoPasos}px`));

  function ir(p: Paso) {
    anotarTiempo();
    paso = p;
    localStorage.setItem(clavePaso(), p);
    cerrarPop();
    scrollTo(0, 0);
  }

  function terminarHistoria() {
    leido = true;
    localStorage.setItem(`ta-leido-${etiqueta}`, "1");
    ir(dia?.guia?.length ? "guia" : "ejercicios");
  }

  async function abrirPop(t: Token, el: HTMLElement) {
    const r = el.getBoundingClientRect();
    pop = { t, el, x: Math.max(8, Math.min(r.left, innerWidth - 280)) + scrollX, y: r.bottom + scrollY + 8 };
    document.body.classList.add("popping");
    api.evento("palabra_clic", partes.dia, { lema: t.lema, forma: t.t, extra: partes.extra });
    await tick();
    if (!ficha || pop?.el !== el) return;
    // Si debajo no cabe, encima de la palabra; si tampoco, pegada al borde de la ventana.
    const alto = ficha.offsetHeight;
    if (r.bottom + 8 + alto > innerHeight) pop.y = scrollY + (r.top - 8 - alto >= 8 ? r.top - 8 - alto : Math.max(8, innerHeight - alto - 8));
    ficha.focus({ preventScroll: true });
  }
  /** Con `volver`, el foco regresa a la palabra. */
  function cerrarPop(volver = false) {
    const el = pop?.el;
    pop = null;
    document.body.classList.remove("popping");
    if (volver && el?.isConnected) el.focus({ preventScroll: true });
  }
  /** Al salir con Tab de la ficha, se sigue por la palabra de la que salió. */
  function tabEnFicha(e: KeyboardEvent) {
    if (e.key !== "Tab" || !ficha) return;
    const b = [...ficha.querySelectorAll<HTMLButtonElement>("button:not(:disabled)")];
    const a = document.activeElement;
    if (e.shiftKey ? a === ficha || a === b[0] : a === b.at(-1)) {
      e.preventDefault();
      cerrarPop(true);
    }
  }

  const vocab = $derived(dia ? [...dia.vocabulario].sort((a, b) => comparar(a.lema, b.lema)) : []);
  const titVocab = $derived(curso.lang === "tr" ? "Kelimeler" : "Palabras");
  const porAprender = $derived(vocab.filter((v) => !dominadas.tiene(v.lema)).length);
  const glosa = $derived(new Map(vocab.map((v) => [v.lema, v.es])));

  function minutos() {
    anotarTiempo();
    return Object.fromEntries(Object.entries(tiempos).map(([k, ms]) => [k, Math.round(ms / 60000)]));
  }
  /** El respuestas-dia-NN.json de ahora, para dárselo a Claude desde la app. */
  const jsonRespuestas = async () => (await hoja?.guardarTodo(), api.exportar(partes.dia, minutos(), [...dominadas.nuevas], undefined, partes.extra));

  async function exportar() {
    await hoja?.guardarTodo();
    const mins = minutos();
    const nombre = `respuestas-dia-${partes.extra ? `${String(partes.dia).padStart(2, "0")}-${partes.extra}` : String(partes.dia).padStart(2, "0")}.json`;
    try {
      const r = await api.guardarComo(
        nombre,
        () => api.exportar(partes.dia, mins, [...dominadas.nuevas], undefined, partes.extra),
        (ruta) => api.exportar(partes.dia, mins, [...dominadas.nuevas], ruta, partes.extra),
      );
      if (r) aviso = `Guardado: ${r}. Pégalo en el chat con Claude o Cursor y pide que lo corrijan.`;
    } catch (e) {
      aviso = `No se pudo exportar: ${e}`;
    }
  }

  async function copiar() {
    await navigator.clipboard.writeText(await jsonRespuestas());
    aviso = "JSON copiado. Pégalo en el chat con Claude o Cursor.";
  }

  async function repasar(lema: string, es?: string) {
    if (!dia || repaso.tiene(lema)) return;
    await repaso.anadir([tarjetaDe(dia, lema, es)]);
  }

  /** Todo el vocabulario del día que no está dominado ni en el mazo. */
  const sinRepasar = $derived(vocab.filter((v) => !dominadas.tiene(v.lema) && !repaso.tiene(v.lema)));
  async function repasarTodo() {
    if (!dia || !sinRepasar.length) return;
    const d = dia;
    await repaso.anadir(sinRepasar.map((v) => tarjetaDe(d, v.lema, v.es)));
  }

  const rellenas = $derived(Object.values(respuestas).filter((v) => v.trim()).length);
  const total = $derived(dia ? dia.ejercicios.reduce((s, b) => s + b.items.length, 0) : 0);
</script>

<svelte:window onclick={(e) => pop && !(e.target as HTMLElement).closest(".pop, .w") && cerrarPop()} onkeydown={(e) => e.key === "Escape" && pop && cerrarPop(true)} />

{#if error}
  <p class="error">{error}</p>
{:else if !dia}
  <p class="sub">Cargando…</p>
{:else}
  <p class="sub" style="margin:0">Día {etiqueta} · {[dia.tipo, dia.tematica].filter(Boolean).join(" · ")} · foco: {dia.foco}</p>
  <h1 class="titulo">{dia.titulo}</h1>

  <nav class="steps" bind:offsetHeight={altoPasos}>
    <button class:on={paso === "intro"} onclick={() => ir("intro")}>1 · Antes de leer</button>
    <button class:on={paso === "historia"} onclick={() => ir("historia")}>2 · Historia</button>
    {#if dia.guia?.length}
      <button class:on={paso === "guia"} onclick={() => ir("guia")}>3 · Guía</button>
    {/if}
    <button class:on={paso === "ejercicios"} disabled={!leido} title={leido ? "" : "Termina la historia primero"} onclick={() => ir("ejercicios")}>{dia.guia?.length ? 4 : 3} · Ejercicios</button>
    <button class:on={paso === "correccion"} onclick={() => ir("correccion")}>{dia.guia?.length ? 5 : 4} · Corrección{#if corr}<span class="nota-chip">{corr.correccion.nota.toLocaleString("es-ES", { maximumFractionDigits: 1 })}</span>{/if}</button>
  </nav>

  {#if paso === "intro"}
    <div class="intro" data-zona="Introducción">
      {#each dia.intro_es as p}
        <p>{#each p.split("*") as trozo, i}{#if i % 2}<em>{trozo}</em>{:else}{trozo}{/if}{/each}</p>
      {/each}
      <button class="btn primary" onclick={() => ir("historia")}>Empezar la historia →</button>
    </div>
  {:else if paso === "historia"}
    <div class="reading">
      <div data-zona="Historia">
        <article class="story" lang={curso.lang} data-zona="Historia">
          {#each dia.historia as b}
            {#if b.tipo === "parrafo"}
              <p><Texto tokens={b.tokens} onpalabra={abrirPop} enRepaso={repaso.lemas} /></p>
            {:else}
              <figure>
                {#if imagenes[b.src]}<img src={imagenes[b.src]} alt={b.alt ?? ""} />{:else}<div class="img-ph"></div>{/if}
                {#if b.pie_tokens}<figcaption><Texto tokens={b.pie_tokens} onpalabra={abrirPop} enRepaso={repaso.lemas} /></figcaption>{:else if b.pie}<figcaption>{b.pie}</figcaption>{/if}
              </figure>
            {/if}
          {/each}
        </article>
        <details class="trad" data-zona="Traducción">
          <summary>Traducción · léela cuando hayas entendido el {curso.objetivo}</summary>
          {#each dia.historia as b}{#if b.tipo === "parrafo" && b.es}<p>{b.es}</p>{/if}{/each}
        </details>
        <div class="finish">
          <button class="btn primary" onclick={terminarHistoria}>He terminado la historia → {dia.guia?.length ? "guía" : "ejercicios"}</button>
        </div>
      </div>
      <aside class="card vocab" data-zona={titVocab}>
        <h3><span lang={curso.lang === "tr" ? "tr" : undefined}>{titVocab}</span> · {porAprender} por aprender</h3>
        <p class="note" style="margin:0 0 8px">Marca las que ya dominas. Dejan de subrayarse y no saldrán en las listas de días siguientes. Con <b>+</b> van al repaso.</p>
        <button class="btn todo" disabled={!sinRepasar.length} onclick={repasarTodo}>
          {sinRepasar.length ? `Añadir todo el vocabulario al repaso · ${sinRepasar.length}` : "Todo el vocabulario está en el repaso"}
        </button>
        {#each vocab as v (v.lema)}
          <div class="row" class:mastered={dominadas.tiene(v.lema)}>
            <div><b lang={curso.lang}>{v.lema}</b><span>{v.es}</span></div>
            <button class="mas" class:on={repaso.tiene(v.lema)} disabled={repaso.tiene(v.lema)} title={repaso.tiene(v.lema) ? "Ya está en el repaso" : "Añadir al repaso"} aria-label="{repaso.tiene(v.lema) ? 'En el repaso' : 'Añadir al repaso'}: {v.lema}" onclick={() => repasar(v.lema, v.es)}>{repaso.tiene(v.lema) ? "✓" : "+"}</button>
            <button class="toggle" class:on={dominadas.tiene(v.lema)} aria-pressed={dominadas.tiene(v.lema)} aria-label="Dominada: {v.lema}" onclick={() => dominadas.toggle(v.lema, partes.dia)}><span class="switch"></span></button>
          </div>
        {/each}
      </aside>
    </div>
  {:else if paso === "guia"}
    <div class="guia" data-zona="Guía">
      <p class="note">Antes del drill: cómo se forma cada sufijo que vas a practicar. Todo está también en <a href="/gramatica">Gramática</a>.</p>
      <nav class="indice">
        {#each guia as g}<a href="#g-{g.tema.id}">{g.tema.titulo}</a>{/each}
      </nav>
      {#each guia as g}
        <section class="card tema" id="g-{g.tema.id}" data-zona={g.tema.titulo}>
          <h2>{g.tema.titulo}</h2>
          <Markdown md={g.cuerpo} />
        </section>
      {/each}
      <button class="btn primary" disabled={!leido} onclick={() => ir("ejercicios")}>Ir a los ejercicios →</button>
    </div>
  {:else if paso === "correccion"}
    <div class="ex correccion" class:dos={conClaude}>
      <div>
        {#if corr}
          <Correccion {dia} extra={partes.extra} {corr} {respuestas} oncambio={() => cargarCorreccion()} />
        {:else}
          <HojaEnviar {dia} extra={partes.extra} {respuestas} fuera={conClaude === false} onrepasar={() => ir("ejercicios")} onexportar={exportar} oncopiar={copiar} {aviso} oncambio={() => cargarCorreccion()} />
        {/if}
        {#if conClaude === false && api.enTauri}
          <p class="note">Con Claude Code instalado y con la sesión iniciada en este equipo, podrías pedir aquí la corrección y el día siguiente sin salir de la app.</p>
        {/if}
      </div>
      {#if conClaude}
        <aside>
          {#key etiqueta}
            <ClaudeDia dia={partes.dia} extra={partes.extra} foco={dia.foco} corr={corr?.correccion ?? null} respuestas={jsonRespuestas} oncambio={() => cargarCorreccion()} />
          {/key}
        </aside>
      {/if}
    </div>
  {:else}
    <div class="ex" data-zona="Ejercicios">
      <Ejercicios dia={partes.dia} extra={partes.extra} bloques={dia.ejercicios} historia={dia.historia} bind:respuestas bind:guardado bind:this={hoja} />
      <div class="actions">
        {#if guardado === "error"}
          <p class="fallo" role="alert">Hay respuestas sin guardar. No cierres la app. <button class="btn" onclick={() => hoja?.guardarTodo()}>Reintentar</button></p>
        {/if}
        {#if aviso}<p class="note aviso" role="status">{aviso}</p>{/if}
        {#if api.enTauri}
          <button class="btn primary" onclick={() => ir("correccion")}>Enviar a Claude →</button>
          <button class="btn" onclick={exportar}>⇩ Exportar respuestas (.json)</button>
        {:else}
          <button class="btn primary" onclick={exportar}>⇩ Exportar respuestas (.json)</button>
        {/if}
        <button class="btn" onclick={copiar}>Copiar JSON</button>
        <span class="sub" style="margin:0">{rellenas} de {total} rellenas{guardado === "guardando" ? " · Guardando…" : guardado === "guardado" ? " · Guardado" : ""}</span>
      </div>
    </div>
  {/if}
{/if}

{#if pop && pop.t.lema}
  {@const l = pop.t.lema}
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="pop" bind:this={ficha} tabindex="-1" onkeydown={tabEnFicha} style="left:{pop.x}px; top:{pop.y}px" role="dialog" aria-label={l}>
    <div class="lemma" lang={curso.lang}>{l}</div>
    <div class="gram">{glosa.get(l) ?? pop.t.es}{pop.t.gram ? ` · aquí: ${pop.t.es} (${pop.t.gram})` : ""}</div>
    <button class="toggle" class:on={dominadas.tiene(l)} aria-pressed={dominadas.tiene(l)} onclick={() => dominadas.toggle(l, partes.dia)}><span class="switch"></span>Ya la domino</button>
    <button class="btn repasar" disabled={repaso.tiene(l)} onclick={() => repasar(l, glosa.get(l)).then(() => ficha?.focus({ preventScroll: true }))}>{repaso.tiene(l) ? "✓ En el repaso" : "+ Repasar"}</button>
    <p class="note" style="margin:10px 0 0">
      {dominadas.tiene(l) ? "En tu diccionario. No se subraya ni sale en próximas listas." : glosa.has(l) ? "Está en la lista de vocabulario de hoy." : "No está en la lista de hoy."}
    </p>
  </div>
{/if}

<style>
  .titulo { font-family: var(--read); font-size: 34px; }
  .steps { display: flex; flex-wrap: wrap; gap: 6px; margin: 0 0 14px; padding: 10px 0; position: sticky; top: 0; z-index: 10; background: var(--bg); border-bottom: 1px solid var(--line); }
  .steps button { border: 1px solid var(--line); background: var(--surface); border-radius: 99px; padding: 6px 14px; font-weight: 600; font-size: 13px; color: var(--ink-2); }
  .steps button.on { background: var(--ink); color: var(--bg); border-color: var(--ink); }
  .nota-chip { margin-left: 8px; background: var(--accent-soft); color: var(--ink); border-radius: 99px; padding: 0 7px; font-size: 12px; }
  .steps button:disabled { opacity: .45; cursor: not-allowed; }
  .intro { font-family: var(--read); font-size: 18px; line-height: 1.7; max-width: 70ch; }
  .intro em { font-style: normal; font-weight: 600; color: var(--accent); }
  .reading { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 28px; align-items: start; }
  .story { font-family: var(--read); font-size: var(--lectura, 20px); line-height: 1.75; max-width: 68ch; }
  .story p { margin: 0 0 1.1em; }
  .story figure { margin: 8px 0 22px; }
  .story img, .img-ph { width: 100%; max-height: 300px; height: 300px; object-fit: cover; border-radius: 12px; background: var(--surface-2); display: block; }
  .story figcaption { font-size: 15px; color: var(--muted); font-style: italic; margin-top: 6px; }
  .trad { font-family: var(--read); color: var(--ink-2); max-width: 68ch; margin: 10px 0 20px; }
  .trad summary { font-family: var(--ui); cursor: pointer; color: var(--muted); font-size: 14px; }
  .finish { margin-top: 10px; }
  .vocab { position: sticky; top: calc(var(--pasos, 0px) + 12px); max-height: calc(100vh - var(--pasos, 0px) - 24px); overflow: auto; }
  .todo { width: 100%; justify-content: center; font-size: 13px; margin-bottom: 8px; }
  .mas { width: 26px; height: 26px; border-radius: 7px; border: 1px solid var(--line); background: var(--surface); color: var(--accent); font-weight: 700; padding: 0; line-height: 1; }
  .mas:hover:not(:disabled) { border-color: var(--accent); }
  .mas.on { background: var(--accent-soft); border-color: transparent; cursor: default; }
  .repasar { margin-top: 10px; width: 100%; justify-content: center; font-size: 13px; padding: 6px 10px; }
  .row { display: grid; grid-template-columns: 1fr auto auto; gap: 8px; align-items: center; padding: 6px 0; border-bottom: 1px solid var(--line); font-size: 14px; }
  .row b { font-family: var(--read); font-weight: 600; font-size: 15px; }
  .row span { color: var(--muted); display: block; font-size: 13px; }
  .row.mastered b { text-decoration: line-through; color: var(--muted); }
  .pop { position: absolute; z-index: 20; background: var(--surface); border: 1px solid var(--line); border-radius: 12px; box-shadow: 0 8px 30px rgba(0,0,0,.18); padding: 12px 14px; width: 260px; font-size: 14px; }
  .pop:focus { outline: none; }
  .lemma { font-family: var(--read); font-size: 20px; font-weight: 600; }
  .gram { color: var(--muted); font-size: 12px; margin: 2px 0 10px; }
  .ex { max-width: 1160px; }
  .correccion { max-width: 820px; margin-top: 22px; }
  .correccion.dos { max-width: 1160px; display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 28px; align-items: start; }
  .correccion aside { position: sticky; top: calc(var(--pasos, 0px) + 12px); max-height: calc(100vh - var(--pasos, 0px) - 24px); overflow-y: auto; }
  @media (max-width: 980px) {
    .correccion.dos { grid-template-columns: minmax(0, 1fr); }
    .correccion aside { position: static; max-height: none; }
  }
  .guia { max-width: 900px; }
  .guia .note a { color: var(--accent); }
  .indice { display: flex; flex-wrap: wrap; gap: 6px; margin: 14px 0 18px; }
  .indice a { font-size: 13px; text-decoration: none; border: 1px solid var(--line); background: var(--surface); border-radius: 99px; padding: 4px 12px; color: var(--ink-2); }
  .indice a:hover { border-color: var(--accent); }
  .tema { margin-bottom: 16px; scroll-margin-top: calc(var(--pasos, 0px) + 12px); }
  .tema h2 { font-family: var(--read); font-size: 24px; margin: 0 0 6px; }
  .actions { display: flex; flex-wrap: wrap; z-index: 3; gap: 10px; align-items: center; position: sticky; bottom: 0; background: var(--bg); padding: 14px 0; border-top: 1px solid var(--line); margin-top: 20px; }
  .actions .aviso, .fallo { flex-basis: 100%; margin: 0; }
  .fallo { color: var(--bad); font-weight: 600; }
  @media (max-width: 860px) {
    .reading { grid-template-columns: minmax(0, 1fr); }
    .vocab { position: static; max-height: none; }
  }
</style>
