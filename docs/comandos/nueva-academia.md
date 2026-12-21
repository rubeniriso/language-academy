# Nueva academia

Instrucciones para montar una academia de idiomas desde cero. Las usa la app (botón «Crear nueva academia»): lanza Claude Code dentro de la carpeta `outputs/<origen>-<objetivo>/` con este texto como instrucciones. También valen para Cursor u otro agente abierto en esa carpeta («Copiar instrucciones» en la app).

**Origen** es el idioma que el alumno ya habla. **Objetivo** es el que quiere aprender. Todo lo que el alumno lee para entender (explicaciones, títulos, traducciones, preguntas del test) va en el idioma de origen. Los ejemplos van en el idioma objetivo.

La carpeta actual es la academia. Escribe solo dentro de ella. Ya tiene `academia.json` con los dos idiomas, sus variantes y `"estado": "montando"`: complétalo, pero no cambies `id`, `origen.codigo`, `objetivo.codigo`, `banderas` ni `estado` (la app pasa el estado a `nivel` cuando comprueba que todo está).

## Reglas

- **Fuentes antes que memoria.** Busca en la web el programa oficial del idioma alineado con el MCER (Plan curricular del Instituto Cervantes, Profile Deutsch / Goethe, CIEP / DELF, English Profile, JLPT como aproximación para el japonés, HSK para el chino, TOPIK para el coreano…) y una gramática de referencia. Lo que no salga de una fuente se marca *(inferido)* en `idioma.md`.
- **Comprueba cada forma** del idioma objetivo que publiques (conjugaciones, declinaciones, lecturas) en un diccionario o una gramática fiable. No des una forma por buena solo porque encaja en el patrón.
- **Escribe cada archivo en cuanto lo termines**, en el orden de abajo. Si el montaje se corta, el siguiente intento sigue desde lo que ya existe y no lo rehace.
- JSON válido, en UTF-8, con dos espacios de sangría. Nada de comentarios dentro del JSON.
- No escribas días ni historias: eso viene después, cuando el alumno haya elegido su nivel.

## 1. `academia.json`

Completa estos campos (los demás ya están):

```json
{
  "nombre": "Nombre de la academia en el idioma de origen, corto (p. ej. «Academia de japonés»)",
  "siglas": "Dos letras para el logo",
  "descripcion": "Una línea: qué se aprende y desde qué idioma",
  "objetivo": {
    "endonimo": "日本語",
    "escritura": "latina | cirílica | griega | árabe | hebrea | devanagari | hangul | kana y kanji | hanzi | …",
    "direccion": "ltr | rtl",
    "alfabeto": "letras en orden, en minúscula, si es un alfabeto corto; vacío si no (chino, japonés)",
    "minusculas": { "I": "ı" },
    "equivalentes": { "â": "a" }
  },
  "nivel": { "inicio": "A1", "meta": "C2" },
  "equivalencias": { "A1": "≈ N5", "A2": "≈ N4" }
}
```

`equivalencias` solo si el idioma se mide sobre todo con otro examen (JLPT, HSK, TOPIK). Si no, quítalo.

## 2. `idioma.md`: cómo funciona el idioma

Un análisis para el profesor (el agente que escribirá los días), en el idioma de origen, con estas secciones:

1. **Escritura**: sistema, dirección, alfabeto, pronunciación que la escritura no dice.
2. **Cómo funciona**: tipo morfológico, orden de palabras, sustantivo (género, número, casos, artículos, clasificadores), verbo (personas, tiempos, aspecto, modo, voz), concordancias, fenómenos de sonido que cambian la forma escrita, registro y cortesía.
3. **Desde el idioma de origen**: lo que se parece y se aprovecha, lo que no existe y hay que explicar desde cero, los calcos típicos y los falsos amigos.
4. **Normas de corrección**: lo que nunca puede salir mal en una historia o una clave, y de 3 a 6 tipos de error que se puedan contar en una corrección (los mismos que `tipos_error` de `curriculo.json`).
5. **Fuentes**: tabla con cada fuente, qué aporta y lo fiable que es.
6. **Niveles**: qué se espera en cada nivel, de A1 a C2 (destrezas y gramática).

