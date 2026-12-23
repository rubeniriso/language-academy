// Idiomas que se pueden elegir al crear una academia: los principales de Duolingo, sin idiomas
// inventados (Klingon, alto valyrio). Las banderas son códigos de flag-icons; el primero es el
// de por defecto y los demás, variantes (inglés británico o americano, portugués de Portugal o
// de Brasil…). La variante le dice a Claude qué norma enseñar.

export interface Variante {
  bandera: string;
  nombre: string;
}

export interface Idioma {
  codigo: string;
  nombre: string;
  nombre_en: string;
  /** Escrito con el alfabeto latino. Si no, la academia lleva una sección «Escritura». */
  latino: boolean;
  variantes: Variante[];
}

const v = (bandera: string, nombre: string): Variante => ({ bandera, nombre });

export const IDIOMAS: Idioma[] = [
  { codigo: "es", nombre: "Español", nombre_en: "Spanish", latino: true, variantes: [v("es", "España"), v("mx", "México"), v("ar", "Argentina")] },
  { codigo: "en", nombre: "Inglés", nombre_en: "English", latino: true, variantes: [v("gb", "Reino Unido"), v("us", "Estados Unidos")] },
  { codigo: "fr", nombre: "Francés", nombre_en: "French", latino: true, variantes: [v("fr", "Francia"), v("ca", "Canadá")] },
  { codigo: "de", nombre: "Alemán", nombre_en: "German", latino: true, variantes: [v("de", "Alemania"), v("at", "Austria"), v("ch", "Suiza")] },
  { codigo: "it", nombre: "Italiano", nombre_en: "Italian", latino: true, variantes: [v("it", "Italia")] },
  { codigo: "pt", nombre: "Portugués", nombre_en: "Portuguese", latino: true, variantes: [v("pt", "Portugal"), v("br", "Brasil")] },
  { codigo: "tr", nombre: "Turco", nombre_en: "Turkish", latino: true, variantes: [v("tr", "Turquía")] },
  { codigo: "ja", nombre: "Japonés", nombre_en: "Japanese", latino: false, variantes: [v("jp", "Japón")] },
  { codigo: "ko", nombre: "Coreano", nombre_en: "Korean", latino: false, variantes: [v("kr", "Corea del Sur")] },
  { codigo: "zh", nombre: "Chino mandarín", nombre_en: "Chinese", latino: false, variantes: [v("cn", "China (simplificado)"), v("tw", "Taiwán (tradicional)")] },
  { codigo: "ru", nombre: "Ruso", nombre_en: "Russian", latino: false, variantes: [v("ru", "Rusia")] },
  { codigo: "ar", nombre: "Árabe", nombre_en: "Arabic", latino: false, variantes: [v("sa", "Estándar moderno"), v("eg", "Egipcio"), v("ma", "Marroquí")] },
  { codigo: "nl", nombre: "Neerlandés", nombre_en: "Dutch", latino: true, variantes: [v("nl", "Países Bajos"), v("be", "Bélgica")] },
  { codigo: "sv", nombre: "Sueco", nombre_en: "Swedish", latino: true, variantes: [v("se", "Suecia")] },
  { codigo: "no", nombre: "Noruego", nombre_en: "Norwegian", latino: true, variantes: [v("no", "Noruega")] },
  { codigo: "da", nombre: "Danés", nombre_en: "Danish", latino: true, variantes: [v("dk", "Dinamarca")] },
  { codigo: "fi", nombre: "Finés", nombre_en: "Finnish", latino: true, variantes: [v("fi", "Finlandia")] },
  { codigo: "pl", nombre: "Polaco", nombre_en: "Polish", latino: true, variantes: [v("pl", "Polonia")] },
  { codigo: "uk", nombre: "Ucraniano", nombre_en: "Ukrainian", latino: false, variantes: [v("ua", "Ucrania")] },
  { codigo: "cs", nombre: "Checo", nombre_en: "Czech", latino: true, variantes: [v("cz", "Chequia")] },
  { codigo: "el", nombre: "Griego", nombre_en: "Greek", latino: false, variantes: [v("gr", "Grecia")] },
  { codigo: "he", nombre: "Hebreo", nombre_en: "Hebrew", latino: false, variantes: [v("il", "Israel")] },
  { codigo: "hi", nombre: "Hindi", nombre_en: "Hindi", latino: false, variantes: [v("in", "India")] },
  { codigo: "vi", nombre: "Vietnamita", nombre_en: "Vietnamese", latino: true, variantes: [v("vn", "Vietnam")] },
  { codigo: "id", nombre: "Indonesio", nombre_en: "Indonesian", latino: true, variantes: [v("id", "Indonesia")] },
  { codigo: "ro", nombre: "Rumano", nombre_en: "Romanian", latino: true, variantes: [v("ro", "Rumanía")] },
  { codigo: "hu", nombre: "Húngaro", nombre_en: "Hungarian", latino: true, variantes: [v("hu", "Hungría")] },
  { codigo: "sw", nombre: "Suajili", nombre_en: "Swahili", latino: true, variantes: [v("ke", "Kenia"), v("tz", "Tanzania")] },
  { codigo: "ca", nombre: "Catalán", nombre_en: "Catalan", latino: true, variantes: [v("es-ct", "Cataluña")] },
  { codigo: "ga", nombre: "Irlandés", nombre_en: "Irish", latino: true, variantes: [v("ie", "Irlanda")] },
  { codigo: "cy", nombre: "Galés", nombre_en: "Welsh", latino: true, variantes: [v("gb-wls", "Gales")] },
  { codigo: "ht", nombre: "Criollo haitiano", nombre_en: "Haitian Creole", latino: true, variantes: [v("ht", "Haití")] },
  { codigo: "la", nombre: "Latín", nombre_en: "Latin", latino: true, variantes: [v("va", "Clásico")] },
].sort((a, b) => a.nombre.localeCompare(b.nombre, "es"));

