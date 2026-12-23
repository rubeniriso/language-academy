<script lang="ts">
  import { curso } from "#lib/curso.svelte.ts";
  import { onDestroy } from "svelte";
  import Teclado from "#lib/components/Teclado.svelte";
  import { api } from "#lib/api.ts";
  import type { Bloque, BloqueEjercicios, Item } from "#lib/types.ts";
  import { componer, extraer, partir, type Huecos } from "#lib/huecos.ts";

  let {
    dia,
    extra = null,
    bloques,
    historia = [],
    respuestas = $bindable(),
    guardado = $bindable(""),
  }: { dia: number; extra?: number | null; bloques: BloqueEjercicios[]; historia?: Bloque[]; respuestas: Record<string, string>; guardado?: EstadoGuardado } = $props();

  // Comprensión: la historia, a la derecha de las preguntas, para tenerla a mano.
  const parrafos = $derived(historia.flatMap((b) => (b.tipo === "parrafo" ? [b.tokens.map((t) => t.t).join("")] : [])));

  type EstadoGuardado = "" | "guardando" | "guardado" | "error";
  // Lo que aún no está en disco, por id: con su temporizador, o parado si falló.
  const pendientes = new Map<string, { timer?: ReturnType<typeof setTimeout>; enviar: () => Promise<void> }>();
  let enCurso = 0;

  function guardar(id: string, valor: string, inmediato = false) {
    respuestas[id] = valor;
    clearTimeout(pendientes.get(id)?.timer);
    // El día se fija ahora: al cambiar de día, lo pendiente sigue siendo de este.
    const [d, x] = [dia, extra];
    const p = {
      timer: undefined as ReturnType<typeof setTimeout> | undefined,
      enviar: async () => {
        clearTimeout(p.timer);
        enCurso++;
        let fallo = false;
        try {
          await api.guardarRespuesta(d, id, valor, x);
          if (pendientes.get(id) === p) pendientes.delete(id);
        } catch {
          fallo = true;
        }
        enCurso--;
        if (fallo) guardado = "error";
        else if (!pendientes.size && !enCurso) guardado = "guardado";
      },
    };
    pendientes.set(id, p);
    guardado = "guardando";
    if (inmediato) p.enviar();
    else p.timer = setTimeout(p.enviar, 400);
  }

  /** Guarda ya lo que esté esperando; también sirve para reintentar lo que falló. */
  export function guardarTodo() {
    // Tras salir y volver a este paso ya no se sabe cuáles fallaron: se guardan todas.
    if (guardado === "error" && !pendientes.size) for (const [id, v] of Object.entries(respuestas)) guardar(id, v);
    return Promise.all([...pendientes.values()].map((p) => p.enviar()));
  }
  onDestroy(guardarTodo);

  let raiz: HTMLElement | undefined = $state();

  /** Intro pasa al campo siguiente y Mayús+Intro, al anterior. Cada grupo de opciones cuenta como un campo. */
  function alTeclear(e: KeyboardEvent) {
    const el = e.target as HTMLInputElement;
    if (e.key !== "Enter" || e.isComposing || el.tagName !== "INPUT" || !raiz) return;
    e.preventDefault();
    const campos = [...raiz.querySelectorAll<HTMLInputElement | HTMLSelectElement>("input, select")].filter((c) => {
      if (c.type !== "radio") return true;
      const grupo = [...raiz!.querySelectorAll<HTMLInputElement>(`input[name="${CSS.escape(c.name)}"]`)];
      return c === (grupo.find((g) => g.checked) ?? grupo[0]);
    });
    const i = campos.findIndex((c) => c === el || (el.type === "radio" && c.name === el.name));
    campos[i + (e.shiftKey ? -1 : 1)]?.focus();
  }

  // Transformación: lo escrito en cada hueco, por id. La frase entera va a `respuestas`.
  let huecos: Record<string, string[]> = $state({});

  function valoresHuecos(it: Item, h: Huecos): string[] | null {
    return huecos[it.id] ?? extraer(h, respuestas[it.id]);
  }

  function escribirHueco(it: Item, h: Huecos, i: number, valor: string) {
    const vals = [...(valoresHuecos(it, h) ?? h.pistas.map(() => ""))];
    vals[i] = valor;
    huecos[it.id] = vals;
    guardar(it.id, componer(h, vals));
  }

  // Paradigma: «kalkmak · ben» → filas por verbo, columnas por persona.
  function tablaParadigma(items: Item[]) {
    const verbos = new Map<string, Item[]>();
    for (const it of items) {
      const [v] = it.enunciado.split(" · ");
      if (!verbos.has(v)) verbos.set(v, []);
      verbos.get(v)!.push(it);
    }
    const personas = [...new Set(items.map((i) => i.enunciado.split(" · ")[1]))];
    return { verbos: [...verbos], personas };
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="hoja" bind:this={raiz} onkeydown={alTeclear} onfocusout={() => guardado === "guardando" && guardarTodo()}>
<div class="fijo"><Teclado {raiz} /></div>

{#each bloques as b}
  {@const conTexto = b.bloque === "comprension" && parrafos.length > 0}
  <section class="card bloque" class:con-texto={conTexto} data-zona={b.titulo}>
    <div class="preguntas">
    <h3>{b.titulo}</h3>
    {#if b.instruccion}<p class="instr">{b.instruccion}</p>{/if}

    {#if b.bloque === "paradigma"}
      {@const t = tablaParadigma(b.items)}
      <div class="paradigma" style="grid-template-columns: 120px repeat({t.personas.length}, 1fr)">
        <span></span>{#each t.personas as p}<span class="pers">{p}</span>{/each}
        {#each t.verbos as [verbo, items]}
          <span class="verbo">{verbo}</span>
          {#each items as it}
            <input lang={curso.lang} spellcheck="false" autocomplete="off" aria-label={it.enunciado} value={respuestas[it.id] ?? ""} oninput={(e) => guardar(it.id, e.currentTarget.value)} />
          {/each}
        {/each}
      </div>
    {:else if b.bloque === "comprension"}
      {#each b.items as it, i}
        <div class="mc">
          <div class="q">{i + 1}. {it.enunciado}</div>
          <div class="opts">
            {#each it.opciones ?? [] as op, j}
              {@const v = "abcdefgh"[j]}
              <label class:on={respuestas[it.id] === v}>
                <input type="radio" name={it.id} value={v} checked={respuestas[it.id] === v} onchange={() => guardar(it.id, v, true)} />
                {v}) {op}
              </label>
            {/each}
          </div>
        </div>
      {/each}
    {:else if b.bloque === "cierre"}
      <div class="cierre">
        {#each b.items as it}
          <label>
            <span>{it.enunciado}{it.max ? ` (sobre ${it.max})` : ""}</span>
            {#if it.opciones}
              <select value={respuestas[it.id] ?? ""} onchange={(e) => guardar(it.id, e.currentTarget.value, true)}>
                <option value="" disabled>Elige…</option>
                {#each it.opciones as op}<option>{op}</option>{/each}
              </select>
            {:else}
              <input type="number" min="0" max={it.max} step="0.5" value={respuestas[it.id] ?? ""} oninput={(e) => guardar(it.id, e.currentTarget.value)} />
            {/if}
          </label>
        {/each}
      </div>
    {:else}
      <div class="items" class:largo={b.bloque === "transformacion"}>
        {#each b.items as it}
          {@const h = b.bloque === "transformacion" && it.frase ? partir(it.frase) : null}
          {@const vals = h ? valoresHuecos(it, h) : null}
          {#if h && vals}
            <div class="item">
              <span class="q">{it.enunciado}</span>
              <div class="frase" lang={curso.lang}>
                {#each h.fijos as fijo, i}{fijo}{#if i < h.pistas.length}<input class="hueco" lang={curso.lang} spellcheck="false" autocomplete="off"
                      size={Math.max(h.pistas[i].length, 5) + 2} placeholder={h.pistas[i]} aria-label="Hueco {i + 1}: {h.pistas[i]}"
                      value={vals[i] ?? ""}
                      oninput={(e) => escribirHueco(it, h, i, e.currentTarget.value)} />{/if}{/each}
              </div>
            </div>
          {:else}
          <label class="item">
            <span class="q">{it.enunciado}</span>
            <input lang={curso.lang} spellcheck="false" autocomplete="off" value={respuestas[it.id] ?? ""} oninput={(e) => guardar(it.id, e.currentTarget.value)} />
          </label>
          {/if}
        {/each}
      </div>
    {/if}
    </div>
    {#if conTexto}
      <aside class="texto" lang={curso.lang} aria-label="Historia" data-zona="Historia">
        <h4>Historia</h4>
        {#each parrafos as p}<p>{p}</p>{/each}
      </aside>
    {/if}
  </section>
{/each}
</div>

<style>
  .fijo { margin-bottom: 14px; position: sticky; top: var(--pasos, 0px); z-index: 3; background: var(--bg); }
  /* Que el campo con el foco no quede debajo de las letras ni de la barra de abajo. */
  .hoja input, .hoja select { scroll-margin: calc(var(--pasos, 0px) + 80px) 0 110px; }
  .bloque { margin-bottom: 16px; max-width: 900px; }
  .bloque.con-texto { max-width: none; display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 28px; align-items: start; }
  .texto { position: sticky; top: calc(var(--pasos, 0px) + 60px); max-height: calc(100vh - var(--pasos, 0px) - 80px); overflow: auto; border-left: 1px solid var(--line); padding-left: 24px; font: calc(var(--lectura, 20px) * .8)/1.7 var(--read); color: var(--ink); }
  .texto h4 { font: 600 12px var(--ui); color: var(--muted); margin: 0 0 8px; }
  .texto p { margin: 0 0 .9em; }
  .bloque h3 { font-size: 16px; color: var(--ink); margin-bottom: 4px; }
  .instr { color: var(--muted); font-size: 13px; margin: 0 0 14px; }
  input, select { font: 15px var(--read); padding: 6px 9px; border-radius: 8px; border: 1px solid var(--line); background: var(--bg); color: var(--ink); width: 100%; }
  input:focus, select:focus { outline: 2px solid var(--accent); border-color: transparent; }
  .items { display: grid; grid-template-columns: repeat(2, 1fr); gap: 10px 28px; }
  .items.largo { grid-template-columns: 1fr; }
  .item { display: grid; grid-template-columns: 1fr 190px; gap: 10px; align-items: center; font-size: 14px; }
  .items.largo .item { grid-template-columns: 1fr; gap: 4px; }
  .q { color: var(--ink-2); }
  .frase { font: 17px/2.1 var(--read); color: var(--ink); }
  .frase .hueco { width: auto; display: inline-block; margin: 0 3px; padding: 2px 7px; font-size: 16px; }
  .frase .hueco::placeholder { color: var(--muted); opacity: 0.6; }
  .paradigma { display: grid; gap: 6px 8px; align-items: center; }
  .pers { color: var(--muted); font-size: 12px; text-align: center; }
  .verbo { font-family: var(--read); font-weight: 600; }
  .mc { margin-bottom: 14px; }
  .mc .q { font-family: var(--read); font-size: 16px; margin-bottom: 6px; color: var(--ink); }
  .opts { display: flex; gap: 8px; flex-wrap: wrap; }
  .opts label { border: 1px solid var(--line); border-radius: 8px; padding: 5px 12px; cursor: pointer; font-size: 14px; }
  .opts label.on { border-color: var(--accent); background: var(--accent-soft); color: var(--accent); font-weight: 600; }
  .opts label:focus-within { outline: 2px solid var(--accent); outline-offset: 2px; }
  .opts input { position: absolute; opacity: 0; width: 0; }
  .cierre { display: grid; grid-template-columns: 200px 1fr; gap: 16px; }
  @media (max-width: 860px) {
    .items { grid-template-columns: minmax(0, 1fr); }
    .bloque.con-texto { grid-template-columns: minmax(0, 1fr); }
    .texto { position: static; max-height: none; border-left: 0; padding-left: 0; }
    .paradigma { overflow-x: auto; }
  }
  .cierre label { display: grid; gap: 4px; font-size: 13px; color: var(--ink-2); }
</style>
