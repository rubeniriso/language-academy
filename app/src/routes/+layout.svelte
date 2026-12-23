<script lang="ts">
  import "../app.css";
  import { page } from "$app/state";
  import { goto } from "$app/navigation";
  import { onMount } from "svelte";
  import { dominadas } from "#lib/dominadas.svelte.ts";
  import { repaso } from "#lib/repaso.svelte.ts";
  import { curso } from "#lib/curso.svelte.ts";
  import Buscador from "#lib/components/Buscador.svelte";
  import { instalarCopiaLimpia } from "#lib/copia.ts";
  import Avisos from "#lib/components/Avisos.svelte";
  import Atajos from "#lib/components/Atajos.svelte";
  import { vista } from "#lib/vista.svelte.ts";
  import Bandera from "#lib/components/Bandera.svelte";
  import { banderaDe } from "#lib/idiomas.ts";

  let { children } = $props();
  let tema = $state("light");
  let atajos: Atajos | undefined = $state();
  let principal: HTMLElement | undefined = $state();

  const enBiblioteca = $derived(page.url.pathname.startsWith("/biblioteca"));
  const banderas = $derived(curso.datos.banderas ?? { origen: banderaDe(curso.datos.origen.codigo), objetivo: banderaDe(curso.datos.objetivo.codigo) });

  onMount(() => {
    tema = document.documentElement.dataset.theme ?? "light";
    vista.cargar().catch(() => {});
    if (page.url.pathname.startsWith("/biblioteca")) return;
    dominadas.cargar();
    repaso.cargar();
    // El contador de la navegación sigue al reloj: tarjetas en aprendizaje que vencen, día nuevo a las 4:00.
    const t = setInterval(() => repaso.refrescar(), 60_000);
    // Al copiar, solo el texto: sin tooltips, botones ni popovers (#29).
    const quitarCopia = instalarCopiaLimpia();
    return () => (clearInterval(t), quitarCopia());
  });

  function teclado(e: KeyboardEvent) {
    if (vista.tecla(e)) return e.preventDefault();
    if (enBiblioteca || !(e.ctrlKey || e.metaKey) || e.altKey) return;
    if (e.key === "?") atajos?.abrir();
    else if (e.key === ",") goto("/ajustes");
    else return;
    e.preventDefault();
  }

  function cambiarTema() {
    tema = tema === "dark" ? "light" : "dark";
    document.documentElement.dataset.theme = tema;
    localStorage.setItem("ta-theme", tema);
  }

  const nav = [
    { href: "/", label: "Panel", icon: '<rect x="3" y="3" width="7" height="9" rx="1"/><rect x="14" y="3" width="7" height="5" rx="1"/><rect x="14" y="12" width="7" height="9" rx="1"/><rect x="3" y="16" width="7" height="5" rx="1"/>' },
    { href: "/dias", label: "Días", icon: '<rect x="3" y="4" width="18" height="18" rx="2"/><path d="M16 2v4M8 2v4M3 10h18"/>' },
    { href: "/gramatica", label: "Gramática", icon: '<path d="M2 4h7a3 3 0 0 1 3 3v14a2 2 0 0 0-2-2H2zM22 4h-7a3 3 0 0 0-3 3v14a2 2 0 0 1 2-2h8z"/>' },
    { href: "/repaso", label: "Repaso", icon: '<rect x="2" y="6" width="15" height="14" rx="2"/><path d="M7 2h13a2 2 0 0 1 2 2v12"/>' },
    { href: "/vocabulario", label: "Vocabulario", icon: '<path d="M4 7V4h16v3M9 20h6M12 4v16"/>' },
    { href: "/dialogo", label: "Diálogo", icon: '<path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/>' },
    { href: "/ajustes", label: "Ajustes", icon: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>' },
  ];
  const activo = (href: string) =>
    href === "/" ? page.url.pathname === "/" : page.url.pathname.startsWith(href) || (href === "/dias" && page.url.pathname.startsWith("/dia/"));
</script>

<svelte:window onkeydown={teclado} />
<Avisos />

{#if enBiblioteca}
  <main class="sola">{@render children()}</main>
{:else}
<div class="app">
  <aside class="nav">
    <div class="brand"><span class="mark">{curso.siglas}</span><span class="txt">{curso.datos.nombre}</span></div>
    <a class="biblio" href="/biblioteca" title="Volver a la biblioteca de academias">
      <Bandera codigo={banderas.origen} ancho={22} /><span>→</span><Bandera codigo={banderas.objetivo} ancho={22} />
      <span class="txt">Biblioteca</span>
    </a>
    {#each nav as n}
      <a href={n.href} title={n.label} aria-current={activo(n.href) ? "page" : undefined} class:on={activo(n.href)}>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{@html n.icon}</svg>
        <span class="txt">{n.label}</span>
        {#if n.href === "/repaso" && repaso.pendientes}<span class="badge" title="Tarjetas que tocan hoy">{repaso.pendientes}</span>{/if}
      </a>
    {/each}
    <div class="spacer"></div>
    <button class="theme-btn" title="Atajos (Ctrl+?)" onclick={() => atajos?.abrir()}>
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="5" width="20" height="14" rx="2" /><path d="M6 9h.01M10 9h.01M14 9h.01M18 9h.01M7 15h10" /></svg>
      <span class="txt">Atajos</span>
    </button>
    <button class="theme-btn" title={tema === "dark" ? "Modo claro" : "Modo oscuro"} onclick={cambiarTema}>
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z" /></svg>
      <span class="txt">{tema === "dark" ? "Modo claro" : "Modo oscuro"}</span>
    </button>
  </aside>
  <main bind:this={principal}>
    {@render children()}
  </main>
  <Buscador raiz={principal} />
  <Atajos bind:this={atajos} />
</div>
{/if}

<style>
  .app { display: grid; grid-template-columns: 232px 1fr; min-height: 100vh; }
  .nav { border-right: 1px solid var(--line); padding: 22px 14px; display: flex; flex-direction: column; gap: 4px; position: sticky; top: 0; height: 100vh; }
  .brand { font-weight: 700; letter-spacing: -.01em; padding: 0 10px 18px; display: flex; gap: 10px; align-items: center; }
  .mark { width: 28px; height: 28px; border-radius: 8px; background: var(--accent); color: var(--accent-ink); display: grid; place-items: center; font-size: 13px; }
  .nav a { display: flex; gap: 10px; align-items: center; padding: 8px 10px; border-radius: 8px; color: var(--ink-2); text-decoration: none; font-weight: 500; }
  .nav a:hover { background: var(--surface-2); }
  .nav a.on { background: var(--accent-soft); color: var(--ink); }
  .badge { margin-left: auto; background: var(--accent); color: var(--accent-ink); border-radius: 99px; font-size: 11px; font-weight: 700; padding: 1px 7px; font-variant-numeric: tabular-nums; }
  .spacer { flex: 1; }
  .theme-btn { display: flex; gap: 8px; align-items: center; border: 1px solid var(--line); background: var(--surface); border-radius: 8px; padding: 8px 10px; }
  main { padding: 28px 40px 60px; max-width: 1240px; min-width: 0; }
  main.sola { margin: 0 auto; max-width: 1180px; }
  .nav a.biblio { gap: 6px; margin-bottom: 12px; border: 1px solid var(--line); font-size: 13px; }
  .biblio .txt { margin-left: 4px; }
  /* Ventana estrecha o app muy agrandada: la barra se queda en los iconos. */
  @media (max-width: 860px) {
    .app { grid-template-columns: 64px minmax(0, 1fr); }
    .nav { padding: 16px 8px; overflow-y: auto; }
    .nav a, .theme-btn { justify-content: center; position: relative; }
    .brand { padding: 0 0 12px; justify-content: center; }
    .txt { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
    .nav a.biblio { flex-direction: column; }
    .badge { position: absolute; top: 0; right: 0; margin: 0; padding: 0 5px; }
    main { padding: 20px 20px 60px; overflow-x: clip; }
  }
</style>
