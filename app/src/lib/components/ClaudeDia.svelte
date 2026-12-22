<script lang="ts">
  // Panel de Claude en el paso «Corrección»: manda la hoja a Claude Code (el del equipo, sin API)
  // para que la corrija y escriba el día siguiente, con el modelo que se elija para la historia.
  import { onMount, tick } from "svelte";
  import { api, etiquetaDia, rutaDia } from "#lib/api.ts";
  import type { Correccion, DiaResumen, EstadoPedirDia, ModeloClaude } from "#lib/types.ts";

  let { dia, extra = null, foco, corr, respuestas, oncambio }: {
    dia: number;
    extra?: number | null;
    foco: string;
    corr: Correccion | null;
    /** El respuestas-dia-NN.json tal como se exporta. */
    respuestas: () => Promise<string>;
    oncambio: () => void;
  } = $props();

  // Los alias de Claude Code (claude.rs, MODELOS), no versiones: apuntan siempre a la última.
  const MODELOS: { id: ModeloClaude; nombre: string; que: string }[] = [
    { id: "opus", nombre: "Opus", que: "El equilibrado. Es el que Claude Code suele usar de serie." },
    { id: "sonnet", nombre: "Sonnet", que: "Más ligero, gasta menos de tu plan." },
    { id: "haiku", nombre: "Haiku", que: "El más rápido, para días sencillos." },
    { id: "fable", nombre: "Fable", que: "El más capaz. Según tu plan, puede cobrarse aparte." },
  ];
  const nombreDe = (id: string | null | undefined) => MODELOS.find((m) => m.id === id)?.nombre ?? "Claude";
  const guardado = localStorage.getItem("ta-modelo");
  let modelo = $state<ModeloClaude>(MODELOS.find((m) => m.id === guardado)?.id ?? "opus");
  $effect(() => localStorage.setItem("ta-modelo", modelo));

  let e = $state<EstadoPedirDia | null>(null);
  let dias = $state<DiaResumen[]>([]);
  let siguiente = $state(true);
  let indicaciones = $state("");
  let error = $state("");
  let enviando = $state(false);
  let log: HTMLElement | undefined = $state();

  // Solo cuenta el trabajo de este día; el de otro día se ve como «ocupado».
  const mio = $derived(e && e.dia === dia && (e.extra ?? null) === (extra ?? null) ? e : null);
  const corriendo = $derived(mio?.corriendo ? mio : null);
  const ocupado = $derived(!!e?.corriendo && !mio);
  const fin = $derived(mio && !mio.corriendo ? mio.fin : null);

  /** El día que ya hay después de este, si lo hay: el que acaba de escribir Claude o el primero de los siguientes. */
  const escrito = $derived.by(() => {
    const n = mio?.nuevo;
    if (n) return dias.find((d) => d.dia === n.dia && (d.extra ?? null) === (n.extra ?? null)) ?? null;
    return dias.filter((d) => d.dia > dia).sort((a, b) => a.dia - b.dia || (a.extra ?? 0) - (b.extra ?? 0))[0] ?? null;
  });
  const sig = $derived(siguiente && !escrito);

  const cargarDias = () => api.dias().then((d) => (dias = d)).catch((x) => (error = String(x)));

  async function refrescar() {
    try {
      const antes = mio;
      e = await api.estadoPedirDia();
      // La corrección llega antes que la historia: se enseña en cuanto está.
      if (mio?.corregido && !antes?.corregido) oncambio();
      if (antes?.corriendo && mio && !mio.corriendo) await cargarDias();
      await tick();
      log?.scrollTo({ top: log.scrollHeight });
    } catch (x) {
      error = String(x);
    }
  }

  onMount(() => {
    cargarDias();
    refrescar();
    const t = setInterval(refrescar, 1500);
    return () => clearInterval(t);
  });

  async function pedir(corregir: boolean, conSiguiente: boolean) {
    error = "";
    enviando = true;
    try {
      await api.pedirDia(dia, extra, await respuestas(), corregir, conSiguiente, indicaciones, conSiguiente ? modelo : null);
      await refrescar();
    } catch (x) {
      error = String(x);
    } finally {
      enviando = false;
    }
  }

  const VERBOS: Record<string, string> = { Read: "Lee", Write: "Escribe", Edit: "Cambia", Glob: "Busca archivos", Grep: "Busca", WebSearch: "Busca en la web:", WebFetch: "Consulta" };
  /** Lo último que ha hecho Claude, en una línea legible. */
  const ahora = $derived.by(() => {
    const l = corriendo?.lineas.findLast((x) => !/^(\$|!|Claude )/.test(x));
    if (!l) return "Empezando…";
    const [v, ...resto] = l.split(" ");
    return VERBOS[v] ? `${VERBOS[v]} ${resto.join(" ")}` : l;
  });
  const titulo = $derived(
    corriendo ? (corriendo.fase === "corregir" ? "Claude está corrigiendo" : `Claude está escribiendo el día ${dia + 1}`)
    : !corr ? "Pedir a Claude"
    : escrito ? `El día ${etiquetaDia(escrito)} está listo`
    : `Siguiente: día ${dia + 1}`,
  );
