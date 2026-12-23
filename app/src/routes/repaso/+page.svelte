<script lang="ts">
  import { curso } from "#lib/curso.svelte.ts";
  // Repaso espaciado tipo Anki: Espacio gira la carta; 1 Again, 2 Hard, 3 Good; Ctrl+Z deshace.
  import { onDestroy, onMount } from "svelte";
  import { api } from "#lib/api.ts";
  import { dominadas } from "#lib/dominadas.svelte.ts";
  import { avisos } from "#lib/avisos.svelte.ts";
  import { repaso } from "#lib/repaso.svelte.ts";
  import { formatoEspera, type Cola, type Resumen } from "#lib/srs.ts";

  let cola = $state<Cola | null>(null);
  let resumen = $state<Resumen | null>(null);
  let girada = $state(false);
  let error = $state("");
  let ocupado = false;
  let viva = true;
  /** Palabra marcada como dominada justo antes: Ctrl+Z la devuelve al repaso. */
  let dominada = $state<string | null>(null);
  let desde = 0;
  let espera: ReturnType<typeof setTimeout> | undefined;
  let ahora = $state(Date.now());
  const reloj = setInterval(() => (ahora = Date.now()), 15_000);

  const BOTONES = [
    { n: 1, nombre: "Again", clase: "again" },
    { n: 2, nombre: "Hard", clase: "hard" },
    { n: 3, nombre: "Good", clase: "good" },
  ] as const;

  onMount(async () => {
    await Promise.all([repaso.cargar(), dominadas.cargar()]);
    await cargar();
  });

  onDestroy(() => {
    viva = false;
    clearTimeout(espera);
    clearInterval(reloj);
  });

  async function cargar(c?: Promise<Cola>) {
    try {
      cola = await (c ?? api.srs.cola(repaso.reloj()));
      girada = false;
      desde = Date.now();
      error = "";
    } catch (e) {
      error = String(e);
    }
    resumen = await api.srs.resumen(repaso.reloj()).catch(() => null);
    const p = cola?.cuenta;
    if (p) repaso.pendientes = p.nuevas + p.aprendiendo + p.repaso;
    // Si solo quedan tarjetas en aprendizaje para más tarde, volver a mirar cuando entren en el adelanto.
    clearTimeout(espera);
    if (viva && cola && !cola.tarjeta && cola.proxima) {
      const ms = (cola.proxima - repaso.opciones.adelanto) * 1000 - Date.now();
      espera = setTimeout(() => cargar(), Math.max(ms, 1000));
    }
  }

  async function responder(boton: 1 | 2 | 3) {
    const t = cola?.tarjeta;
    if (!t || !girada || ocupado) return;
    ocupado = true;
    dominada = null;
    try {
      await cargar(api.srs.responder(t.id, boton, repaso.reloj(), Date.now() - desde));
    } finally {
      ocupado = false;
    }
  }

  async function deshacer() {
    if ((!dominada && !cola?.hay_deshacer) || ocupado) return;
    ocupado = true;
    try {
      if (dominada) return await devolver(dominada);
      await cargar(api.srs.deshacer(repaso.reloj()));
    } finally {
      ocupado = false;
    }
  }

  function enEdicion(el: EventTarget | null) {
    const e = el as HTMLElement | null;
    return !!e && (e.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(e.tagName));
  }

  function teclado(e: KeyboardEvent) {
    if ((e.target as Element | null)?.closest?.("dialog, .aviso-breve") || enEdicion(e.target) || e.altKey || e.metaKey) return;
    if (e.ctrlKey) {
      if (e.key.toLowerCase() === "z" && !e.shiftKey) {
        e.preventDefault();
        deshacer();
      }
      return;
    }
    if (!cola?.tarjeta || e.repeat) return;
    if (e.key === " " || e.code === "Space") {
      e.preventDefault();
      // Que Espacio no pulse también el botón que tenga el foco.
      (document.activeElement as HTMLElement | null)?.blur();
      if (!girada) girada = true;
      else responder(3);
    } else if (girada && (e.key === "1" || e.key === "2" || e.key === "3")) {
      e.preventDefault();
      responder(Number(e.key) as 1 | 2 | 3);
    }
  }

  async function dominar(lema: string) {
    if (dominadas.tiene(lema)) return;
    await dominadas.toggle(lema);
    dominada = lema;
    avisos.mostrar(`«${lema}» está dominada y sale del repaso.`, () => devolver(lema));
    await cargar();
  }

  async function devolver(lema: string) {
    if (dominada === lema) dominada = null;
    avisos.cerrar();
    if (dominadas.tiene(lema)) await dominadas.toggle(lema);
    if (viva) await cargar();
  }

  /** La frase de la historia con la forma marcada. */
  function partes(frase: string, forma?: string | null): [string, string, string] {
    const i = forma ? frase.indexOf(forma) : -1;
    return i < 0 || !forma ? [frase, "", ""] : [frase.slice(0, i), forma, frase.slice(i + forma.length)];
  }

  const t = $derived(cola?.tarjeta ?? null);
  const vacio = $derived(resumen != null && resumen.total === 0);
  const aciertos = $derived(resumen && resumen.revisiones_7d ? Math.round((resumen.aciertos_7d / resumen.revisiones_7d) * 100) : null);
  const vuelve = $derived(cola?.proxima ? Math.max(0, cola.proxima - Math.floor(ahora / 1000)) : null);
