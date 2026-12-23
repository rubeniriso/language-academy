// Acceso a datos. Dentro de Tauri llama a los comandos de Rust (src-tauri/src/lib.rs).
// En `npm run dev` abierto en un navegador normal, lee el repo por /repo/ (vite.config.js)
// y guarda lo del alumno en localStorage, para poder probar la interfaz sin compilar Rust.

import type { Biblioteca, Correccion, Curso, EstadoMontaje, EstadoPedirDia, ModeloClaude, Iceberg, PreguntaTest, ResultadoTest, Dia, DiaCorregido, DiaResumen, Dialogo, Gramatica, Progreso, Tema } from "./types";
import * as srs from "./srs";
import type { Cola, Mazo, NuevaTarjeta, Opciones, Reloj, Resumen } from "./srs";

const enTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

const ls = {
  get<T>(k: string, d: T): T {
    try {
      return JSON.parse(localStorage.getItem(k) ?? "") as T;
    } catch {
      return d;
    }
  },
  set(k: string, v: unknown) {
    localStorage.setItem(k, JSON.stringify(v));
  },
};

async function getJSON<T>(rel: string): Promise<T> {
  const r = await fetch(`/repo/${rel}`);
  if (!r.ok) throw new Error(`${rel}: ${r.status}`);
  return r.json();
}

/** Frontmatter `clave: valor` entre `---`, como en src-tauri/src/repo.rs. */
function partirTema(id: string, md: string): { tema: Tema; cuerpo: string } {
  const m: Record<string, string> = {};
  let cuerpo = md;
  const r = md.match(/^---\n([\s\S]*?)\n---\n/);
  if (r) {
    for (const l of r[1].split("\n")) {
      const i = l.indexOf(":");
      if (i > 0) m[l.slice(0, i).trim()] = l.slice(i + 1).trim();
    }
    cuerpo = md.slice(r[0].length).trimStart();
  }
  return {
    tema: { id, titulo: m.titulo ?? id, categoria: m.categoria ?? "", orden: Number(m.orden ?? 99), nivel: m.nivel, estado: m.estado, foco: m.foco },
    cuerpo,
  };
}

async function getText(rel: string): Promise<string> {
  const r = await fetch(`/repo/${rel}`);
  if (!r.ok) throw new Error(`${rel}: ${r.status}`);
  return r.text();
}

/** academia.json, o curso.json en las carpetas de antes. */
const cursoNavegador = (): Promise<Curso> => getJSON<Curso>("academia.json").catch(() => getJSON<Curso>("curso.json"));

const nn = (n: number) => String(n).padStart(2, "0");

/** `dias/05` o `dias/05-2`. El 3.2 no se lista; el 5.2 sí. */
export function carpetaDia(dia: number, extra?: number | null): string {
  return extra ? `${nn(dia)}-${extra}` : nn(dia);
}

/** El 5.2 se guarda en 5002 para no pisar las respuestas ni la corrección del día 5. */
export function claveDia(dia: number, extra?: number | null): number {
  return extra ? dia * 1000 + extra : dia;
}

export function etiquetaDia(d: { dia: number; extra?: number | null }): string {
  return d.extra ? `${d.dia}.${d.extra}` : String(d.dia);
}

export function rutaDia(d: { dia: number; extra?: number | null }): string {
  return d.extra ? `/dia/${d.dia}-${d.extra}` : `/dia/${d.dia}`;
}

function tauriDia(dia: number, extra?: number | null): { dia: number; extra?: number } {
  return extra ? { dia, extra } : { dia };
}

/** Misma comprobación que repo::validar_correccion en Rust. */
export function validarCorreccion(v: unknown, dia?: number): Correccion {
  const c = v as Correccion;
  if (!c || typeof c !== "object" || !String(c.formato ?? "").startsWith("turkish-academy/correccion@"))
    throw new Error("No es una corrección: el campo formato debe ser turkish-academy/correccion@1.");
  if (typeof c.dia !== "number") throw new Error("La corrección no dice de qué día es (campo dia).");
  if (dia != null && c.dia !== dia) throw new Error(`Esta corrección es del día ${c.dia}, no del día ${dia}.`);
  if (typeof c.nota !== "number") throw new Error("Falta la nota (0–10).");
  if (c.nota < 0 || c.nota > 10) throw new Error(`La nota ${c.nota} no está entre 0 y 10.`);
  if (!c.items || typeof c.items !== "object") throw new Error("Faltan los items corregidos.");
  return c;
}

