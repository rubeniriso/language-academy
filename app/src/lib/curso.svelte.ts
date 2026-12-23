// El curso abierto (curso.json): idioma objetivo y de origen, nombre de la app.
// Se carga una vez en +layout.svelte; las vistas leen `curso.lang` para marcar el texto.

import { api } from "./api";
import { CURSO_POR_DEFECTO, fijarIdioma } from "./idioma";
import type { Curso } from "./types";

class CursoActual {
  datos = $state<Curso>(CURSO_POR_DEFECTO);

  /** Código del idioma que se aprende, para el atributo lang. */
  get lang() {
    return this.datos.objetivo.codigo;
  }
  get dir() {
    return this.datos.objetivo.direccion ?? "ltr";
  }
  get objetivo() {
    return this.datos.objetivo.nombre;
  }
  get origen() {
    return this.datos.origen.nombre;
  }
  /** Carpeta de la academia (es-tr): separa lo que cada una guarda en localStorage. */
  get clave() {
    return `${this.datos.origen.codigo}-${this.datos.objetivo.codigo}`;
  }
  /** Nombre de quien estudia, para el saludo. Se pone en Ajustes. */
  alumno = $state("");
  fijarAlumno(nombre: string) {
    this.alumno = nombre.trim();
    localStorage.setItem(`ta-alumno-${this.clave}`, this.alumno);
  }
  get siglas() {
    return this.datos.siglas ?? this.datos.nombre.split(/\s+/).map((w) => w[0]).join("").slice(0, 2).toUpperCase();
  }

  async cargar() {
    try {
      this.datos = await api.curso();
    } catch {
      // Sin carpeta de curso todavía (se elige en Ajustes): al menos el nombre con que se compiló.
      let nombre = CURSO_POR_DEFECTO.nombre;
      if (api.enTauri) nombre = await import("@tauri-apps/api/app").then((m) => m.getName()).catch(() => nombre);
      this.datos = { ...CURSO_POR_DEFECTO, nombre };
    }
    this.alumno = localStorage.getItem(`ta-alumno-${this.clave}`) ?? "";
    fijarIdioma(this.datos);
    document.title = this.datos.nombre;
  }
}

export const curso = new CursoActual();
