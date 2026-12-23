<script lang="ts">
  import { curso } from "#lib/curso.svelte.ts";
  import { onMount } from "svelte";
  import { api } from "#lib/api.ts";
  import { saludo } from "#lib/idiomas.ts";
  import { repaso } from "#lib/repaso.svelte.ts";
  import { TAMANOS, vista } from "#lib/vista.svelte.ts";
  import { OPCIONES_ANKI } from "#lib/srs.ts";

  let repo = $state<string | null>(null);
  let outputs = $state<string | null>(null);
  let msg = $state("");

  let nuevas = $state(OPCIONES_ANKI.nuevas_dia);
  let repasos = $state(OPCIONES_ANKI.repasos_dia);
  let msgRepaso = $state("");

  onMount(async () => {
    repo = await api.repo();
    outputs = (await api.biblioteca().catch(() => null))?.outputs ?? null;
    await repaso.cargar();
    nuevas = repaso.opciones.nuevas_dia;
    repasos = repaso.opciones.repasos_dia;
  });

  async function guardarRepaso(n = nuevas, r = repasos) {
    const ok = (x: number) => Number.isInteger(x) && x >= 0 && x <= 9999;
    if (!ok(n) || !ok(r)) return (msgRepaso = "Pon números enteros entre 0 y 9999.");
    await repaso.fijarOpciones({ ...repaso.opciones, nuevas_dia: n, repasos_dia: r });
    [nuevas, repasos] = [n, r];
    msgRepaso = "Guardado.";
  }

  async function elegir() {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const r = await open({ directory: true, title: "Carpeta outputs/ con tus academias" });
    if (typeof r !== "string") return;
    try {
      await api.fijarOutputs(r);
      outputs = r;
      msg = "Guardado. La biblioteca leerá las academias de ahí.";
    } catch (e) {
      msg = String(e);
    }
  }
</script>

<h1>Ajustes</h1>
<p class="sub">Cada academia guarda sus días y tu progreso en su carpeta de <code>outputs/</code>.</p>

<div class="card" style="max-width: 720px; margin-bottom: 16px">
  <h3>Academia</h3>
  <p><b>{curso.datos.nombre}</b>: aprendes <b>{curso.objetivo}</b> desde el <b>{curso.origen}</b>, de {curso.datos.nivel.inicio} a {curso.datos.nivel.meta}.</p>
  {#if repo}<p class="note">Carpeta: <code>{repo}</code>. Ahí están sus días, su gramática y tu progreso (<code>academia.db</code>).</p>{/if}
  <label class="nombre">Tu nombre, para el saludo del panel
    <input value={curso.alumno} autocomplete="off" oninput={(e) => curso.fijarAlumno(e.currentTarget.value)} />
  </label>
  <a class="btn" href="/biblioteca">Cambiar de academia</a>
</div>

<div class="card" style="max-width: 720px; margin-bottom: 16px">
  <h3>Lectura</h3>
  <fieldset>
    <legend>Tamaño de la letra de las historias</legend>
    {#each TAMANOS as t}
      <label class:on={vista.lectura === t.id}><input type="radio" name="lectura" value={t.id} checked={vista.lectura === t.id} onchange={() => vista.fijarLectura(t.id)} /> {t.nombre}</label>
    {/each}
  </fieldset>
  <p class="muestra" lang={curso.lang}>{saludo(curso.lang)}{curso.alumno ? `, ${curso.alumno}` : ""}</p>
  {#if api.enTauri}<p class="note">Para agrandar toda la app: <kbd>Ctrl</kbd> + <kbd>+</kbd>, <kbd>Ctrl</kbd> + <kbd>−</kbd> y <kbd>Ctrl</kbd> + <kbd>0</kbd>.</p>{/if}
</div>

<div class="card" style="max-width: 720px">
  <h3>Biblioteca</h3>
  {#if api.enTauri}
    <p>Las academias se leen de <code>{outputs ?? "(sin elegir)"}</code>.</p>
    <button class="btn" onclick={elegir}>Elegir otra carpeta…</button>
    <p class="note">También se puede fijar con la variable <code>LANGUAGE_ACADEMY_OUTPUTS</code>. Si la mueves, mueve también las academias: cada una lleva dentro su progreso.</p>
    {#if msg}<p class:error={!msg.startsWith("Guardado")}>{msg}</p>{/if}
  {:else}
    <p class="note">Modo navegador (desarrollo): se lee el repo desde el servidor de Vite y lo tuyo se guarda en el navegador.</p>
  {/if}
</div>

<div class="card" style="max-width: 720px; margin-top: 16px">
  <h3>Repaso</h3>
  <p class="note">Como Anki por defecto: pasos de 1 y 10 minutos, se gradúa a 1 día, facilidad inicial del 250 %, Hard × 1,2 y el día empieza a las 4:00. Aquí solo cambian los límites diarios.</p>
  <div class="limites">
    <label>Nuevas al día <input type="number" min="0" max="9999" bind:value={nuevas} /></label>
    <label>Repasos al día <input type="number" min="0" max="9999" bind:value={repasos} /></label>
    <button class="btn primary" onclick={() => guardarRepaso()}>Guardar</button>
    <button class="btn" onclick={() => guardarRepaso(OPCIONES_ANKI.nuevas_dia, OPCIONES_ANKI.repasos_dia)}>Valores de Anki (20 y 200)</button>
  </div>
  {#if msgRepaso}<p class:error={msgRepaso !== "Guardado."}>{msgRepaso}</p>{/if}
</div>

<style>
  .nombre { display: grid; gap: 4px; font-size: 13px; color: var(--ink-2); margin-bottom: 14px; max-width: 280px; }
  fieldset { border: 0; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 8px; }
  legend { padding: 0 0 8px; font-size: 13px; color: var(--ink-2); }
  fieldset label { display: flex; gap: 8px; align-items: center; border: 1px solid var(--line); border-radius: 9px; padding: 8px 12px; cursor: pointer; }
  fieldset label.on { border-color: var(--accent); background: var(--accent-soft); }
  fieldset input { flex: none; margin: 0; accent-color: var(--accent); }
  .muestra { font: var(--lectura, 20px)/1.75 var(--read); margin: 12px 0; }
  .limites { display: flex; gap: 10px; align-items: flex-end; flex-wrap: wrap; }
  .limites label { display: flex; flex-direction: column; gap: 4px; font-size: 13px; color: var(--ink-2); }
  .limites input { width: 120px; flex: none; }
  input { flex: 1; border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 9px; padding: 8px 12px; font: inherit; }
</style>