## 3. `escritura.md`: solo si el idioma objetivo no se escribe como el de origen

Si el objetivo usa otro sistema de escritura que el de origen (cirílico, griego, árabe, hebreo, devanagari, hangul, kana y kanji, hanzi…), o el mismo alfabeto con letras o sonidos muy distintos, escribe `escritura.md`, en el idioma de origen:

- **Cómo se enseña aquí**: qué hará la academia con la escritura. Por ejemplo, en japonés: las historias llevan furigana hasta que el alumno marque que lee kana; los kanji entran poco a poco, con su lectura. En coreano: hangul desde el día 1, con romanización solo en las primeras semanas.
- **Primero, fuera de la academia.** Si aprender a leer y pronunciar el sistema es un trabajo en sí (hangul, kana, cirílico, árabe, devanagari, hanzi), dilo claro y recomienda de 2 a 4 recursos especializados, **gratuitos si existen**: apps, guías web, mazos de Anki. Para cada uno: nombre, qué enseña, plataforma, si es gratis del todo o tiene parte de pago, y el enlace. **Búscalos y compruébalos en la web ahora** (que existan, que sigan siendo gratuitos): no recomiendes de memoria.
- **Cuánto tiempo** lleva leer con soltura antes de empezar las historias, y qué tiene que saber el alumno para marcar ese punto como conocido en el iceberg.
- Una tabla corta con los sonidos que no existen en el idioma de origen.

Si el alfabeto es el mismo, no crees este archivo.

## 4. `curriculo.json`: qué se aprende en cada nivel

```json
{
  "formato": "language-academy/curriculo@1",
  "idioma": "<código objetivo>",
  "fuentes": ["…"],
  "tipos_error": ["de 3 a 6 tipos"],
  "tipos_dia": ["diálogo entre dos", "rutina de un personaje", "relato de algo ya pasado", "mensajes cortos", "descripción", "propuesta y plan"],
  "tematicas": ["casa y mañana", "comer y quedar", "fin de semana", "ciudad y transporte", "compras", "familia y visitas", "un día de trabajo", "viaje corto"],
  "puntos": [
    { "id": "presente-regular", "foco": "presente", "titulo": "Título en el idioma de origen", "categoria": "verbo", "nivel": "A1" }
  ]
}
```

- Todos los puntos de gramática de A1 a C2, **en el orden en que se enseñan**: lo que hace falta para entender un punto va antes.
- `id`: minúsculas, números y guiones; es el nombre del archivo en `gramatica/`.
- `foco`: nombre corto del punto en el nivel vivo del alumno. Varios temas pueden compartir foco; un tema sin foco es de apoyo.
- `nivel`: el del programa oficial. Si los manuales no coinciden, el más habitual, y anótalo en `idioma.md`.
- Entre 60 y 120 puntos en total es lo normal.
- Si hay `escritura.md`, el primer punto de A1 es la escritura (`"foco": "escritura"`).

## 5. `vocabulario/`: palabras por nivel

Un archivo por nivel, `vocabulario/A1.json` … `vocabulario/C2.json`:

```json
{
  "nivel": "A1",
  "temas": [
    { "tema": "casa y mañana", "palabras": [
      { "lema": "forma de diccionario", "lectura": "solo si la escritura no la da (kana, pinyin…)", "es": "traducción al idioma de origen", "gram": "sustantivo | verbo | adjetivo | …" }
    ] }
  ]
}
```

- Las palabras más frecuentes de cada nivel, agrupadas por las temáticas de `curriculo.json` y alguna propia del nivel. Apunta a unas 400–600 palabras por nivel en A1–B1 y a unas 200 por nivel en B2–C2, con lo más característico.
- `es` es la traducción al idioma de origen aunque no sea español (el nombre del campo es fijo).
- El orden dentro de cada tema es alfabético en el idioma objetivo.
- Las historias sacarán de aquí el vocabulario; el repaso SRS de la app usa las palabras que salen en las historias.

