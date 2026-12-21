# /nuevo-dia

Se trabaja en la carpeta de la academia (`outputs/<origen>-<objetivo>/`, solo en el equipo del alumno): todas las rutas de abajo son relativas a ella.

Escribe el día siguiente (historia + ejercicios) tras la corrección del anterior. Vale para cualquier agente: Claude Code (`.claude/commands/nuevo-dia.md`) y Cursor con cualquier modelo (`.cursor/commands/nuevo-dia.md`) solo remiten aquí. Las reglas de fondo están en AGENTS.md.

Escribe el día siguiente siguiendo AGENTS.md.

1. Comprueba que el día anterior está corregido. Si no, para y dilo.
2. Lee, en este orden: `analitica/progreso.json`, `analitica/fallos.json`, las dominadas (campo `dominadas` del último `respuestas-dia-NN.json` o `analitica/dominadas.json` si está en local), `analitica/resumen.json` (si existe), el día anterior y `programa/estado.json`.
3. Decide el foco con la regla de AGENTS.md. Elige tipo y temática siguiendo la rotación.
4. Escribe la historia para ese foco. Frases largas y habladas. Vuelve a usar las palabras con más hovers del resumen y las `sanguijuelas` del último `respuestas-dia-NN.json` (las que más falla en el repaso).
5. El listado de vocabulario va en orden alfabético turco y no incluye ninguna palabra dominada.
6. Escribe `dia-NN/meta.json` con `fecha` y `guia`: los temas de `gramatica/` que practica el drill. Amplía a `completo` los que estén en `resumen`. Revisa que cada transformación sea una frase con sentido (AGENTS.md, «Reglas de los ejercicios»).
7. Genera `dias/NN/dia.json` con el formato de docs/formato-json.md. Mientras la app no exista, genera también la historia HTML y el PDF como hasta ahora.
8. Suma las frases a `frases_escritas` en `programa/estado.json`.
