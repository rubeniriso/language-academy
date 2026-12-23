// Tamaño de la app (Ctrl + / − / 0) y de la letra de lectura. Se guardan en este equipo.
// El zoom de Tauri con teclado (zoomHotkeysEnabled) no se usa: en Linux solo entiende la tecla «=»,
// que en el teclado español no va con «+», y no recuerda el tamaño.
import { api } from "./api";

export const TAMANOS = [
  { id: "normal", nombre: "Normal", px: 20 },
  { id: "grande", nombre: "Grande", px: 24 },
  { id: "muy-grande", nombre: "Muy grande", px: 28 },
] as const;
export type Tamano = (typeof TAMANOS)[number]["id"];

const PASOS = [0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2];

class Vista {
  lectura = $state<Tamano>("normal");
  zoom = $state(1);

  async cargar() {
    const t = localStorage.getItem("ta-lectura");
    this.fijarLectura(TAMANOS.find((x) => x.id === t)?.id ?? "normal");
    const z = Number(localStorage.getItem("ta-zoom"));
    if (api.enTauri && PASOS.includes(z) && z !== 1) await this.fijarZoom(z);
  }

  fijarLectura(t: Tamano) {
    this.lectura = t;
    document.documentElement.style.setProperty("--lectura", `${TAMANOS.find((x) => x.id === t)!.px}px`);
    localStorage.setItem("ta-lectura", t);
  }

  async fijarZoom(z: number) {
    const { getCurrentWebview } = await import("@tauri-apps/api/webview");
    await getCurrentWebview().setZoom(z);
    this.zoom = z;
    localStorage.setItem("ta-zoom", String(z));
  }

  /** Ctrl + / − / 0. En un navegador se deja el zoom del navegador. */
  tecla(e: KeyboardEvent): boolean {
    if (!api.enTauri || !(e.ctrlKey || e.metaKey) || e.altKey) return false;
    const i = PASOS.indexOf(this.zoom);
    const z = e.key === "+" || e.key === "=" ? PASOS[i + 1] : e.key === "-" ? PASOS[i - 1] : e.key === "0" ? 1 : null;
    if (z === null) return false;
    if (z !== undefined) this.fijarZoom(z).catch(() => {});
    return true;
  }
}

export const vista = new Vista();
