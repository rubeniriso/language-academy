import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
// Tauri no tiene servidor Node: SPA con fallback a index.html.
import adapter from "@sveltejs/adapter-static";
import process from "node:process";
import fs from "node:fs";
import path from "node:path";

const host = process.env.TAURI_DEV_HOST;
// La academia que se sirve en el navegador: LANGUAGE_ACADEMY_CURSO, o ../outputs/es-tr si existe,
// o la academia de prueba de los tests de Rust.
const TURCO = path.resolve(process.cwd(), "../outputs/es-tr");
const REPO = process.env.LANGUAGE_ACADEMY_CURSO
  ? path.resolve(process.cwd(), process.env.LANGUAGE_ACADEMY_CURSO)
  : fs.existsSync(TURCO) ? TURCO : path.resolve(process.cwd(), "src-tauri/fixtures/academia");
const PERMITIDO = /^(?:(dias|analitica|programa|gramatica|dia-\d+(?:-\d+)?|output)\/[\p{L}\p{N}_\-./ ]+|curso\.json|academia\.json|curriculo\.json)$/u;

/** Solo en `vite dev` fuera de Tauri: sirve el contenido del repo en /repo/ para probar en el navegador. */
/** @returns {import("vite").Plugin} */
function repoEnNavegador() {
  return {
    name: "repo-en-navegador",
    configureServer(server) {
      server.middlewares.use("/repo/", (req, res, next) => {
        const rel = decodeURIComponent((req.url || "").split("?")[0]).replace(/^\//, "");
        if (rel === "dias/") {
          const dias = fs.readdirSync(path.join(REPO, "dias")).filter((/** @type {string} */ d) => {
            if (!fs.existsSync(path.join(REPO, "dias", d, "dia.json"))) return false;
            if (/^\d+$/.test(d)) return true;
            // El 3.2 se dejó fuera de la lista a propósito. El 5.2 sí entra.
            return d !== "03-2" && /^\d{2}-\d+$/.test(d);
          });
          res.setHeader("Content-Type", "application/json");
          return res.end(JSON.stringify(dias));
        }
        if (rel === "gramatica/") {
          const temas = fs.readdirSync(path.join(REPO, "gramatica")).filter((/** @type {string} */ f) => f.endsWith(".md"));
          res.setHeader("Content-Type", "application/json");
          return res.end(JSON.stringify(temas.map((/** @type {string} */ f) => f.slice(0, -3))));
        }
        if (!PERMITIDO.test(rel) || rel.includes("..")) return next();
        const f = path.join(REPO, rel);
        if (!fs.existsSync(f)) return next();
        const tipos = { json: "application/json", png: "image/png", md: "text/markdown; charset=utf-8" };
        res.setHeader("Content-Type", tipos[/** @type {"json"|"png"|"md"} */ (f.split(".").pop())] ?? "image/jpeg");
        fs.createReadStream(f).pipe(res);
      });
    },
  };
}

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [sveltekit({ adapter: adapter({ fallback: "index.html" }) }), repoEnNavegador()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || "127.0.0.1",
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    watch: { ignored: ["**/src-tauri/**"] },
  },
}));