## 6. `gramatica/`: un archivo por punto

`gramatica/categorias.json`:

```json
[{ "id": "verbo", "titulo": "El verbo", "descripcion": "Una línea" }]
```

Y un `gramatica/<id>.md` por cada punto del currículo:

```markdown
---
titulo: Presente de los verbos regulares
categoria: verbo
orden: 6
foco: presente
nivel: A1
estado: completo
---

Explicación en el idioma de origen. Ejemplos en el idioma objetivo, en cursiva: *ejemplo*.

## Cómo se forma
| … | … |

## Usos
## Ejemplos
## Excepciones
```

- `estado: completo` (tabla, usos, ejemplos y excepciones) en A1 y A2. El resto, `estado: resumen`: qué es, para qué sirve y un ejemplo. Se amplía cuando el punto pasa a ser foco.
- Si un ejemplo resalta un sufijo en negrita dentro de una palabra en cursiva, la cursiva va con guion bajo: `_oku**duğum** kitap_`, nunca `*oku**duğum** kitap*`.

## 7. `iceberg.json`: lo que el alumno marca que ya sabe

Es la pantalla del iceberg: por cada nivel, los puntos que mejor lo representan, para que el alumno toque los que reconoce y elija en qué nivel se siente cómodo.

```json
{
  "niveles": [
    { "nivel": "A1", "equivalencia": "≈ N5", "descripcion": "Una línea en el idioma de origen: qué sabe hacer alguien en este nivel",
      "puntos": [
        { "id": "presente-regular", "foco": "presente", "titulo": "Texto corto para la etiqueta (máximo 30 caracteres)", "ejemplo": "un ejemplo en el idioma objetivo" }
      ] }
  ]
}
```

- Seis niveles, de A1 a C2. Entre 5 y 8 puntos por nivel; los de A1 y A2 son lo más visible (verbo «ser», presente, preguntas básicas…).
- Cada punto usa el `id` y el `foco` de un punto de `curriculo.json`. Así lo que se marca pasa al nivel vivo.
- Si hay `escritura.md`, el primer punto de A1 es la escritura (por ejemplo, «Leo hiragana y katakana»).
- `equivalencia` solo si hay `equivalencias` en `academia.json`.

## 8. `test-nivel.json`: test de lectura de 20 preguntas

```json
{
  "instrucciones": "Una línea en el idioma de origen",
  "preguntas": [
    { "nivel": "A1", "texto": "Texto corto en el idioma objetivo", "lectura": "opcional: el mismo texto con furigana, pinyin o romanización, solo en A1", "pregunta": "Pregunta en el idioma de origen", "opciones": ["…", "…", "…", "…"], "correcta": 1, "explicacion": "Por qué, en el idioma de origen" }
  ]
}
```

- **Exactamente 20 preguntas: 4 por nivel de A1 a C1**, en orden de dificultad.
- Cada pregunta mide comprensión lectora: un texto del nivel (de una frase en A1 a un párrafo de 80–120 palabras en C1) y una pregunta sobre lo que dice, no sobre una palabra suelta.
- 4 opciones, una sola correcta, todas plausibles. `correcta` es el índice (desde 0). Reparte la correcta entre las cuatro posiciones.
- Los textos usan la gramática y el vocabulario de su nivel en `curriculo.json` y `vocabulario/`.
- La app corrige sola: un nivel se supera con 3 de 4, y recomienda empezar en el primero que no se supera.

## 9. Al terminar

Repasa que existan y se lean: `academia.json`, `idioma.md`, `escritura.md` (si toca), `curriculo.json`, un `gramatica/<id>.md` por punto, `gramatica/categorias.json`, `vocabulario/A1.json` … `C2.json`, `iceberg.json` y `test-nivel.json`. Termina con un resumen de cinco líneas en el idioma de origen: qué rasgos mandan en el idioma, cuántos puntos hay por nivel, qué recursos externos recomiendas (si los hay) y qué fuentes usaste.
