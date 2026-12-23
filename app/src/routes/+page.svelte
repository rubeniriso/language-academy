<script lang="ts">
  import { onMount } from "svelte";
  import { api, etiquetaDia, rutaDia } from "#lib/api.ts";
  import { dominadas } from "#lib/dominadas.svelte.ts";
  import { repaso } from "#lib/repaso.svelte.ts";
  import { curso } from "#lib/curso.svelte.ts";
  import { saludo } from "#lib/idiomas.ts";
  import type { Resumen } from "#lib/srs.ts";
  import type { DiaResumen, Gramatica, Progreso } from "#lib/types.ts";

  let prog = $state<Progreso | null>(null);
  let dias = $state<DiaResumen[]>([]);
  let gram = $state<Gramatica | null>(null);
  let error = $state("");
  let listo = $state(false);
  let mazo = $state<Resumen | null>(null);

  onMount(async () => {
    try {
      [prog, dias] = await Promise.all([api.progreso(), api.dias()]);
      listo = true;
      gram = await api.gramatica().catch(() => null);
      await repaso.cargar();
      mazo = await api.srs.resumen(repaso.reloj()).catch(() => null);
    } catch (e) {
      error = String(e);
    }
  });

  const escala = $derived(prog?.progreso?.escala ?? ["desconocido", "difícil", "medio", "fácil", "dominado"]);
  // Puntos en el orden de los focos de programa/estado.json; los que falten, al final.
  const puntos = $derived.by(() => {
    const p = prog?.progreso?.puntos ?? {};
    const orden = prog?.estado?.focos_restantes ?? [];
    const ks = [...orden.filter((k) => k in p), ...Object.keys(p).filter((k) => !orden.includes(k))];
    return ks.map((k) => ({ k, nivel: escala.indexOf(p[k]) }));
  });
  const fallos = $derived(Object.entries(prog?.fallos ?? {}).sort((a, b) => b[1] - a[1]));
  const maxFallo = $derived(Math.max(1, ...fallos.map((f) => f[1])));
  const frases = $derived(prog?.estado?.frases_escritas ?? 0);
  const meta = $derived(prog?.estado?.frases_meta ?? 1000);
  const ultimo = $derived(dias[0]);
  const notas = $derived(dias.map((d) => d.nota).filter((x): x is number => x != null));
  const media = $derived(notas.length ? notas.reduce((a, b) => a + b, 0) / notas.length : null);
  const pendientes = $derived(mazo ? mazo.pendientes.nuevas + mazo.pendientes.aprendiendo + mazo.pendientes.repaso : 0);
  const aciertos = $derived(mazo?.revisiones_7d ? Math.round((mazo.aciertos_7d / mazo.revisiones_7d) * 100) : null);
  const temaDe = $derived(new Map((gram?.temas ?? []).filter((t) => t.foco).reverse().map((t) => [t.foco!, t.id])));
</script>

