// Avisos breves abajo, con «Deshacer» cuando la acción quita algo.

export interface Aviso {
  id: number;
  texto: string;
  deshacer?: () => Promise<unknown>;
}

const DURACION = 8000;

class Avisos {
  /** Uno cada vez: el nuevo sustituye al anterior. */
  actual = $state<Aviso | null>(null);
  private timer: ReturnType<typeof setTimeout> | undefined;
  private n = 0;

  mostrar(texto: string, deshacer?: Aviso["deshacer"]) {
    this.actual = { id: ++this.n, texto, deshacer };
    this.seguir();
  }
  cerrar() {
    clearTimeout(this.timer);
    this.actual = null;
  }
  /** Con el ratón o el foco encima no se va. */
  parar() {
    clearTimeout(this.timer);
  }
  seguir() {
    clearTimeout(this.timer);
    this.timer = setTimeout(() => (this.actual = null), DURACION);
  }
  async deshacer() {
    const a = this.actual;
    if (!a?.deshacer) return;
    this.cerrar();
    try {
      await a.deshacer();
    } catch (e) {
      this.mostrar(`No se pudo deshacer: ${e}`);
    }
  }
}

export const avisos = new Avisos();
