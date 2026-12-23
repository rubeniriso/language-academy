<script lang="ts">
  import { avisos } from "#lib/avisos.svelte.ts";
</script>

<div class="zona" role="status" data-nocopy>
  {#if avisos.actual}
    {@const a = avisos.actual}
    {#key a.id}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="aviso-breve" onpointerenter={() => avisos.parar()} onpointerleave={() => avisos.seguir()} onfocusin={() => avisos.parar()} onfocusout={() => avisos.seguir()}>
        <span>{a.texto}</span>
        {#if a.deshacer}<button class="deshacer" onclick={() => avisos.deshacer()}>Deshacer</button>{/if}
        <button class="cerrar" aria-label="Cerrar el aviso" onclick={() => avisos.cerrar()}>✕</button>
      </div>
    {/key}
  {/if}
</div>

<style>
  .zona { position: fixed; left: 0; right: 0; bottom: 84px; z-index: 40; display: grid; justify-items: center; pointer-events: none; padding: 0 16px; }
  .aviso-breve { pointer-events: auto; display: flex; gap: 14px; align-items: center; background: var(--tip-bg); color: var(--tip-ink); border-radius: 10px; padding: 10px 10px 10px 16px; box-shadow: 0 8px 30px rgba(0,0,0,.25); }
  button { background: none; border: 0; color: inherit; border-radius: 6px; padding: 4px 8px; min-height: 28px; }
  button:hover { background: color-mix(in srgb, currentColor 16%, transparent); }
  button:focus-visible { outline-color: currentColor; }
  .deshacer { font-weight: 700; text-decoration: underline; text-underline-offset: 3px; }
</style>