/** Navegador: importada en localStorage, si no la del repo (rutas de repo::rutas_correccion). */
async function correccionNavegador(n: number, extra?: number | null): Promise<{ c: Correccion; origen: DiaCorregido["origen"] } | null> {
  const carpeta = carpetaDia(n, extra);
  const local = ls.get<Correccion | null>(`ta-corr-${claveDia(n, extra)}`, null);
  if (local) return { c: local, origen: "importada" };
  for (const rel of [`dia-${carpeta}/correccion-dia-${carpeta}.json`, `dias/${carpeta}/correccion.json`, `output/dia-${carpeta}/correccion-dia-${carpeta}.json`]) {
    const v = await getJSON<unknown>(rel).catch(() => null);
    if (v) {
      try {
        return { c: validarCorreccion(v, n), origen: "repositorio" };
      } catch {
        /* siguiente */
      }
    }
  }
  return null;
}

/** Navegador: lo mismo que list_dias en Rust. */
function contarHechas(d: Dia, extra?: number | null) {
  const r = ls.get<Record<string, string>>(`ta-resp-${claveDia(d.dia, extra)}`, {});
  const ids = d.ejercicios.flatMap((b) => b.items.map((i) => i.id));
  return { hechas: ids.filter((id) => r[id]?.trim()).length, total: ids.length };
}

function sinSoluciones(d: Dia): Dia {
  for (const b of d.ejercicios) for (const it of b.items as unknown as Record<string, unknown>[]) {
    delete it.respuesta;
    delete it.explicacion;
  }
  return d;
}

// Mazo de repaso en el navegador: mismo comportamiento que db.rs, guardado en localStorage.
const mazoLocal = {
  leer: (): Mazo => ls.get<Mazo>("ta-mazo", { tarjetas: [], revisiones: [] }),
  opciones: (): Opciones => ({ ...srs.OPCIONES_ANKI, ...ls.get<Partial<Opciones>>("ta-srs-opciones", {}) }),
  async cola(r: Reloj): Promise<Cola> {
    return srs.cola(mazoLocal.leer(), r, mazoLocal.opciones(), new Set(await api.dominadas()));
  },
};

