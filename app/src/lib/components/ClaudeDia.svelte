<script lang="ts">
  // Paso «Corrección»: manda la hoja a Claude Code (el del equipo, sin API) para que la corrija
  // y escriba el día siguiente. Lo que Claude deja en la academia aparece aquí al terminar.
  import { onMount, tick } from "svelte";
  import { api, etiquetaDia, rutaDia } from "#lib/api.ts";
  import type { EstadoPedirDia } from "#lib/types.ts";

  let { dia, extra = null, corregido, respuestas, oncambio }: {
    dia: number;
    extra?: number | null;
    /** Si el día ya tiene corrección. */
    corregido: boolean;
    /** El respuestas-dia-NN.json tal como se exporta. */
    respuestas: () => Promise<string>;
    oncambio: () => void;
  } = $props();

  let claude = $state<{ instalado: boolean; version?: string } | null>(null);
  let e = $state<EstadoPedirDia | null>(null);
  let siguiente = $state(true);
  let indicaciones = $state("");
  let error = $state("");
  let log: HTMLElement | undefined = $state();
  let avisado = false;

  // Solo cuenta el trabajo de este día; el de otro día se ve como «ocupado».
  const deEste = $derived(e && e.dia === dia && (e.extra ?? null) === (extra ?? null));
  const ocupado = $derived(!!e?.corriendo && !deEste);

  async function refrescar() {
    try {
      const antes = e?.corriendo;
      e = await api.estadoPedirDia();
      if (deEste && antes && !e?.corriendo && !avisado) {
        avisado = true;
        oncambio();
      }
      await tick();
      log?.scrollTo({ top: log.scrollHeight });
    } catch (x) {
      error = String(x);
    }
  }

  onMount(() => {
    api.claude().then((c) => (claude = c));
    refrescar();
    const t = setInterval(refrescar, 1500);
    return () => clearInterval(t);
  });

  async function pedir(corregir: boolean, sig: boolean) {
    error = "";
    avisado = false;
    try {
      await api.pedirDia(dia, extra, await respuestas(), corregir, sig, indicaciones);
      await refrescar();
    } catch (x) {
      error = String(x);
    }
  }

  const fin = $derived(deEste && !e?.corriendo ? e?.fin : null);
</script>

{#if claude && !claude.instalado}
  <p class="note">Con Claude Code instalado y con la sesión iniciada en este equipo, podrías pedir aquí la corrección y el día siguiente sin salir de la app.</p>
{:else if claude}
  <div class="card claude" data-zona="Pedir a Claude">
    <h3>{corregido ? "Pedir a Claude" : "Corregir con Claude"}</h3>
    <p class="sub">
      La app guarda tus respuestas en la academia y lanza Claude Code{claude.version ? ` ${claude.version.split(" ")[0]}` : ""} allí. Corrige con las reglas de siempre y
      {corregido ? "escribe el día siguiente" : "deja la corrección en este paso"}. Tarda unos minutos y cuenta como uso de tu suscripción.
    </p>

    {#if e?.corriendo && deEste}
      <div class="log" bind:this={log}>
        {#each e.lineas as l}<div class:err={l.startsWith("!")}>{l}</div>{/each}
        <div class="vivo">Claude está trabajando…</div>
      </div>
      <div class="botones"><button class="btn" onclick={() => api.cancelarPedirDia().then(refrescar)}>Cancelar</button></div>
    {:else}
      {#if !corregido}
        <label class="check"><input type="checkbox" bind:checked={siguiente} /> Escribir también el día siguiente</label>
      {/if}
      <textarea bind:value={indicaciones} rows="2" placeholder="Indicaciones para Claude (opcional). Por ejemplo: que la historia nueva sea la mitad de larga."></textarea>
      <div class="botones">
        {#if corregido}
          <button class="btn primary" disabled={ocupado} onclick={() => pedir(false, true)}>Escribir el día siguiente</button>
          <button class="btn" disabled={ocupado} onclick={() => pedir(true, false)}>Volver a corregir</button>
        {:else}
          <button class="btn primary" disabled={ocupado} onclick={() => pedir(true, siguiente)}>{siguiente ? "Corregir y escribir el día siguiente" : "Corregir"}</button>
        {/if}
      </div>
      {#if ocupado}<p class="note">Claude está con el día {etiquetaDia({ dia: e!.dia, extra: e!.extra })}. Espera a que termine.</p>{/if}

      {#if fin}
        <div class="fin" class:mal={!fin.ok}>
          {#if fin.ok}
            <b>Listo.</b>
            {#if e?.corregir}{e.corregido ? "La corrección está abajo." : "Claude no ha dejado la corrección donde la app la lee."}{/if}
            {#if e?.siguiente}
              {#if e.nuevo}<a href={rutaDia(e.nuevo)}>Abrir el día {etiquetaDia(e.nuevo)} →</a>{:else}No veo un día nuevo en la academia.{/if}
            {/if}
          {:else}
            <b>Claude se ha parado.</b> Lo ya escrito se queda: vuelve a pedirlo y seguirá desde ahí.
          {/if}
          {#if fin.resultado}<p class="res">{fin.resultado}</p>{/if}
          {#if e?.lineas.some((l) => l.startsWith("!"))}
            <details><summary>Registro</summary><div class="log">{#each e.lineas as l}<div class:err={l.startsWith("!")}>{l}</div>{/each}</div></details>
          {/if}
        </div>
      {/if}
    {/if}
    {#if error}<p class="error">{error}</p>{/if}
  </div>
{/if}

<style>
  .claude { max-width: 720px; margin-bottom: 16px; }
  .claude h3 { margin: 0 0 6px; }
  .sub { margin: 0 0 12px; line-height: 1.5; }
  .check { display: flex; gap: 8px; align-items: center; font-size: 14px; margin-bottom: 10px; }
  textarea { width: 100%; box-sizing: border-box; font: inherit; font-size: 14px; border: 1px solid var(--line); background: var(--bg); color: var(--ink); border-radius: 8px; padding: 8px 10px; resize: vertical; }
  .botones { display: flex; gap: 10px; margin-top: 10px; flex-wrap: wrap; }
  .log { font-family: ui-monospace, monospace; font-size: 12px; background: #15181b; color: #c9d1c7; border-radius: 10px; padding: 12px; max-height: 260px; overflow-y: auto; line-height: 1.6; margin-top: 6px; }
  .log .err { color: #ec8d76; }
  .log .vivo { color: #ffc95a; }
  .fin { margin-top: 14px; font-size: 14px; padding: 12px 14px; border-radius: 10px; background: var(--accent-soft); }
  .fin.mal { background: var(--surface-2); }
  .fin a { color: var(--accent); font-weight: 600; margin-left: 4px; }
  .res { white-space: pre-wrap; color: var(--ink-2); font-size: 13px; margin: 8px 0 0; }
  .error { color: var(--bad); }
</style>