<h1><span lang={curso.lang}>{saludo(curso.lang)}</span>{curso.alumno ? `, ${curso.alumno}` : ""}</h1>
<p class="sub">
  {curso.datos.nivel.inicio} → {curso.datos.nivel.meta} · foco actual: <b>{prog?.estado?.foco_drill ?? "…"}</b>
  {#if prog?.progreso?.puntos && prog.estado}({prog.progreso.puntos[prog.estado.foco_drill] ?? "—"}){/if}
</p>

{#if error}<p class="error">{error}</p>{:else if !listo}<p class="sub">Cargando…</p>{/if}

{#if listo}
<div class="grid4">
  <div class="card tile"><div class="num">{dias.length}</div><div class="lbl">{dias.length === 1 ? "Día escrito" : "Días escritos"}</div></div>
  <div class="card tile"><div class="num">{media == null ? "—" : media.toLocaleString("es-ES", { maximumFractionDigits: 1 })}</div><div class="lbl">{media == null ? "Nota media · aún no hay correcciones" : `Nota media · ${notas.length} ${notas.length === 1 ? "día corregido" : "días corregidos"}`}</div></div>
  <div class="card tile">
    <div class="num">{frases} / {meta}</div><div class="lbl">Frases de historia</div>
    <div class="bar" role="progressbar" aria-valuenow={frases} aria-valuemax={meta}><i style="width:{Math.min(100, (frases / meta) * 100)}%"></i></div>
  </div>
  <div class="card tile"><div class="num">{dominadas.lemas.size}</div><div class="lbl">Palabras dominadas</div></div>
</div>

<div class="grid2">
  <div class="card">
    <h3>Nivel por punto de gramática</h3>
    <div class="levels">
      {#each puntos as p}
        <div class="lv-row" title="{p.k}: {escala[p.nivel]}">
          {#if temaDe.get(p.k)}<a class="lnk" href="/gramatica/{temaDe.get(p.k)}">{p.k}</a>{:else}<span>{p.k}</span>{/if}
          <span class="lv-track">{#each [1, 2, 3, 4] as i}<i class={p.nivel >= i ? `f${Math.min(p.nivel, 4)}` : ""}></i>{/each}</span>
          <span class="lv-name">{escala[p.nivel] ?? "—"}</span>
        </div>
      {/each}
    </div>
    <div class="legend">desconocido <i style="background:var(--l0)"></i><i style="background:var(--l1)"></i><i style="background:var(--l2)"></i><i style="background:var(--l3)"></i><i style="background:var(--l4)"></i> dominado</div>
  </div>
  <div class="col">
    {#if mazo}
      <div class="card">
        <h3>Repaso</h3>
        {#if mazo.total}
          <p class="titulo">{pendientes ? `${pendientes} ${pendientes === 1 ? "tarjeta toca" : "tarjetas tocan"} hoy` : "Nada pendiente hoy"}</p>
          <p class="sub" style="margin-bottom:14px">{mazo.total} en el mazo · {mazo.maduras} maduras · aciertos de la semana: {aciertos == null ? "—" : `${aciertos} %`}</p>
          <a class="btn primary" href="/repaso">Repasar →</a>
        {:else}
          <p class="sub" style="margin-bottom:0">Aún no hay palabras. Haz clic en una palabra de la historia y pulsa «Repasar».</p>
        {/if}
      </div>
    {/if}
    {#if ultimo}
      <div class="card">
        <h3>Seguir donde lo dejaste</h3>
        <p class="titulo">Día {etiquetaDia(ultimo)} · {ultimo.titulo}</p>
        <p class="sub" style="margin-bottom:14px">{[ultimo.tipo, ultimo.tematica].filter(Boolean).join(" · ")}{ultimo.nota == null && ultimo.hechas ? ` · ${ultimo.hechas} de ${ultimo.total} respuestas` : ""}</p>
        <a class="btn primary" href={rutaDia(ultimo)}>{ultimo.nota == null && ultimo.hechas ? "Seguir" : "Abrir"} →</a>
      </div>
    {/if}
    <div class="card">
      <h3>Errores acumulados por tipo</h3>
      {#if fallos.every((f) => f[1] === 0)}
        <p class="note" style="margin:0">Todavía no hay correcciones. Los errores aparecerán aquí al importar la primera.</p>
      {:else}
        <div class="errs">
          {#each fallos as [k, n]}
            <div class="err-row" title="{k}: {n}"><span>{k}</span><span class="bar"><i style="width:{(n / maxFallo) * 100}%"></i></span><b>{n}</b></div>
          {/each}
        </div>
      {/if}
    </div>
  </div>
</div>
{/if}

<style>
  .grid4 { display: grid; grid-template-columns: repeat(4, 1fr); gap: 16px; }
  .grid2 { display: grid; grid-template-columns: 1.3fr 1fr; gap: 16px; margin-top: 16px; align-items: start; }
  .col { display: grid; gap: 16px; }
  .tile .num { font-size: 30px; font-weight: 700; letter-spacing: -.02em; }
  .tile .lbl { color: var(--muted); font-size: 13px; }
  .titulo { font-family: var(--read); font-size: 22px; margin: 0 0 4px; font-weight: 600; }
  .levels { display: grid; gap: 7px; }
  .lv-row { display: grid; grid-template-columns: 160px 1fr 86px; gap: 10px; align-items: center; font-size: 13px; }
  .lv-track { display: grid; grid-template-columns: repeat(4, 1fr); gap: 2px; }
  .lv-track i { height: 10px; border-radius: 3px; background: var(--l0); }
  .lv-track i.f1 { background: var(--l1); } .lv-track i.f2 { background: var(--l2); } .lv-track i.f3 { background: var(--l3); } .lv-track i.f4 { background: var(--l4); }
  .lv-name { color: var(--muted); text-align: right; }
  .lnk { text-decoration: none; }
  .lnk:hover { color: var(--accent); text-decoration: underline; }
  .legend { display: flex; gap: 4px; align-items: center; color: var(--muted); font-size: 12px; margin-top: 12px; }
  .legend i { width: 12px; height: 12px; border-radius: 3px; display: inline-block; }
  .errs { display: grid; gap: 8px; }
  .err-row { display: grid; grid-template-columns: 140px 1fr 24px; gap: 10px; align-items: center; font-size: 13px; }
  .err-row .bar { margin: 0; height: 10px; }
  .err-row .bar i { background: var(--l3); }
  @media (max-width: 860px) {
    .grid4 { grid-template-columns: repeat(2, 1fr); }
    .grid2 { grid-template-columns: minmax(0, 1fr); }
  }
</style>
