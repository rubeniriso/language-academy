<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { api } from "#lib/api.ts";
  import Markdown from "#lib/components/Markdown.svelte";
  import type { Academia, Iceberg, PreguntaTest, ResultadoTest } from "#lib/types.ts";

  const id = page.url.searchParams.get("id") ?? "";
  let a = $state<Academia | null>(null);
  let ice = $state<Iceberg | null>(null);
  let escritura = $state<string | null>(null);
  let preguntas = $state<PreguntaTest[]>([]);
  let error = $state("");

  let paso = $state<"escritura" | "iceberg" | "test" | "resultado">("iceberg");
  let conocidos = $state<string[]>([]);
  let comodo = $state<string | null>(null);
  let respuestas = $state<(number | null | undefined)[]>([]);
  let q = $state(0);
  let resultado = $state<ResultadoTest | null>(null);
  let elegido = $state<string | null>(null);
  let guardando = $state(false);

  onMount(async () => {
    try {
      const b = await api.biblioteca();
      a = b.academias.find((x) => x.id === id) ?? null;
      [ice, escritura, { preguntas }] = await Promise.all([api.iceberg(id), api.textoAcademia(id, "escritura.md"), api.test(id)]);
      conocidos = ice.conocidos ?? [];
      comodo = ice.nivel_elegido ?? null;
      respuestas = preguntas.map(() => undefined);
      if (escritura) paso = "escritura";
    } catch (e) {
      error = String(e);
    }
  });

  const clave = (p: { id: string; foco?: string }) => p.foco ?? p.id;
  function alternar(k: string) {
    conocidos = conocidos.includes(k) ? conocidos.filter((x) => x !== k) : [...conocidos, k];
  }
  const anchos = [56, 66, 75, 83, 90, 96];
  const tonos = ["--ice-1", "--ice-2", "--ice-3", "--ice-4", "--ice-5", "--ice-6"];

  async function terminarTest() {
    try {
      resultado = await api.corregirTest(id, respuestas.map((r) => r ?? null));
      elegido = comodo ?? resultado.recomendado;
      paso = "resultado";
    } catch (e) {
      error = String(e);
    }
  }

  function saltarTest() {
    resultado = null;
    elegido = comodo ?? "A1";
    paso = "resultado";
  }

  async function empezar() {
    if (!elegido) return;
    guardando = true;
    try {
      await api.guardarNivel(id, conocidos, elegido, resultado);
      await api.abrirAcademia(id);
      location.href = "/";
    } catch (e) {
      error = String(e);
      guardando = false;
    }
  }

  const pregunta = $derived(preguntas[q]);
  const maxNivel = $derived(Math.max(1, ...(resultado?.niveles.map((n) => n.total) ?? [1])));
</script>

