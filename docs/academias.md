# Academias y biblioteca

La app abre una **biblioteca de academias**. Cada academia es una carpeta `outputs/<origen>-<objetivo>/`: primero el idioma que habla el alumno y después el que aprende. `outputs/es-tr` es turco para quien habla español; `outputs/tr-es`, español para quien habla turco.

`outputs/` está en `.gitignore`: el contenido y el progreso son de cada usuario y no están en GitHub. Los días se corrigen y se escriben en ese equipo, con Claude Code o Cursor (`/corregir`, `/nuevo-dia`). Ojo: es el orden contrario al de los antiguos `cursos/<objetivo>-<origen>/`, donde `cursos/es-tr` era el español de Sena.

## Qué hay en una academia

| Archivo | Qué es | Quién lo escribe |
| --- | --- | --- |
| `academia.json` | Idiomas y variantes, banderas, nivel de partida y meta, estado (`montando`, `nivel`, `lista`) | La app crea el esqueleto, Claude lo completa |
| `idioma.md` | Cómo funciona el idioma: escritura, gramática, trampas desde el idioma de origen, normas de corrección, fuentes, niveles | Claude |
| `escritura.md` | Solo si el idioma no usa el alfabeto del alumno: cómo se enseña y recursos externos gratuitos para aprender a leerlo | Claude |
| `curriculo.json` | Puntos de gramática de A1 a C2, en orden de enseñanza ([curriculo.schema.json](curriculo.schema.json)) | Claude |
| `vocabulario/A1.json` … `C2.json` | Palabras por nivel y tema | Claude |
| `gramatica/` | Un `.md` por punto y `categorias.json` | Claude |
| `iceberg.json` | Lo representativo de cada nivel, lo que marcó el alumno y el nivel elegido | Claude y la app |
| `test-nivel.json` | Las 20 preguntas de lectura (4 por nivel, A1–C1) y el resultado | Claude y la app |
| `analitica/`, `programa/estado.json` | Nivel vivo, fallos y focos, como en el turco | La app al elegir nivel; luego `/corregir` y `/nuevo-dia` |
| `dias/NN/dia.json`, `dia-NN/` | Los días | `/nuevo-dia` |
| `academia.db` | SQLite del alumno: respuestas, correcciones importadas, repaso SRS, dominadas | La app |
| `.montaje/registro.jsonl` | Todo lo que dijo Claude al montarla, corregir o escribir un día | La app |
| `respuestas/respuestas-dia-NN.json` | La hoja que la app le pasa a Claude al pedir la corrección desde el paso «Corrección» | La app |

## Crear una academia

1. **Biblioteca → Crear nueva academia.** Se eligen los dos idiomas de una lista con los principales de Duolingo (sin idiomas inventados) y su variante (inglés británico o americano, portugués de Portugal o de Brasil…). La variante decide la bandera y la norma que se enseña.
2. **Montaje.** La app escribe `academia.json` y lanza Claude Code en la carpeta:

   ```sh
   claude -p "<encargo>" --output-format stream-json --verbose \
     --allowedTools "Read,Write,Edit,Glob,Grep,WebSearch,WebFetch" \
     --append-system-prompt "<docs/comandos/nueva-academia.md>"
   ```

   Claude no puede ejecutar comandos (sin `Bash`), solo leer, escribir y buscar en la web. Las instrucciones van dentro del ejecutable (`include_str!`), así que valen aunque la app no esté junto al repositorio. La pantalla de montaje enseña los pasos ya escritos y lo que va haciendo Claude. Si se corta, «Continuar el montaje» lo relanza y Claude termina lo que falta.
3. **Comprobación.** Cuando Claude termina, la app comprueba lo que necesita (biblioteca.rs, `comprobar`). Si todo está, la academia pasa a `nivel`.
4. **Nivel.** Si hay `escritura.md`, se enseña primero. Después el **iceberg**: el alumno marca lo que reconoce y toca el nivel en el que se siente cómodo. Luego el **test** de 20 preguntas, que corrige la app sola: un nivel se supera con 3 de 4 y se recomienda el primero que no se supera. El alumno elige entre su nivel y el recomendado.
5. **Nivel vivo.** Lo marcado en el iceberg nace en «medio»; lo no marcado, en «desconocido». Los puntos del currículo que no están en el iceberg nacen en «medio» si son de un nivel por debajo del elegido. Los focos son lo que no está en «medio» hasta dos niveles por encima. Se escribe `analitica/progreso.json`, `analitica/fallos.json` y `programa/estado.json`, y la academia pasa a `lista`.
6. **Día 1.** Con `/nuevo-dia` en Claude Code o Cursor, en la carpeta de la academia.

## Corregir y pedir el día siguiente desde la app

En el paso «Corrección» de un día (o con «Enviar a Claude» al final de los ejercicios), la app guarda la hoja en `respuestas/respuestas-dia-NN.json` y lanza Claude Code en la carpeta de la academia, igual que el montaje: `claude -p`, sin `Bash`, con AGENTS.md, docs/formato-json.md y los pasos de `/corregir` y `/nuevo-dia` dentro del ejecutable. Claude escribe `dia-NN/correccion-dia-NN.json`, la analítica y, si se pidió, `dias/NN/dia.json` del día siguiente. Una caja de texto opcional pasa indicaciones para esa vez («la historia, la mitad de larga»).

Corregir y escribir son dos lanzamientos seguidos. La corrección aparece en el paso en cuanto está, mientras Claude sigue con la historia; el segundo solo empieza si la corrección es válida, y si se cancela a medias la corrección se queda. Las indicaciones van a la historia, o a la corrección si solo se pide corregir. En el panel se elige el modelo de la historia (Opus, Sonnet, Haiku o Fable), que se pasa como `--model <alias>` solo en ese lanzamiento: la corrección usa el que tenga puesto el Claude Code del alumno. Son alias y no versiones, así que apuntan siempre a la última; la lista está en `MODELOS` (claude.rs y ClaudeDia.svelte). Con `claude -p`, Fable puede cobrarse como créditos aparte sin preguntar, y por eso el panel lo avisa. La app recuerda el último elegido.

Al terminar hay un enlace al día nuevo. Si había una corrección importada a mano, la de Claude la sustituye. Sin Bash no se generan PDF ni HTML: la app lee el JSON.

Sin Claude Code, «Copiar instrucciones» da el mismo texto para pegarlo en Cursor u otro agente abierto en la carpeta. La biblioteca ve la academia cuando el agente termina.

## Cursos de antes

Hasta diciembre de 2026, el turco vivía en la raíz del repositorio y los otros cursos en `cursos/`. Ya no están: se quitaron después de pasarlos a `outputs/`. Siguen en el historial de git (el último commit que los tiene es el de la fusión de la PR 56). Si tienes un clon antiguo, o recuperas esa versión, la biblioteca ofrece **traerlos**: los copia a `outputs/<origen>-<objetivo>/` y escribe `academia.json` con `importada_de`. Se puede repetir: pisa el contenido, pero no `academia.db` ni las dominadas.

El SQLite de antes estaba en la carpeta de datos de cada identificador (`~/.local/share/com.rubeniriso.turkishacademy/academy.db` en Fedora). Al abrir una academia sin `academia.db`, la app lo copia con `VACUUM INTO` (incluye lo que quede en el WAL). El original no se toca.

## Un solo ejecutable

Ya no se compila uno por curso. El identificador sigue siendo `com.rubeniriso.turkishacademy`, para encontrar el SQLite de antes. `ajustes.json`, en esa misma carpeta de datos, guarda la carpeta `outputs/` elegida y la última academia abierta.
