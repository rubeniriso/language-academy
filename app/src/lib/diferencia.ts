// Qué letras cambian entre lo que escribió el alumno y la forma correcta, para resaltarlas
// en la corrección: kaçır[t]ın → kaçır[d]ın.

export interface Trozo {
  t: string;
  cambia: boolean;
}

/** Subsecuencia común más larga: qué letras de `a` y de `b` se conservan. */
function comunes(a: string[], b: string[]): [boolean[], boolean[]] {
  const n = Array.from({ length: a.length + 1 }, () => new Array<number>(b.length + 1).fill(0));
  for (let i = a.length - 1; i >= 0; i--)
    for (let j = b.length - 1; j >= 0; j--) n[i][j] = a[i] === b[j] ? n[i + 1][j + 1] + 1 : Math.max(n[i + 1][j], n[i][j + 1]);
  const enA = a.map(() => false);
  const enB = b.map(() => false);
  for (let i = 0, j = 0; i < a.length && j < b.length; ) {
    if (a[i] === b[j]) enA[i++] = enB[j++] = true;
    else if (n[i + 1][j] >= n[i][j + 1]) i++;
    else j++;
  }
  return [enA, enB];
}

function juntar(letras: string[], igual: boolean[]): Trozo[] {
  const v: Trozo[] = [];
  letras.forEach((t, i) => {
    const ult = v.at(-1);
    if (ult && ult.cambia === !igual[i]) ult.t += t;
    else v.push({ t, cambia: !igual[i] });
  });
  return v;
}

function palabra(a: string, b: string): [Trozo[], Trozo[]] {
  if (a === b) return [[{ t: a, cambia: false }], [{ t: b, cambia: false }]];
  const [x, y] = [Array.from(a), Array.from(b)];
  const [enX, enY] = comunes(x, y);
  // Dos palabras que apenas se parecen se marcan enteras: letras sueltas no dirían nada.
  if (enX.filter(Boolean).length * 2 < Math.max(x.length, y.length)) return [[{ t: a, cambia: true }], [{ t: b, cambia: true }]];
  return [juntar(x, enX), juntar(y, enY)];
}

/** Trozos de la respuesta dada y de la correcta. Las frases con las mismas palabras se comparan una a una. */
export function diferencia(dada: string, correcta: string): [Trozo[], Trozo[]] {
  const [a, b] = [dada.normalize("NFC").trim(), correcta.normalize("NFC").trim()];
  const [pa, pb] = [a.split(/\s+/), b.split(/\s+/)];
  if (pa.length !== pb.length) return palabra(a, b);
  const da: Trozo[] = [];
  const db: Trozo[] = [];
  pa.forEach((p, i) => {
    const [x, y] = palabra(p, pb[i]);
    if (i) {
      da.push({ t: " ", cambia: false });
      db.push({ t: " ", cambia: false });
    }
    da.push(...x);
    db.push(...y);
  });
  return [da, db];
}