<a class="volver" href="/biblioteca">← Biblioteca</a>
{#if error}<p class="error">{error}</p>{/if}

{#if a && ice}
  {#if paso === "escritura" && escritura}
    <h1>Antes de empezar: la escritura</h1>
    <p class="sub">El {a.objetivo.nombre} no se escribe como el {a.origen.nombre}. Esto es lo que Claude recomienda.</p>
    <div class="card"><Markdown md={escritura} /></div>
    <div class="botones"><button class="btn primary" onclick={() => (paso = "iceberg")}>Seguir: ¿qué sé ya?</button></div>
  {:else if paso === "iceberg"}
    <h1>¿Hasta dónde llegas en {a.objetivo.nombre}?</h1>
    <p class="sub">Toca lo que reconoces. Luego toca la franja del nivel en el que te sientes cómodo. Lo que marques empieza en «medio»; lo que no, en «desconocido».</p>
    <div class="ice-wrap">
      <div class="iceberg">
        {#each ice.niveles as n, i}
          {@const top = i === 0 ? anchos[0] - 16 : anchos[i - 1]}
          {@const w = anchos[Math.min(i, 5)]}
          {@const inset = (w - top) / 2}
          {@const marcados = n.puntos.filter((p) => conocidos.includes(clave(p))).length}
          {#if i === 1}<div class="agua"><span>lo que se ve al empezar</span></div>{/if}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div
            class="banda"
            class:comodo={comodo === n.nivel}
            style:width="{w}%"
            style:background="var({tonos[Math.min(i, 5)]})"
            style:clip-path="polygon({(inset / w) * 100}% 0, {100 - (inset / w) * 100}% 0, 100% 100%, 0 100%)"
            style:padding-inline="calc({inset}% + 10px)"
            onclick={() => (comodo = n.nivel)}
          >
            <div class="lv">
              <b>{n.nivel}</b>
              <span>{n.equivalencia ? `${n.equivalencia} · ` : ""}{marcados}/{n.puntos.length}</span>
              {#if comodo === n.nivel}<span class="aqui">aquí me siento cómodo</span>{/if}
            </div>
            {#if n.descripcion}<div class="desc">{n.descripcion}</div>{/if}
            <div class="items">
              {#each n.puntos as p}
                <button
                  class="it"
                  class:k={conocidos.includes(clave(p))}
                  title={p.ejemplo ?? ""}
                  onclick={(e) => (e.stopPropagation(), alternar(clave(p)))}>{p.titulo}</button>
              {/each}
            </div>
          </div>
        {/each}
      </div>
      <div class="card lado">
        <h3>Lo que reconoces</h3>
        {#each ice.niveles as n}
          {@const pc = Math.round((n.puntos.filter((p) => conocidos.includes(clave(p))).length / Math.max(1, n.puntos.length)) * 100)}
          <div class="meter"><b>{n.nivel}</b><div class="bar"><i style:width="{pc}%"></i></div><span>{pc} %</span></div>
        {/each}
        <p class="mini">Tu nivel: <b>{comodo ?? "sin elegir"}</b></p>
        <button class="btn primary ancho" onclick={() => (paso = "test")}>Hacer el test de {preguntas.length} preguntas</button>
        <button class="btn ancho" onclick={saltarTest} disabled={!comodo}>Saltar el test</button>
      </div>
    </div>
  {:else if paso === "test" && pregunta}
    <div class="test">
      <h1>Test de lectura</h1>
      <p class="sub">Sin tiempo. Si no lo sabes, «No lo sé» cuenta mejor que adivinar.</p>
      <div class="prog">
        {#each preguntas as _, i}<button class:d={respuestas[i] !== undefined} class:c={i === q} onclick={() => (q = i)} aria-label="Pregunta {i + 1}"></button>{/each}
      </div>
      <div class="cabq"><b>Pregunta {q + 1} de {preguntas.length}</b><span class="chip">{pregunta.nivel}</span></div>
      <div class="lectura" lang={a.objetivo.codigo} dir={a.objetivo.direccion ?? "ltr"}>{pregunta.texto}</div>
      {#if pregunta.lectura}<div class="romaji">{pregunta.lectura}</div>{/if}
      <p class="preg">{pregunta.pregunta}</p>
      <div class="opts">
        {#each pregunta.opciones as o, k}
          <button class:sel={respuestas[q] === k} onclick={() => (respuestas[q] = k)} lang={a.objetivo.codigo}>{o}</button>
        {/each}
        <button class="nose" class:sel={respuestas[q] === null} onclick={() => (respuestas[q] = null)}>No lo sé</button>
      </div>
      <div class="nav">
        <button class="btn" disabled={q === 0} onclick={() => q--}>← Anterior</button>
        {#if q < preguntas.length - 1}
          <button class="btn primary" disabled={respuestas[q] === undefined} onclick={() => q++}>Siguiente →</button>
        {:else}
          <button class="btn primary" disabled={respuestas.some((r) => r === undefined)} onclick={terminarTest}>Ver mi resultado</button>
        {/if}
      </div>
    </div>
  {:else if paso === "resultado"}
    <h1>¿Dónde empiezas?</h1>
    {#if resultado}
      <p class="sub">Un nivel se supera con 3 de 4. El test recomienda empezar en el primero que no superas.</p>
      <div class="card barras">
        {#each resultado.niveles as n}
          <div><i style:height="{(n.aciertos / maxNivel) * 100}px" class:flojo={n.aciertos * 4 < n.total * 3}></i>{n.nivel} · {n.aciertos}/{n.total}</div>
        {/each}
      </div>
    {:else}
      <p class="sub">Sin test: empiezas en el nivel que elegiste en el iceberg.</p>
    {/if}
    <div class="eleccion">
      {#if comodo}
        <button class="card op" class:on={elegido === comodo} onclick={() => (elegido = comodo)}>
          <span class="chip">Tu elección en el iceberg</span><span class="big">{comodo}</span>
        </button>
      {/if}
      {#if resultado && resultado.recomendado !== comodo}
        <button class="card op" class:on={elegido === resultado.recomendado} onclick={() => (elegido = resultado!.recomendado)}>
          <span class="chip ok">Recomendación del test</span><span class="big">{resultado.recomendado}</span>
        </button>
      {/if}
      {#if !comodo && !resultado}<p>Vuelve al iceberg y elige un nivel.</p>{/if}
    </div>
    <p class="mini">Lo que marcaste empieza en «medio»; lo que no, en «desconocido». Los focos van desde lo que no conoces hasta dos niveles por encima.</p>
    <div class="botones">
      <button class="btn primary" disabled={!elegido || guardando} onclick={empezar}>{guardando ? "Guardando…" : `Empezar en ${elegido ?? "…"}`}</button>
      <button class="btn" onclick={() => (paso = "iceberg")}>Volver al iceberg</button>
    </div>
  {/if}
{/if}

<style>
  .volver { color: var(--muted); text-decoration: none; font-size: 13px; display: inline-block; margin-bottom: 14px; }
  .botones { display: flex; gap: 10px; margin-top: 18px; flex-wrap: wrap; }
  .mini { font-size: 13px; color: var(--muted); }
  .ancho { width: 100%; justify-content: center; margin-top: 8px; }

  .ice-wrap { display: grid; grid-template-columns: 1fr 260px; gap: 22px; align-items: start; }
  @media (max-width: 1000px) { .ice-wrap { grid-template-columns: 1fr; } }
  .iceberg {
    --ice-1: #f3f8fb; --ice-2: #dcebf3; --ice-3: #bcd7e6; --ice-4: #93bcd4; --ice-5: #6a9fbf; --ice-6: #4a7f9f;
    border-radius: 18px; padding: 18px 0 26px; border: 1px solid var(--line);
    background: linear-gradient(#eaf3f8, #cfe3ee 30%, #8fb4c9);
  }
  :global([data-theme="dark"]) .iceberg {
    --ice-1: #3a4a55; --ice-2: #34505f; --ice-3: #2e5568; --ice-4: #295a70; --ice-5: #245c75; --ice-6: #1f5a77;
    background: linear-gradient(#1b2328, #16242d 30%, #0f1a21);
  }
  .agua { border-top: 2px dashed rgba(60,110,140,.5); margin: 10px 0; position: relative; }
  .agua span { position: absolute; right: 12px; top: -20px; font-size: 11px; color: #4a7f9f; font-weight: 600; }
  .banda { margin: 0 auto 4px; padding-block: 10px 12px; cursor: pointer; color: #1d2125; }
  :global([data-theme="dark"]) .banda { color: #e7e4dd; }
  .banda.comodo { outline: 3px solid var(--accent); outline-offset: -3px; }
  .lv { display: flex; gap: 10px; align-items: baseline; justify-content: center; flex-wrap: wrap; margin-bottom: 4px; }
  .lv b { font-size: 16px; }
  .lv span { font-size: 12px; opacity: .8; }
  .lv .aqui { opacity: 1; font-weight: 700; background: var(--accent); color: var(--accent-ink); border-radius: 6px; padding: 1px 7px; }
  .desc { text-align: center; font-size: 12px; opacity: .8; margin-bottom: 6px; }
  .items { display: flex; flex-wrap: wrap; gap: 5px; justify-content: center; }
  .it { white-space: nowrap; border: 1px solid rgba(0,0,0,.12); background: rgba(255,255,255,.72); color: #1d2125; border-radius: 99px; padding: 2px 10px; font-size: 12.5px; }
  :global([data-theme="dark"]) .it { background: rgba(0,0,0,.25); border-color: rgba(255,255,255,.12); color: #e7e4dd; }
  .it.k { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }
  .it.k::before { content: "✓ "; }
  .lado h3 { margin-bottom: 8px; }
  .meter { display: grid; grid-template-columns: 30px 1fr 40px; gap: 8px; align-items: center; font-size: 13px; margin: 6px 0; }
  .meter .bar { margin: 0; }

  .test { max-width: 760px; }
  .prog { display: flex; gap: 3px; margin-bottom: 16px; }
  .prog button { flex: 1; height: 6px; border-radius: 3px; background: var(--surface-2); border: 0; padding: 0; }
  .prog button.d { background: var(--accent); }
  .prog button.c { background: var(--ink-2); }
  .cabq { display: flex; justify-content: space-between; align-items: center; }
  .lectura { font-family: var(--read); font-size: 21px; line-height: 1.9; background: var(--surface); border: 1px solid var(--line); border-radius: 14px; padding: 18px 22px; margin-top: 12px; }
  .romaji { color: var(--muted); font-size: 14px; margin-top: 6px; }
  .preg { font-weight: 600; margin: 18px 0 10px; }
  .opts { display: grid; gap: 8px; }
  .opts button { text-align: left; border: 1px solid var(--line); background: var(--surface); padding: 11px 14px; border-radius: 10px; }
  .opts button.sel { border-color: var(--accent); background: var(--accent-soft); }
  .opts .nose { color: var(--muted); }
  .nav { display: flex; justify-content: space-between; margin-top: 20px; }

  .barras { display: flex; gap: 10px; align-items: flex-end; max-width: 760px; margin-bottom: 18px; }
  .barras div { flex: 1; text-align: center; font-size: 12px; color: var(--muted); }
  .barras i { display: block; background: var(--accent); border-radius: 6px 6px 0 0; margin-bottom: 4px; min-height: 3px; }
  .barras i.flojo { opacity: .45; }
  .eleccion { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 300px)); gap: 16px; }
  .op { display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 24px; border-width: 2px; }
  .op.on { border-color: var(--accent); }
  .big { font-size: 44px; font-weight: 800; color: var(--accent); line-height: 1.1; }
</style>
