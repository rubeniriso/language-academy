// Tipos de docs/formato-json.md y docs/dia.schema.json.

export interface Token {
  t: string;
  lema?: string;
  es?: string;
  gram?: string;
  vocab?: true;
}

export type Bloque =
  | { tipo: "parrafo"; tokens: Token[]; es?: string }
  | { tipo: "imagen"; src: string; alt?: string; pie?: string; pie_tokens?: Token[] };

export interface Item {
  id: string;
  enunciado: string;
  tipo: string;
  raiz?: string;
  /** Solo en transformación: frase con las palabras que cambian entre corchetes, «Çantam [kapıda] duruyor.». */
  frase?: string;
  opciones?: string[];
  max?: number;
}

export interface BloqueEjercicios {
  bloque: string;
  titulo: string;
  instruccion?: string;
  items: Item[];
}

export interface Dia {
  formato: string;
  dia: number;
  fecha?: string;
  titulo: string;
  foco: string;
  tipo?: string;
  tematica?: string;
  nivel_cefr?: string;
  frases?: number;
  intro_es: string[];
  guia?: string[];
  historia: Bloque[];
  vocabulario: { lema: string; es: string }[];
  ejercicios: BloqueEjercicios[];
}

export interface DiaResumen {
  dia: number;
  extra?: number | null;
  titulo: string;
  fecha?: string | null;
  foco?: string | null;
  tipo?: string | null;
  tematica?: string | null;
  frases?: number | null;
  portada?: string | null;
  nota?: number | null;
  /** Respuestas escritas y total de la hoja. */
  hechas?: number;
  total?: number;
}

/** correccion-dia-NN.json (docs/formato-json.md §3). */
export interface ItemCorregido {
  ok: boolean;
  dada?: string | null;
  correcta?: string | null;
  tipo_error?: string | null;
  comentario?: string | null;
}

export interface Correccion {
  formato: string;
  dia: number;
  corregido_por?: string;
  nota: number;
  aciertos?: number;
  total?: number;
  items: Record<string, ItemCorregido>;
  error_mas_frecuente?: string | null;
  progreso?: Record<string, { antes: string; despues: string }>;
  siguiente_foco?: string | null;
  comentario_general?: string | null;
}

export interface DiaCorregido {
  correccion: Correccion;
  soluciones: Record<string, { respuesta: unknown; explicacion?: string | null }>;
  origen: "importada" | "repositorio";
}

export interface Progreso {
  progreso: { escala: string[]; puntos: Record<string, string> } | null;
  fallos: Record<string, number> | null;
  estado: {
    frases_escritas: number;
    frases_meta: number;
    foco_drill: string;
    focos_restantes: string[];
  } | null;
}

export interface Tema {
  id: string;
  titulo: string;
  categoria: string;
  orden: number;
  nivel?: string | null;
  estado?: string | null;
  foco?: string | null;
}

export interface Categoria {
  id: string;
  titulo: string;
  descripcion?: string;
}

export interface PromptDialogo {
  tr: string;
  es: string;
  ejemplo?: string;
  nota?: string;
}

export interface TurnoDialogo {
  quien: "nativa" | "yo";
  tr: string;
  /** Traducción, oculta hasta que se pide. */
  es?: string;
}

export interface TemaDialogo {
  id: string;
  titulo: string;
  ambito: string;
  resumen: string;
  punto: string;
  nota?: string;
  prompts?: PromptDialogo[];
  turno?: TurnoDialogo[];
}

export interface Dialogo {
  formato: string;
  nivel_cefr: string;
  temas: TemaDialogo[];
}

export interface Gramatica {
  categorias: Categoria[];
  temas: Tema[];
}

/** curso.json (docs/curso.schema.json). */
export interface Curso {
  formato: string;
  id: string;
  nombre: string;
  siglas?: string;
  descripcion?: string;
  objetivo: {
    codigo: string;
    nombre: string;
    endonimo?: string;
    escritura?: string;
    direccion?: "ltr" | "rtl";
    alfabeto?: string;
    minusculas?: Record<string, string>;
    equivalentes?: Record<string, string>;
  };
  origen: { codigo: string; nombre: string };
  nivel: { inicio: string; meta: string };
  app?: { identificador: string; binario: string };
  /** Códigos de flag-icons de las dos banderas de la carta. */
  banderas?: { origen: string; objetivo: string };
  /** montando (Claude la prepara), nivel (falta el iceberg y el test) o lista. */
  estado?: "montando" | "nivel" | "lista";
  /** Equivalencia de cada nivel MCER con el examen propio del idioma (JLPT, HSK…). */
  equivalencias?: Record<string, string>;
}

/** Una carta de la biblioteca: academia.json más lo que calcula la app. */
export interface Academia extends Curso {
  ruta: string;
  dias: number;
  /** Carpeta del repositorio de la que se copió (cursos de antes de la biblioteca). */
  importada_de?: string;
  estado: "montando" | "nivel" | "lista";
}

export interface Biblioteca {
  outputs: string | null;
  academias: Academia[];
  abierta: string | null;
  ultima: string | null;
  /** Cursos del repositorio clonado que aún no están en outputs/. */
  por_importar: { id: string; nombre: string; ruta: string }[];
}

export interface EstadoMontaje {
  academia: Academia;
  pasos: Record<"idioma" | "escritura" | "curriculo" | "vocabulario" | "gramatica" | "iceberg" | "test", boolean>;
  corriendo: boolean;
  lineas: string[];
  fin: { ok: boolean; codigo: number | null; coste_usd: number | null; resultado: string } | null;
  problemas: string[];
}

/** Alias de `claude --model` (MODELOS en claude.rs). */
export type ModeloClaude = "opus" | "sonnet" | "haiku" | "fable";

/** Corrección o día nuevo pedido a Claude desde la app (estado_pedir_dia en lib.rs). */
export interface EstadoPedirDia {
  dia: number;
  extra: number | null;
  corregir: boolean;
  siguiente: boolean;
  corriendo: boolean;
  lineas: string[];
  fin: (NonNullable<EstadoMontaje["fin"]> & { cancelado: boolean }) | null;
  /** Corrige y después escribe, en dos lanzamientos de Claude. */
  fase: "corregir" | "escribir";
  /** El elegido para la historia. */
  modelo: ModeloClaude | null;
  /** Ya hay corrección nueva, aunque siga escribiendo el día siguiente. */
  corregido: boolean;
  nuevo: { dia: number; extra: number | null } | null;
}

export interface PuntoIceberg {
  id: string;
  foco?: string;
  titulo: string;
  ejemplo?: string;
}

export interface Iceberg {
  niveles: { nivel: string; equivalencia?: string; descripcion?: string; puntos: PuntoIceberg[] }[];
  conocidos?: string[];
  nivel_elegido?: string;
}

export interface PreguntaTest {
  nivel: string;
  texto: string;
  lectura?: string;
  pregunta: string;
  opciones: string[];
}

export interface ResultadoTest {
  niveles: { nivel: string; aciertos: number; total: number }[];
  recomendado: string;
  soluciones: { correcta: number; explicacion?: string }[];
}
