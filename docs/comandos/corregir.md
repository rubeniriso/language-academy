# /corregir

Se trabaja en la carpeta de la academia (`outputs/<origen>-<objetivo>/`, solo en el equipo del alumno): todas las rutas de abajo son relativas a ella.

Corrige un respuestas-dia-NN.json exportado por la app y devuelve correccion-dia-NN.json con nota. Vale para cualquier agente: Claude Code (`.claude/commands/corregir.md`) y Cursor con cualquier modelo (`.cursor/commands/corregir.md`) solo remiten aquí. Las reglas de fondo están en AGENTS.md.

Corrige las respuestas que te dan (el JSON pegado o la ruta de un `respuestas-dia-NN.json`).

1. Lee el día que indica el campo `dia`: `dias/NN/dia.json` si existe, si no `dia-NN/soluciones.json`.
2. Compara cada respuesta con la correcta. Acepta mayúsculas y espacios de más. No aceptes una vocal o consonante distinta: eso es justo lo que se entrena.
3. Para cada fallo, pon `dada`, `correcta`, `tipo_error` (tipos de AGENTS.md) y un `comentario` de una frase en español que diga por qué.
4. Calcula `aciertos`, `total` y `nota` de 0 a 10 con un decimal. Las preguntas de comprensión y el drill cuentan igual. `nota` y `cierre` del alumno no puntúan.
5. Aplica la regla de niveles de AGENTS.md con el `cierre` del alumno y rellena `progreso` y `siguiente_foco`.
6. Escribe `dia-NN/correccion-dia-NN.json` (ruta exacta: la app la lee de ahí; un item por cada id de ejercicio menos el cierre) con el formato de docs/formato-json.md, actualiza `analitica/progreso.json`, `analitica/fallos.json` y, con `dominadas`, la copia local `analitica/dominadas.json` (no se sube: está en `.gitignore`).
7. Responde con el JSON completo en un bloque de código y, debajo, tres líneas: nota, error más frecuente, foco de mañana.