export const api = {
  enTauri,

  repo: (): Promise<string | null> => (enTauri ? invoke("get_repo") : Promise.resolve("(navegador)")),

  /** academia.json de la academia abierta. */
  curso: (): Promise<Curso> => (enTauri ? invoke("get_curso") : cursoNavegador()),

  /** Abre un enlace en el navegador del sistema (en la app de escritorio, un <a> no sale fuera). */
  async abrirEnlace(url: string): Promise<void> {
    if (!enTauri) return void window.open(url, "_blank", "noreferrer");
    const { openUrl } = await import("@tauri-apps/plugin-opener");
    await openUrl(url);
  },

  // ── Biblioteca de academias (outputs/<origen>-<objetivo>/). Solo en la app de escritorio. ──

  async biblioteca(): Promise<Biblioteca> {
    if (enTauri) return invoke("biblioteca");
    // En el navegador solo está el curso que sirve Vite, siempre abierto.
    const c = await cursoNavegador();
    const id = `${c.origen.codigo}-${c.objetivo.codigo}`;
    return { outputs: null, academias: [{ ...c, id, ruta: "(navegador)", dias: 0, estado: "lista" }], abierta: id, ultima: id, por_importar: [] };
  },
  abrirAcademia: (id: string): Promise<void> => (enTauri ? invoke("abrir_academia", { id }) : Promise.resolve()),
  cerrarAcademia: (): Promise<void> => (enTauri ? invoke("cerrar_academia") : Promise.resolve()),
  fijarOutputs: (ruta: string): Promise<void> => invoke("set_outputs", { ruta }),
  importarCursos: (): Promise<{ id: string; archivos: number }[]> => invoke("importar_cursos"),
  claude: (): Promise<{ instalado: boolean; ruta?: string; version?: string }> =>
    enTauri ? invoke("claude_estado") : Promise.resolve({ instalado: false }),
  crearAcademia: (origen: unknown, objetivo: unknown, banderas: { origen: string; objetivo: string }): Promise<string> =>
    invoke("crear_academia", { origen, objetivo, banderas }),
  montarAcademia: (id: string): Promise<void> => invoke("montar_academia", { id }),
  cancelarMontaje: (id: string): Promise<void> => invoke("cancelar_montaje", { id }),
  estadoMontaje: (id: string): Promise<EstadoMontaje> => invoke("estado_montaje", { id }),
  instrucciones: (id: string): Promise<string> => invoke("instrucciones_academia", { id }),
  /** Pasa las respuestas a Claude Code para que corrija la hoja y/o escriba el día siguiente. */
  pedirDia: (dia: number, extra: number | null, respuestas: string, corregir: boolean, siguiente: boolean, indicaciones: string, modelo: ModeloClaude | null): Promise<void> =>
    invoke("pedir_dia", { ...tauriDia(dia, extra), respuestas, corregir, siguiente, indicaciones, modelo }),
  estadoPedirDia: (): Promise<EstadoPedirDia | null> => (enTauri ? invoke("estado_pedir_dia") : Promise.resolve(null)),
  cancelarPedirDia: (): Promise<void> => invoke("cancelar_pedir_dia"),
  textoAcademia: (id: string, archivo: "escritura.md" | "idioma.md"): Promise<string | null> => invoke("texto_academia", { id, archivo }),
  iceberg: (id: string): Promise<Iceberg> => invoke("get_iceberg", { id }),
  test: (id: string): Promise<{ instrucciones?: string; preguntas: PreguntaTest[] }> => invoke("get_test", { id }),
  corregirTest: (id: string, respuestas: (number | null)[]): Promise<ResultadoTest> => invoke("corregir_test", { id, respuestas }),
  guardarNivel: (id: string, conocidos: string[], nivel: string, test: ResultadoTest | null): Promise<{ focos: number; primero: string; meta: string }> =>
    invoke("guardar_nivel", { id, conocidos, nivel, test }),

  async dias(): Promise<DiaResumen[]> {
    if (enTauri) return invoke("list_dias");
    const nums = await getJSON<string[]>("dias/");
    const extras = nums.map((n) => {
      const m = /^(\d{2})-(\d+)$/.exec(n);
      return m ? Number(m[2]) : null;
    });
    const v = await Promise.all(nums.map((n) => getJSON<Dia>(`dias/${n}/dia.json`)));
    const notas = await Promise.all(v.map(async (d, i) => (await correccionNavegador(d.dia, extras[i]))?.c.nota ?? null));
    return v
      .map((d, i) => ({ ...d, extra: extras[i], portada: d.historia.find((b) => b.tipo === "imagen")?.src ?? null, nota: notas[i], ...contarHechas(d, extras[i]) }) as DiaResumen)
      .sort((a, b) => b.dia - a.dia || (b.extra ?? 0) - (a.extra ?? 0));
  },

  async dia(n: number, extra?: number | null): Promise<Dia> {
    if (enTauri) return invoke("get_dia", tauriDia(n, extra));
    return sinSoluciones(await getJSON<Dia>(`dias/${carpetaDia(n, extra)}/dia.json`));
  },

  /** Corrección y soluciones del día, o null si aún no está corregido. */
  async correccion(n: number, extra?: number | null): Promise<DiaCorregido | null> {
    if (enTauri) return invoke("get_correccion", tauriDia(n, extra));
    const r = await correccionNavegador(n, extra);
    if (!r) return null;
    const d = await getJSON<Dia>(`dias/${carpetaDia(n, extra)}/dia.json`);
    const soluciones: DiaCorregido["soluciones"] = {};
    for (const b of d.ejercicios) for (const it of b.items as unknown as { id: string; respuesta: unknown; explicacion?: string }[])
      soluciones[it.id] = { respuesta: it.respuesta, explicacion: it.explicacion };
    return { correccion: r.c, soluciones, origen: r.origen };
  },

  /** Guarda una corrección pegada o leída de un archivo. Devuelve el día. */
  async importarCorreccion(texto: string, dia?: number, extra?: number | null): Promise<number> {
    if (enTauri) return invoke("import_correccion", { dia: dia ?? null, ...(extra ? { extra } : {}), texto });
    let v: unknown;
    try {
      v = JSON.parse(texto.trim());
    } catch (e) {
      throw new Error(`No es un JSON válido: ${(e as Error).message}`);
    }
    const c = validarCorreccion(v, dia);
    ls.set(`ta-corr-${claveDia(c.dia, extra)}`, c);
    return c.dia;
  },

  async borrarCorreccion(n: number, extra?: number | null): Promise<void> {
    if (enTauri) return invoke("delete_correccion", tauriDia(n, extra));
    localStorage.removeItem(`ta-corr-${claveDia(n, extra)}`);
  },

  imagen(dia: number, src: string, extra?: number | null): Promise<string> {
    if (enTauri) return invoke("get_imagen", { ...tauriDia(dia, extra), src });
    return Promise.resolve(`/repo/dias/${carpetaDia(dia, extra)}/${src}`);
  },

  async dialogo(): Promise<Dialogo> {
    if (enTauri) return invoke("get_dialogo");
    return getJSON<Dialogo>("programa/dialogo.json");
  },

  async progreso(): Promise<Progreso> {
    if (enTauri) return invoke("get_progreso");
    const [progreso, fallos, estado] = await Promise.all([
      getJSON("analitica/progreso.json"),
      getJSON("analitica/fallos.json"),
      getJSON("programa/estado.json"),
    ]);
    return { progreso, fallos, estado } as Progreso;
  },

  async gramatica(): Promise<Gramatica> {
    if (enTauri) return invoke("list_gramatica");
    const [categorias, ids] = await Promise.all([getJSON<Gramatica["categorias"]>("gramatica/categorias.json"), getJSON<string[]>("gramatica/")]);
    const temas = (await Promise.all(ids.map(async (id) => partirTema(id, await getText(`gramatica/${id}.md`)).tema)))
      .sort((a, b) => a.categoria.localeCompare(b.categoria) || a.orden - b.orden || a.id.localeCompare(b.id));
    return { categorias, temas };
  },

  async tema(id: string): Promise<{ tema: Tema; cuerpo: string }> {
    if (enTauri) return invoke("get_gramatica", { id });
    return partirTema(id, await getText(`gramatica/${id}.md`));
  },

  async dominadas(): Promise<string[]> {
    if (enTauri) return invoke("get_dominadas");
    const local = ls.get<string[] | null>("ta-dominadas", null);
    return local ?? (await getJSON<string[]>("analitica/dominadas.json").catch(() => []));
  },

  async setDominada(lema: string, dominada: boolean): Promise<string[]> {
    if (enTauri) return invoke("set_dominada", { lema, dominada });
    const s = new Set(await api.dominadas());
    dominada ? s.add(lema) : s.delete(lema);
    ls.set("ta-dominadas", [...s]);
    return [...s];
  },

  respuestas(dia: number, extra?: number | null): Promise<Record<string, string>> {
    if (enTauri) return invoke("get_respuestas", tauriDia(dia, extra));
    return Promise.resolve(ls.get(`ta-resp-${claveDia(dia, extra)}`, {}));
  },

  async guardarRespuesta(dia: number, item: string, valor: string, extra?: number | null): Promise<void> {
    if (enTauri) return invoke("save_respuesta", { ...tauriDia(dia, extra), item, valor });
    const clave = claveDia(dia, extra);
    const r = ls.get<Record<string, string>>(`ta-resp-${clave}`, {});
    r[item] = valor;
    ls.set(`ta-resp-${clave}`, r);
  },

  evento(tipo: string, dia: number | null, datos: Record<string, unknown> = {}): void {
    if (enTauri) invoke("log_evento", { tipo, dia, datos }).catch(() => {});
  },

  /** Devuelve el JSON de respuestas. Si hay `ruta`, Rust lo escribe en disco. */
  async exportar(dia: number, tiemposMin: Record<string, number>, dominadasNuevas: string[], ruta?: string, extra?: number | null): Promise<string> {
    const exportado = new Date().toISOString();
    if (enTauri)
      return invoke("export_respuestas", { ...tauriDia(dia, extra), exportado, tiemposMin, dominadasNuevas, ruta: ruta ?? null });
    const { cierre = null, ...respuestas } = await api.respuestas(dia, extra);
    const dominadas = (await api.dominadas()).sort();
    const sanguijuelas = (await api.srs.resumen(srs.reloj())).sanguijuelas;
    return JSON.stringify(
      { formato: "turkish-academy/respuestas@1", dia, exportado, tiempos_min: tiemposMin, cierre, respuestas, dominadas_nuevas: dominadasNuevas, dominadas, sanguijuelas },
      null,
      2,
    ) + "\n";
  },

  /** Diálogo nativo de guardado. Fuera de Tauri, descarga el archivo. */
  async guardarComo(nombre: string, contenido: () => Promise<string>, conRuta: (ruta: string) => Promise<string>): Promise<string | null> {
    if (enTauri) {
      const { save } = await import("@tauri-apps/plugin-dialog");
      const ruta = await save({ defaultPath: nombre, filters: [{ name: "JSON", extensions: ["json"] }] });
      if (!ruta) return null;
      await conRuta(ruta);
      return ruta;
    }
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([await contenido()], { type: "application/json" }));
    a.download = nombre;
    a.click();
    return nombre;
  },

  /** Repaso espaciado tipo Anki. En Tauri, comandos srs_* de lib.rs. */
  srs: {
    async opciones(): Promise<Opciones> {
      if (enTauri) return invoke("srs_opciones");
      return mazoLocal.opciones();
    },

    async fijarOpciones(opciones: Opciones): Promise<void> {
      if (enTauri) return invoke("srs_fijar_opciones", { opciones });
      ls.set("ta-srs-opciones", opciones);
    },

    cola(reloj: Reloj): Promise<Cola> {
      if (enTauri) return invoke("srs_cola", { reloj });
      return mazoLocal.cola(reloj);
    },

    /** Botón 1 (Again), 2 (Hard) o 3 (Good). Devuelve la cola siguiente. */
    async responder(id: number, boton: 1 | 2 | 3, reloj: Reloj, ms: number): Promise<Cola> {
      if (enTauri) return invoke("srs_responder", { id, boton, reloj, ms });
      const m = mazoLocal.leer();
      const t = m.tarjetas.find((x) => x.id === id);
      if (!t) throw new Error("Esa tarjeta ya no está en el mazo.");
      const { id: _, lema, es, forma, forma_es, gram, frase, frase_es, dia, ...antes } = t;
      const n = srs.responder(antes, boton, reloj.ahora, reloj.hoy, mazoLocal.opciones(), srs.semilla(id, t.repasos));
      m.revisiones.push({ tarjeta: id, ts: reloj.ahora, dia: reloj.hoy, boton, estado: t.estado, intervalo: n.intervalo, ms: Math.min(Math.max(ms, 0), 60_000), antes });
      Object.assign(t, n);
      ls.set("ta-mazo", m);
      return mazoLocal.cola(reloj);
    },

    async deshacer(reloj: Reloj): Promise<Cola> {
      if (enTauri) return invoke("srs_deshacer", { reloj });
      const m = mazoLocal.leer();
      const r = m.revisiones.pop();
      const t = r && m.tarjetas.find((x) => x.id === r.tarjeta);
      if (t && r) Object.assign(t, r.antes);
      ls.set("ta-mazo", m);
      const c = await mazoLocal.cola(reloj);
      // Como Anki: tras deshacer vuelve a salir esa misma tarjeta.
      if (t && !(await api.dominadas()).includes(t.lema)) {
        const o = mazoLocal.opciones();
        return { ...c, tarjeta: t, previsto: srs.previsto(t, reloj.ahora, reloj.hoy, o, srs.semilla(t.id, t.repasos)), proxima: null };
      }
      return c;
    },

    /** Mete palabras en el mazo (sin duplicar) y devuelve todos los lemas que hay en él. */
    async anadir(tarjetas: NuevaTarjeta[]): Promise<string[]> {
      if (enTauri) return invoke("srs_anadir", { tarjetas });
      const m = mazoLocal.leer();
      let id = Math.max(0, ...m.tarjetas.map((t) => t.id));
      for (const t of tarjetas) {
        const lema = t.lema.trim();
        if (lema && !m.tarjetas.some((x) => x.lema === lema)) m.tarjetas.push({ ...t, lema, id: ++id, ...srs.planNuevo() });
      }
      ls.set("ta-mazo", m);
      return m.tarjetas.map((t) => t.lema);
    },

    lemas(): Promise<string[]> {
      if (enTauri) return invoke("srs_lemas");
      return Promise.resolve(mazoLocal.leer().tarjetas.map((t) => t.lema));
    },

    async resumen(reloj: Reloj): Promise<Resumen> {
      if (enTauri) return invoke("srs_resumen", { reloj });
      return srs.resumen(mazoLocal.leer(), reloj, mazoLocal.opciones(), new Set(await api.dominadas()));
    },
  },
};
