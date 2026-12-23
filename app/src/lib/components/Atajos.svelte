<script lang="ts">
  // Lista de atajos: Ctrl+? o el botón de la barra lateral. <dialog> ya atiende Esc y devuelve el foco.
  import { api } from "#lib/api.ts";

  let dialogo: HTMLDialogElement | undefined = $state();
  export function abrir() {
    if (!dialogo?.open) dialogo?.showModal();
  }

  const GRUPOS: { titulo: string; atajos: [string[], string][] }[] = [
    {
      titulo: "En toda la app",
      atajos: [
        [["Ctrl", "F"], "Buscar en la página"],
        [["Ctrl", ","], "Abrir Ajustes"],
        [["Ctrl", "?"], "Ver esta lista"],
        ...(api.enTauri ? ([[["Ctrl", "+"], "Agrandar"], [["Ctrl", "−"], "Reducir"], [["Ctrl", "0"], "Volver al tamaño normal"]] as [string[], string][]) : []),
      ],
    },
    {
      titulo: "Historia",
      atajos: [
        [["Intro"], "Abrir la ficha de la palabra con el foco"],
        [["Esc"], "Cerrar la ficha"],
      ],
    },
    {
      titulo: "Ejercicios",
      atajos: [
        [["Intro"], "Hueco siguiente"],
        [["Mayús", "Intro"], "Hueco anterior"],
      ],
    },
    {
      titulo: "Repaso",
      atajos: [
        [["Espacio"], "Girar la carta; después, Good"],
        [["1"], "Again"],
        [["2"], "Hard"],
        [["3"], "Good"],
        [["Ctrl", "Z"], "Deshacer lo último"],
      ],
    },
  ];
</script>

<dialog bind:this={dialogo} aria-labelledby="atajos-titulo" onclick={(e) => e.target === dialogo && dialogo?.close()}>
  <div class="cuerpo">
    <header>
      <h2 id="atajos-titulo">Atajos de teclado</h2>
      <button class="btn" onclick={() => dialogo?.close()}>Cerrar</button>
    </header>
    <div class="grupos">
      {#each GRUPOS as g}
        <section>
          <h3>{g.titulo}</h3>
          <dl>
            {#each g.atajos as [teclas, que]}
              <div><dt>{que}</dt><dd>{#each teclas as t, i}{i ? " + " : ""}<kbd>{t}</kbd>{/each}</dd></div>
            {/each}
          </dl>
        </section>
      {/each}
    </div>
  </div>
</dialog>

<style>
  dialog { border: 1px solid var(--line); border-radius: 14px; background: var(--surface); color: var(--ink); padding: 0; width: min(680px, calc(100vw - 32px)); max-height: calc(100vh - 48px); }
  dialog::backdrop { background: rgba(0, 0, 0, .45); }
  .cuerpo { padding: 20px 24px 24px; }
  header { display: flex; justify-content: space-between; align-items: center; gap: 12px; margin-bottom: 16px; }
  h2 { font-size: 20px; margin: 0; }
  h3 { font-size: 14px; margin: 0 0 8px; }
  .grupos { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 22px 32px; }
  dl { margin: 0; display: grid; gap: 7px; font-size: 14px; }
  dl div { display: flex; justify-content: space-between; gap: 12px; }
  dt { color: var(--ink-2); }
  dd { margin: 0; white-space: nowrap; }
</style>
