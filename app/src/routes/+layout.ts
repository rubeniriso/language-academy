// Tauri doesn't have a Node.js server to do proper SSR
// so we use adapter-static with a fallback to index.html to put the site in SPA mode
// See: https://svelte.dev/docs/kit/single-page-apps
// See: https://v2.tauri.app/start/frontend/sveltekit/ for more info
export const ssr = false;

import { redirect } from "@sveltejs/kit";
import { api } from "#lib/api.ts";
import { curso } from "#lib/curso.svelte.ts";

// Al arrancar no hay academia abierta: se elige en la biblioteca. Con una abierta, su
// academia.json antes de pintar nada (el orden alfabético y el lang del texto dependen de él).
export async function load({ url }) {
  if (url.pathname.startsWith("/biblioteca")) return;
  if (api.enTauri && !(await api.repo())) redirect(307, "/biblioteca");
  await curso.cargar();
}
