<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { api } from "#lib/api.ts";
  import { banderaDe } from "#lib/idiomas.ts";
  import Bandera from "#lib/components/Bandera.svelte";
  import type { Academia, Biblioteca } from "#lib/types.ts";

  let b = $state<Biblioteca | null>(null);
  let error = $state("");
  let aviso = $state("");
  let importando = $state(false);

  async function cargar() {
    try {
      b = await api.biblioteca();
      // Sin academias ni cursos que traer: directamente a crear una.
      if (api.enTauri && b.outputs && !b.academias.length && !b.por_importar.length) goto("/biblioteca/nueva");
    } catch (e) {
      error = String(e);
    }
  }
  onMount(cargar);

  const banderas = (a: Academia) => a.banderas ?? { origen: banderaDe(a.origen.codigo), objetivo: banderaDe(a.objetivo.codigo) };

  async function entrar(a: Academia) {
    error = "";
    if (a.estado === "montando") return goto(`/biblioteca/montaje?id=${a.id}`);
    if (a.estado === "nivel") return goto(`/biblioteca/nivel?id=${a.id}`);
    try {
      await api.abrirAcademia(a.id);
      // Recarga entera: el panel, el repaso y las dominadas son de la academia abierta.
      location.href = "/";
    } catch (e) {
      error = String(e);
    }
  }

  async function importar() {
    importando = true;
    error = aviso = "";
    try {
      const r = await api.importarCursos();
      aviso = r.map((x) => `${x.id}: ${x.archivos} archivos`).join(" · ");
      await cargar();
    } catch (e) {
      error = String(e);
    } finally {
      importando = false;
    }
  }

  async function elegirCarpeta() {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const r = await open({ directory: true, title: "Carpeta outputs/ con tus academias" });
    if (typeof r !== "string") return;
    try {
      await api.fijarOutputs(r);
      await cargar();
    } catch (e) {
      error = String(e);
    }
  }

  const etiqueta = (a: Academia) =>
    a.estado === "montando" ? ["wait", "montándose"] : a.estado === "nivel" ? ["wait", "falta elegir nivel"] : a.dias ? ["ok", `${a.dias} ${a.dias === 1 ? "día" : "días"}`] : ["todo", "sin días aún"];
</script>

<header>
  <div class="brand"><span class="mark">LA</span>Language Academy</div>
</header>

<h1>Tus academias</h1>
<p class="sub">
  Cada carpeta de <code>outputs/</code> es una academia: <code>es-tr</code> es turco para quien habla español.
</p>

{#if error}<p class="error">{error}</p>{/if}

{#if b && !b.outputs && api.enTauri}
  <div class="card aviso">
    <p>No encuentro la carpeta <code>outputs/</code>. Elige dónde guardar tus academias (dentro del repositorio clonado, para que Claude encuentre las instrucciones).</p>
    <button class="btn primary" onclick={elegirCarpeta}>Elegir carpeta…</button>
  </div>
{/if}

{#if b?.por_importar.length}
  <div class="card aviso">
    <p>
      En el repositorio hay {b.por_importar.length === 1 ? "un curso" : `${b.por_importar.length} cursos`} que aún no están en <code>outputs/</code>:
      {b.por_importar.map((c) => `${c.nombre} (${c.id})`).join(", ")}. Se copian (el repositorio no cambia) y tu progreso de antes pasa a cada academia.
    </p>
    <button class="btn primary" onclick={importar} disabled={importando}>{importando ? "Copiando…" : "Traer a la biblioteca"}</button>
  </div>
{/if}
{#if aviso}<p class="ok">Copiado. {aviso}</p>{/if}

<div class="lib">
  {#each b?.academias ?? [] as a (a.id)}
    {@const f = banderas(a)}
    {@const [tipo, texto] = etiqueta(a)}
    <button class="acad" class:abierta={b?.abierta === a.id} onclick={() => entrar(a)}>
      <Bandera codigo={f.origen} titulo={a.origen.nombre} />
      <span class="down">↓</span>
      <Bandera codigo={f.objetivo} titulo={a.objetivo.nombre} />
      <span class="name">{a.nombre}</span>
      <span class="meta">{a.origen.nombre} → {a.objetivo.nombre}</span>
      {#if a.estado === "lista"}<span class="meta">{a.nivel.inicio} → {a.nivel.meta}</span>{/if}
      <span class="chip {tipo}">{texto}</span>
      <span class="path">outputs/{a.id}</span>
    </button>
  {/each}
  {#if api.enTauri}
    <a class="acad nueva" href="/biblioteca/nueva">
      <span class="plus">+</span>
      <span class="name">Crear nueva academia</span>
      <span class="meta">Claude la monta por ti</span>
    </a>
  {/if}
</div>

{#if b?.outputs}
  <p class="pie">
    Carpeta: <code>{b.outputs}</code>
    <button class="link" onclick={elegirCarpeta}>Cambiar</button>
    {#if b.academias.some((a) => a.importada_de)}
      · <button class="link" onclick={importar} disabled={importando}>Traer los días nuevos del repositorio</button>
    {/if}
  </p>
{/if}

<style>
  header { padding: 6px 0 26px; }
  .brand { font-weight: 700; display: flex; gap: 10px; align-items: center; }
  .mark { width: 28px; height: 28px; border-radius: 8px; background: var(--accent); color: var(--accent-ink); display: grid; place-items: center; font-size: 13px; }
  code { font-size: 13px; background: var(--surface-2); padding: 1px 5px; border-radius: 5px; }
  .aviso { margin-bottom: 18px; display: flex; gap: 16px; align-items: center; justify-content: space-between; flex-wrap: wrap; }
  .aviso p { margin: 0; flex: 1; min-width: 280px; }
  .ok { color: var(--ok); }
  .lib { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 18px; }
  .acad { background: var(--surface); border: 1px solid var(--line); border-radius: 16px; padding: 20px 16px; box-shadow: var(--shadow); display: flex; flex-direction: column; align-items: center; gap: 6px; text-align: center; text-decoration: none; color: inherit; transition: transform .12s, border-color .12s; }
  .acad:hover { transform: translateY(-2px); border-color: var(--accent); }
  .acad.abierta { border-color: var(--accent); }
  .down { font-size: 22px; color: var(--muted); line-height: 1; }
  .name { font-weight: 700; margin-top: 8px; }
  .meta { font-size: 13px; color: var(--muted); }
  .path { font-size: 12px; color: var(--muted); font-family: ui-monospace, monospace; }
  .nueva { border-style: dashed; justify-content: center; min-height: 280px; background: transparent; box-shadow: none; }
  .plus { width: 64px; height: 64px; border-radius: 50%; display: grid; place-items: center; font-size: 34px; background: var(--accent-soft); color: var(--accent); }
  .pie { margin-top: 28px; color: var(--muted); font-size: 13px; }
  .link { background: none; border: 0; color: var(--accent); font-weight: 600; padding: 0 4px; font-size: 13px; }
  @media (prefers-reduced-motion: reduce) { .acad { transition: none; } .acad:hover { transform: none; } }
</style>