</script>

<svelte:window onkeydown={teclado} />

<div class="toolbar">
  <div>
    <h1>Repaso</h1>
    <p class="sub">Las palabras que mandas desde las historias y el vocabulario, con el planificador de Anki por defecto. <kbd>Espacio</kbd> gira la carta; <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> responden.</p>
  </div>
  {#if cola}
    <div class="cuenta" aria-label="Quedan hoy">
      <span class="c-nueva" title="Nuevas">{cola.cuenta.nuevas}</span>
      <span class="c-apr" title="Aprendiendo">{cola.cuenta.aprendiendo}</span>
      <span class="c-rep" title="Repaso">{cola.cuenta.repaso}</span>
    </div>
  {/if}
</div>

{#if error}<p class="error">{error}</p>{/if}

<div class="layout">
  <section class="zona" data-zona="Repaso">
    {#if !cola}
      <p class="sub">Cargando…</p>
    {:else if t}
      {@const [antes, forma, despues] = partes(t.frase ?? "", t.forma)}
      <div class="card carta">
        <div class="cara">
          <div class="palabra" lang={curso.lang}>{t.lema}</div>
          {#if t.frase}<p class="frase" lang={curso.lang}>{antes}<mark>{forma}</mark>{despues}</p>{/if}
        </div>
        {#if girada}
          <hr />
          <div class="dorso">
            <div class="es">{t.es}</div>
            {#if t.forma && t.forma_es && t.forma !== t.lema}
              <p class="aqui">aquí: <i lang={curso.lang}>{t.forma}</i> → {t.forma_es}{t.gram ? ` (${t.gram})` : ""}</p>
            {:else if t.gram}
              <p class="aqui">{t.gram}</p>
            {/if}
            {#if t.frase_es}<p class="frase-es">{t.frase_es}</p>{/if}
            <div class="meta">
              {#if t.dia}<a class="chip" href="/dia/{t.dia}">Día {t.dia}</a>{/if}
              {#if t.sanguijuela}<span class="chip sang" title="{t.fallos} fallos. Anki la marca y la deja en el repaso.">Sanguijuela · {t.fallos} fallos</span>{/if}
              <button class="chip" onclick={() => dominar(t.lema)}>Ya la domino</button>
            </div>
          </div>
        {/if}
      </div>

      <div class="respuestas">
        {#if !girada}
          <button class="btn primary mostrar" onclick={() => (girada = true)}>Mostrar respuesta <kbd>Espacio</kbd></button>
        {:else}
          {#each BOTONES as b, i}
            <div class="opcion">
              <span class="espera">{cola.previsto ? formatoEspera(cola.previsto[i]) : ""}</span>
              <button class="btn resp {b.clase}" onclick={() => responder(b.n)}>{b.nombre} <kbd>{b.n}</kbd></button>
            </div>
          {/each}
        {/if}
      </div>
    {:else if vacio}
      <div class="card fin">
        <h2>Aún no hay palabras en el repaso</h2>
        <p>Haz clic en una palabra de la historia y pulsa <b>Repasar</b>, o añade el vocabulario del día desde la lista de palabras. También puedes mandarlas desde <a href="/vocabulario">Vocabulario</a>.</p>
      </div>
    {:else}
      <div class="card fin">
        <h2>Has terminado por hoy</h2>
        {#if vuelve != null}
          <p>Quedan tarjetas en aprendizaje. Vuelven en {formatoEspera(vuelve)}; esta pantalla las enseña sola cuando toquen.</p>
        {:else}
          <p>Mañana habrá más. El día de repaso empieza a las {repaso.opciones.hora_corte}:00.</p>
        {/if}
      </div>
    {/if}

    {#if dominada || cola?.hay_deshacer}
      <button class="deshacer" onclick={deshacer}>{dominada ? `Devolver «${dominada}» al repaso` : "Deshacer la última respuesta"} <kbd>Ctrl</kbd>+<kbd>Z</kbd></button>
    {/if}
  </section>

  {#if resumen && resumen.total}
    <aside class="card lado">
      <h3>Tu mazo</h3>
      <dl>
        <dt>Palabras</dt><dd>{resumen.total}</dd>
        <dt>Nuevas</dt><dd>{resumen.nuevas}</dd>
        <dt>Aprendiendo</dt><dd>{resumen.aprendiendo}</dd>
        <dt>En repaso</dt><dd>{resumen.repaso}</dd>
        <dt>Maduras (21 d o más)</dt><dd>{resumen.maduras}</dd>
        <dt>Aciertos, 7 días</dt><dd>{aciertos == null ? "—" : `${aciertos} %`}</dd>
      </dl>
      {#if resumen.para_dominar.length}
        <h3>Listas para dominar</h3>
        <p class="note">Llevan 21 días o más entre repasos. Si las tienes, márcalas como dominadas: salen del repaso y de las listas de días siguientes.</p>
        {#each resumen.para_dominar as p (p.lema)}
          <div class="fila">
            <div><b lang={curso.lang}>{p.lema}</b><span>{p.es} · {p.intervalo} d</span></div>
            <button class="btn" onclick={() => dominar(p.lema)}>Ya la domino</button>
          </div>
        {/each}
      {/if}
      {#if resumen.sanguijuelas.length}
        <h3>Sanguijuelas</h3>
        <p class="note">Las que más fallas. Van en el JSON de respuestas para que la historia siguiente las use.</p>
        <p lang={curso.lang}>{resumen.sanguijuelas.join(", ")}</p>
      {/if}
    </aside>
  {/if}
</div>

<style>
  .toolbar { display: flex; justify-content: space-between; align-items: flex-start; gap: 16px; }
  .toolbar .sub { max-width: 68ch; }
  .cuenta { display: flex; gap: 12px; font-weight: 700; font-size: 18px; font-variant-numeric: tabular-nums; padding-top: 6px; }
  .c-nueva { color: #2f6fb4; }
  .c-apr { color: var(--bad); }
  .c-rep { color: var(--ok); }
  :global([data-theme="dark"]) .c-nueva { color: #82b4ea; }
  .layout { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 28px; align-items: start; }
  .zona { max-width: 680px; }
  .carta { text-align: center; padding: 34px 28px; min-height: 220px; }
  .palabra { font-family: var(--read); font-size: 40px; font-weight: 600; letter-spacing: -.01em; }
  .frase { font-family: var(--read); font-size: 19px; line-height: 1.6; color: var(--ink-2); margin: 14px auto 0; max-width: 52ch; }
  .frase mark { background: var(--mark); color: var(--mark-ink); border-radius: 3px; padding: 0 2px; }
  hr { border: 0; border-top: 1px solid var(--line); margin: 24px 0; }
  .es { font-size: 24px; font-weight: 600; }
  .aqui { color: var(--muted); margin: 6px 0 0; }
  .frase-es { font-family: var(--read); font-style: italic; color: var(--ink-2); margin: 14px auto 0; max-width: 52ch; }
  .meta { display: flex; gap: 8px; justify-content: center; flex-wrap: wrap; margin-top: 18px; }
  .meta .chip { text-decoration: none; cursor: pointer; padding: 4px 10px; }
  .sang { background: var(--bad-soft); color: var(--bad); }
  .respuestas { display: flex; gap: 12px; justify-content: center; margin: 18px 0 8px; min-height: 64px; align-items: flex-end; }
  .mostrar { padding: 10px 22px; }
  .mostrar kbd, .resp kbd { background: transparent; color: inherit; border-color: currentColor; }
  .opcion { display: flex; flex-direction: column; align-items: center; gap: 4px; }
  .espera { font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .resp { min-width: 120px; justify-content: center; }
  .resp.again { border-color: var(--bad); color: var(--bad); }
  .resp.hard { border-color: var(--warn); color: var(--warn); }
  .resp.good { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }
  .fin { text-align: center; padding: 34px 28px; }
  .fin h2 { font-family: var(--read); margin: 0 0 8px; }
  .fin a { color: var(--accent); }
  .deshacer { display: block; margin: 14px auto 0; background: none; border: 0; color: var(--muted); font-size: 13px; }
  .deshacer:hover { color: var(--ink); }
  .lado { position: sticky; top: 20px; }
  .lado h3:not(:first-child) { margin-top: 18px; }
  dl { display: grid; grid-template-columns: 1fr auto; gap: 6px 12px; margin: 0; font-size: 14px; }
  dt { color: var(--muted); }
  dd { margin: 0; font-weight: 600; font-variant-numeric: tabular-nums; text-align: right; }
  .fila { display: grid; grid-template-columns: 1fr auto; gap: 8px; align-items: center; padding: 6px 0; border-bottom: 1px solid var(--line); font-size: 14px; }
  .fila b { font-family: var(--read); font-weight: 600; }
  .fila span { color: var(--muted); display: block; font-size: 12px; }
  .fila .btn { padding: 4px 10px; font-size: 12px; }
  @media (max-width: 860px) {
    .layout { grid-template-columns: minmax(0, 1fr); }
    .lado { position: static; }
  }
</style>
