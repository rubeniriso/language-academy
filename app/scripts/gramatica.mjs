// Comprueba que los temas de gramática se ven bien en la app.
// Renderiza cada gramatica/*.md (las academias de outputs/*, que solo están en tu equipo,
// y la academia de prueba de la app) con el mismo `marked`
// que usa Markdown.svelte y falla si quedan * o _ sueltos en el texto:
// es una negrita o cursiva que no se ha cerrado y saldría tal cual.
//
// Causa típica: negrita dentro de una palabra en cursiva con asteriscos,
// *oku**duğum** kitap*. Por la «regla del 3» de CommonMark no se cierra.
// Se escribe con guion bajo por fuera: _oku**duğum** kitap_.
//
// Uso: npm run gramatica  (desde app/)
import { readFileSync, readdirSync, existsSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { marked } from "marked";

const raiz = fileURLToPath(new URL("../../", import.meta.url));
const carpetas = [join(raiz, "app/src-tauri/fixtures/academia/gramatica")];
for (const base of ["outputs", "cursos"]) {
  const d = join(raiz, base);
  if (existsSync(d)) for (const c of readdirSync(d)) carpetas.push(join(d, c, "gramatica"));
}

const sinFrontmatter = (s) => s.replace(/^---\n[\s\S]*?\n---\n/, "");
const textoVisible = (html) =>
  html
    .replace(/<(code|pre)\b[\s\S]*?<\/\1>/g, " ")
    .replace(/<[^>]+>/g, " ")
    .replace(/&[a-z#0-9]+;/gi, " ");

let errores = 0;
let temas = 0;
for (const dir of carpetas) {
  if (!existsSync(dir)) continue;
  for (const f of readdirSync(dir).filter((f) => f.endsWith(".md")).sort()) {
    temas++;
    const ruta = join(dir, f);
    const todo = readFileSync(ruta, "utf8");
    const lineas = sinFrontmatter(todo).split("\n");
    const desfase = todo.split("\n").length - lineas.length;
    // Por bloques (párrafos y filas de tabla): basta con renderizar cada línea.
    lineas.forEach((linea, i) => {
      if (!/[*_]/.test(linea)) return;
      const texto = textoVisible(marked.parse(linea, { async: false }));
      // * suelto, o _ pegado a una palabra por un solo lado (delimitador sin pareja).
      if (/\*/.test(texto) || /(^|\s)_\S|\S_(\s|$)/.test(texto)) {
        errores++;
        console.error(`${relative(raiz, ruta)}:${i + 1 + desfase}: marca sin cerrar → ${linea.trim()}`);
      }
    });
  }
}

if (errores) {
  console.error(`\n${errores} línea(s) con * o _ visibles. Si es negrita dentro de cursiva, usa _…**…**…_.`);
  process.exit(1);
}
console.log(`Gramática: ${temas} temas sin marcas sueltas.`);