export const idioma = (codigo: string): Idioma | undefined => IDIOMAS.find((i) => i.codigo === codigo);

/** Bandera por defecto de un idioma (la misma tabla que biblioteca::bandera en Rust). */
export const banderaDe = (codigo: string): string => idioma(codigo)?.variantes[0].bandera ?? codigo;

/** Saludo del panel en el idioma que se aprende. */
const SALUDOS: Record<string, string> = {
  es: "Hola", en: "Hello", fr: "Bonjour", de: "Hallo", it: "Ciao", pt: "Olá", tr: "Hoş geldin", ja: "こんにちは", ko: "안녕하세요", zh: "你好", ru: "Привет",
  ar: "مرحبا", nl: "Hallo", sv: "Hej", no: "Hei", da: "Hej", fi: "Hei", pl: "Cześć", uk: "Привіт", cs: "Ahoj", el: "Γεια σου", he: "שלום", hi: "नमस्ते",
  vi: "Xin chào", id: "Halo", ro: "Bună", hu: "Szia", sw: "Habari", ca: "Hola", ga: "Dia dhuit", cy: "Helo", ht: "Bonjou", la: "Salve",
};
export const saludo = (codigo: string): string => SALUDOS[codigo] ?? "Hola";

/** Letras con signo que no cuentan como letras del alfabeto, y por eso no salen de `alfabeto`. */
const SIGNOS: Record<string, string> = {
  es: "áéíóúü¿¡", fr: "àâæçéèêëîïôœùûüÿ", it: "àèéìòù", pt: "áâãàçéêíóôõú", ca: "àçèéíïòóúü", de: "äöüß", nl: "éëï", ga: "áéíóú", cy: "âêîôûŵŷ", ht: "èòà",
  sv: "åäö", no: "æøå", da: "æøå", fi: "äö", pl: "ąćęłńóśźż", cs: "áčďéěíňóřšťúůýž", ro: "ăâîșț", hu: "áéíóöőúüű", vi: "ăâđêôơư",
};

/**
 * Letras que no están en un teclado básico, en minúscula y mayúscula: las del alfabeto de la
 * academia más las que llevan signo. En los idiomas sin alfabeto latino no hay: se escribe con su teclado.
 */
export function letrasEspeciales(codigo: string, alfabeto = ""): string[] {
  if (idioma(codigo)?.latino === false) return [];
  const todas = [...new Set([...alfabeto, ...(SIGNOS[codigo] ?? "")])];
  const rara = (c: string) => [...c].length === 1 && !/^[a-z]$/i.test(c);
  return [...new Set([...todas.filter(rara), ...todas.map((c) => c.toLocaleUpperCase(codigo)).filter(rara)])];
}