</script>

{#snippet registro(lineas: string[])}
  <details><summary>Ver registro</summary><div class="log" bind:this={log}>{#each lineas as l}<div class:err={l.startsWith("!")}>{l}</div>{/each}</div></details>
{/snippet}

{#snippet paso(estado: "hecho" | "ahora" | "luego", nombre: string, detalle: string)}
  <li class={estado} aria-current={estado === "ahora" ? "step" : undefined}>
    <span class="punto" aria-hidden="true">{estado === "hecho" ? "✓" : ""}</span>
    <div><b>{nombre}</b><span class="det">{detalle}</span></div>
  </li>
{/snippet}

{#snippet elegirModelo()}
  <fieldset>
    <legend>Modelo para la historia</legend>
    {#each MODELOS as m}
      <label class="modelo" class:on={modelo === m.id}>
        <input type="radio" name="modelo" value={m.id} bind:group={modelo} />
        <span><b>{m.nombre}</b><span class="det">{m.que}</span></span>
      </label>
    {/each}
  </fieldset>
{/snippet}

{#snippet pedirIndicaciones(ejemplo: string)}
  <label class="ind">Indicaciones <textarea bind:value={indicaciones} rows="2" placeholder="Opcional. Por ejemplo: {ejemplo}"></textarea></label>
{/snippet}

<section class="card panel" data-zona="Pedir a Claude">
  <h2 aria-live="polite">{titulo}</h2>

  {#if corriendo}
    <ol>
      {@render paso("hecho", "Hoja guardada", "En la carpeta de la academia")}
      {#if corriendo.corregir}
        {#if corriendo.fase === "corregir"}
          {@render paso("ahora", `Corrigiendo el día ${etiquetaDia({ dia, extra })}`, ahora)}
        {:else}
          {@render paso("hecho", `Día ${etiquetaDia({ dia, extra })} corregido`, "Ya puedes leer la corrección")}
        {/if}
      {/if}
      {#if corriendo.siguiente}
        {#if corriendo.fase === "escribir"}
          {@render paso("ahora", `Escribiendo con ${nombreDe(corriendo.modelo)}`, ahora)}
        {:else}
          {@render paso("luego", `Escribir el día ${dia + 1}`, `Con ${nombreDe(corriendo.modelo)}`)}
        {/if}
      {/if}
    </ol>
    {@render registro(corriendo.lineas)}
    <div class="pie">
      <button class="btn" onclick={() => api.cancelarPedirDia().then(refrescar)}>Cancelar</button>
      {#if corriendo.fase === "escribir"}<span class="det">Si cancelas, la corrección se queda.</span>{/if}
    </div>
  {:else}
    {#if fin && !fin.ok}
      <div class="fallo" role="status">
        <b>{fin.cancelado ? "Cancelado." : "Claude se ha parado."}</b> Lo ya escrito se queda y puedes volver a pedirlo.
        {#if fin.resultado}<p>{fin.resultado}</p>{/if}
      </div>
    {:else if fin?.ok && mio?.siguiente && !mio.nuevo}
      <div class="fallo" role="status"><b>Claude ha terminado</b>, pero no veo un día nuevo en la academia.{#if fin.resultado}<p>{fin.resultado}</p>{/if}</div>
    {:else if fin?.ok && mio?.corregir && !mio.corregido}
      <div class="fallo" role="status"><b>Claude ha terminado</b>, pero no ha dejado la corrección donde la app la lee.{#if fin.resultado}<p>{fin.resultado}</p>{/if}</div>
    {/if}

    {#if corr && escrito}
      <div>
        <p class="nuevo">{escrito.titulo}</p>
        <p class="det">{[escrito.tipo, escrito.frases ? `${escrito.frases} frases` : "", escrito.foco ? `foco: ${escrito.foco}` : ""].filter(Boolean).join(" · ")}</p>
        {#if mio?.nuevo && mio.modelo}<p class="det">Escrito con {nombreDe(mio.modelo)}</p>{/if}
      </div>
      <a class="btn primary" href={rutaDia(escrito)}>Abrir el día {etiquetaDia(escrito)}</a>
    {:else if corr}
      {#if corr.siguiente_foco}
        <p class="txt">{#if corr.siguiente_foco === foco}Se repite el foco <b>{foco}</b>.{:else}El foco pasa a <b>{corr.siguiente_foco}</b>.{/if}</p>
      {/if}
      {@render elegirModelo()}
      {@render pedirIndicaciones("que sea la mitad de larga.")}
      <button class="btn primary" disabled={ocupado || enviando} onclick={() => pedir(false, true)}>Escribir el día {dia + 1} con {nombreDe(modelo)}</button>
    {:else}
      <p class="txt">{escrito ? "Corrige la hoja con las reglas de la academia y deja la corrección aquí." : `Primero corrige la hoja. Después puede escribir el día ${dia + 1} con lo que hayas fallado.`}</p>
      {#if !escrito}
        <label class="check"><input type="checkbox" bind:checked={siguiente} /> Escribir también el día {dia + 1}</label>
      {/if}
      {#if sig}{@render elegirModelo()}{/if}
      {@render pedirIndicaciones(sig ? "que la historia sea la mitad de larga." : "explica más los fallos de vocales.")}
      <div class="pie">
        <button class="btn primary" disabled={ocupado || enviando} onclick={() => pedir(true, sig)}>{sig ? `Corregir y escribir el día ${dia + 1}` : "Corregir"}</button>
        <span class="det">Tarda unos minutos y cuenta como uso de tu suscripción.</span>
      </div>
    {/if}

    {#if ocupado}<p class="note">Claude está con el día {etiquetaDia({ dia: e!.dia, extra: e!.extra })}. Espera a que termine.</p>{/if}
    {#if fin && mio}{@render registro(mio.lineas)}{/if}
    {#if corr}<button class="link" disabled={ocupado || enviando} onclick={() => pedir(true, false)}>Volver a corregir el día {etiquetaDia({ dia, extra })}</button>{/if}
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
</section>

<style>
  .panel { padding: 20px; display: grid; gap: 18px; }
  h2 { font-size: 17px; margin: 0; }
  p { margin: 0; }
  .txt { color: var(--ink-2); }
  .txt b { color: var(--ink); }
  .det { display: block; color: var(--muted); font-size: 13px; line-height: 1.4; overflow-wrap: anywhere; }
  .check { display: flex; gap: 10px; align-items: center; font-weight: 600; cursor: pointer; }
  .check input { width: 17px; height: 17px; margin: 0; accent-color: var(--accent); }
  fieldset { border: 0; padding: 0; margin: 0; display: grid; gap: 6px; min-width: 0; }
  legend { font-weight: 600; font-size: 14px; padding: 0 0 8px; }
  .modelo { display: grid; grid-template-columns: 16px 1fr; gap: 10px; padding: 9px 12px; border: 1px solid var(--line); border-radius: 10px; cursor: pointer; }
  .modelo.on { border-color: var(--accent); background: var(--accent-soft); }
  .modelo b { font-weight: 600; }
  .modelo .det { color: var(--ink-2); }
  .modelo input { width: 16px; height: 16px; margin: 3px 0 0; accent-color: var(--accent); }
  .ind { display: grid; gap: 6px; font-weight: 600; font-size: 14px; }
  textarea { width: 100%; font: inherit; font-weight: 400; border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 9px; padding: 9px 11px; resize: vertical; }
  .btn { justify-content: center; }
  .pie { display: grid; gap: 8px; }
  ol { list-style: none; margin: 0; padding: 0; display: grid; gap: 16px; }
  li { display: grid; grid-template-columns: 20px minmax(0, 1fr); gap: 12px; }
  li b { font-weight: 600; line-height: 20px; }
  li.luego b { font-weight: 500; color: var(--muted); }
  .punto { width: 20px; height: 20px; border-radius: 50%; border: 2px solid var(--line); display: grid; place-items: center; font-size: 12px; font-weight: 700; }
  .hecho .punto { border: 0; background: var(--ok-soft); color: var(--ok); }
  .ahora .punto { border: 5px solid var(--accent); animation: late 1.6s ease-in-out infinite; }
  @keyframes late { 50% { opacity: .35; } }
  @media (prefers-reduced-motion: reduce) { .ahora .punto { animation: none; } }
  summary { color: var(--muted); font-size: 13px; cursor: pointer; }
  .log { font: 12px/1.7 ui-monospace, monospace; background: var(--surface-2); color: var(--ink-2); border-radius: 9px; padding: 10px 12px; margin-top: 8px; max-height: 260px; overflow-y: auto; overflow-wrap: anywhere; }
  .log .err { color: var(--bad); }
  .fallo { background: var(--surface-2); border-radius: 10px; padding: 12px 14px; font-size: 14px; }
  .fallo p { white-space: pre-wrap; color: var(--ink-2); font-size: 13px; margin-top: 6px; }
  .nuevo { font-family: var(--read); font-size: 22px; font-weight: 600; line-height: 1.3; margin-bottom: 6px; }
  .link { justify-self: start; border: 0; background: none; color: var(--ink-2); padding: 0; font-size: 13px; text-decoration: underline; text-underline-offset: 3px; }
  .link:disabled { opacity: .45; cursor: not-allowed; }
</style>
