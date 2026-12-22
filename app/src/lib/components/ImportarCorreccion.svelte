<script lang="ts">
  // Importa un correccion-dia-NN.json hecho fuera de la app: de un archivo o pegado.
  import { api } from "#lib/api.ts";

  let { dia, extra = null, oncambio }: { dia: number; extra?: number | null; oncambio: () => void } = $props();

  let pegado = $state("");
  let aviso = $state("");

  async function importar(texto: string) {
    aviso = "";
    try {
      await api.importarCorreccion(texto, dia, extra);
      pegado = "";
      oncambio();
    } catch (e) {
      aviso = String(e instanceof Error ? e.message : e);
    }
  }

  async function desdeArchivo(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const f = input.files?.[0];
    input.value = "";
    if (f) await importar(await f.text());
  }
</script>

<div class="importar">
  <label class="btn archivo">
    Elegir la corrección (.json)…
    <input type="file" accept=".json,application/json" onchange={desdeArchivo} />
  </label>
  <textarea
    bind:value={pegado}
    rows="4"
    spellcheck="false"
    aria-label="Pegar el JSON de la corrección"
    placeholder={`O pega el JSON: { "formato": "turkish-academy/correccion@1", "dia": ${dia}, … }`}
  ></textarea>
  {#if pegado.trim()}<button class="btn primary" onclick={() => importar(pegado)}>Importar</button>{/if}
  {#if aviso}<p class="error" role="alert">{aviso}</p>{/if}
</div>

<style>
  .importar { display: grid; gap: 10px; justify-items: start; }
  .archivo { position: relative; cursor: pointer; }
  .archivo input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
  .archivo:focus-within { outline: 2px solid var(--accent); outline-offset: 2px; }
  textarea { width: 100%; font-family: ui-monospace, monospace; font-size: 13px; border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 9px; padding: 9px 11px; resize: vertical; }
  .error { margin: 0; }
</style>
