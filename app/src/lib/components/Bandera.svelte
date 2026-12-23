<script lang="ts">
  // Bandera SVG de flag-icons (MIT, src/lib/banderas/LICENSE), copiada en el repositorio para no
  // depender de node_modules: los emojis de bandera no se ven en Windows. Están las de
  // src/lib/idiomas.ts; si falta alguna, sale el código en una caja.
  const archivos = import.meta.glob("../banderas/*.svg", { eager: true, query: "?url", import: "default" }) as Record<string, string>;
  const url = (c: string) => Object.entries(archivos).find(([k]) => k.endsWith(`/${c}.svg`))?.[1];

  let { codigo, ancho = 96, titulo = "" }: { codigo: string; ancho?: number; titulo?: string } = $props();
  const src = $derived(url(codigo));
</script>

<span class="bandera" style:width="{ancho}px" style:height="{(ancho * 3) / 4}px" title={titulo}>
  {#if src}<img {src} alt={titulo} />{:else}<b>{codigo.toUpperCase()}</b>{/if}
</span>

<style>
  .bandera { display: inline-grid; place-items: center; border-radius: 8px; overflow: hidden; flex: none; background: var(--surface-2); box-shadow: 0 0 0 1px rgba(0,0,0,.08), 0 2px 6px rgba(0,0,0,.08); }
  img { width: 100%; height: 100%; object-fit: cover; display: block; }
  b { font-size: 12px; color: var(--muted); }
</style>
