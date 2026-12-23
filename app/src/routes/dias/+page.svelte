<script lang="ts">
  import { onMount } from "svelte";
  import { api, etiquetaDia, rutaDia } from "#lib/api.ts";
  import { fechaCorta } from "#lib/idioma.ts";
  import type { DiaResumen } from "#lib/types.ts";

  let dias = $state<DiaResumen[]>([]);
  let portadas = $state<Record<string, string>>({});
  let error = $state("");
  let listo = $state(false);

  onMount(async () => {
    try {
      dias = await api.dias();
      listo = true;
      for (const d of dias) if (d.portada) api.imagen(d.dia, d.portada, d.extra).then((u) => (portadas[rutaDia(d)] = u));
    } catch (e) {
      error = String(e);
    }
  });
</script>

<h1>Días</h1>
<p class="sub">Del más reciente al más antiguo</p>
{#if error}<p class="error">{error}</p>{/if}

<div class="days">
  {#each dias as d (`${d.dia}-${d.extra ?? 0}`)}
    <a class="card day" href={rutaDia(d)}>
      <div class="top"><span>Día {etiquetaDia(d)}{d.fecha ? ` · ${fechaCorta(d.fecha)}` : ""}</span>{#if d.nota != null}<span class="chip ok">Nota {d.nota.toLocaleString("es-ES", { maximumFractionDigits: 1 })}</span>{:else if d.hechas}<span class="chip todo">{d.hechas} de {d.total} respuestas</span>{:else}<span class="chip">Sin empezar</span>{/if}</div>
      {#if portadas[rutaDia(d)]}
        <div class="thumb" style="background-image:url({portadas[rutaDia(d)]})"></div>
      {:else}
        <div class="thumb ph">{etiquetaDia(d)}</div>
      {/if}
      <h4>{d.titulo}</h4>
      <div class="meta">{[d.tipo, d.tematica].filter(Boolean).join(" · ")}</div>
      {#if d.foco}<div class="meta muted">Foco: {d.foco}</div>{/if}
    </a>
  {:else}
    {#if !listo && !error}<p class="sub">Cargando los días…</p>{:else if !error}<p class="note">Aún no hay días en <code>dias/</code>.</p>{/if}
  {/each}
</div>

<style>
  .days { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 16px; }
  .day { display: flex; flex-direction: column; gap: 8px; text-decoration: none; color: inherit; transition: transform .12s, border-color .12s; }
  .day:hover { transform: translateY(-2px); border-color: var(--accent); }
  .top { display: flex; justify-content: space-between; align-items: center; color: var(--muted); font-size: 12px; font-weight: 600; letter-spacing: .04em; text-transform: uppercase; }
  .top .chip { text-transform: none; letter-spacing: 0; }
  h4 { margin: 0; font-family: var(--read); font-size: 22px; font-weight: 600; }
  .meta { color: var(--ink-2); font-size: 13px; }
  .muted { color: var(--muted); }
  .thumb { height: 120px; border-radius: 10px; background: var(--surface-2) center/cover no-repeat; }
  .thumb.ph { display: grid; place-items: center; font-family: var(--read); font-size: 40px; color: var(--muted); }
</style>
