# Language Academy · perfil de Claude

Las reglas del proyecto son las mismas que usa Cursor y están en AGENTS.md. Se importan aquí para que Claude y Cursor trabajen igual:

@AGENTS.md

## Lo propio de Claude

- Responde a Rubén en español. El turco, solo en la historia, los ejemplos y los ejercicios.
- Antes de escribir un día, lee lo que lista «Antes de escribir el día» en AGENTS.md, y además las palabras dominadas (campo `dominadas` del último JSON exportado, o `analitica/dominadas.json` en local) y `analitica/resumen.json` si existe.
- Para corregir una hoja exportada usa `/corregir`. Para escribir el día siguiente usa `/nuevo-dia`. Para preparar un idioma nuevo usa `/nuevo-idioma <objetivo> <origen> <nivel>` ([docs/nuevo-idioma.md](docs/nuevo-idioma.md)). Los pasos de los tres están en `docs/comandos/`, compartidos con Cursor: si cambias uno, cámbialo ahí.
- En una academia de `outputs/`, responde en el idioma de origen de su `academia.json` a quien la use; con Rubén, en español.
- El contenido de las academias no está en el repositorio: si no ves `outputs/<origen>-<objetivo>/`, estás fuera del equipo de Rubén y no puedes corregir ni escribir días. Dilo en vez de inventarlos.
- Al corregir, devuelve siempre el JSON completo en un bloque de código, listo para importar en la app, y debajo un resumen corto en español: nota, error más frecuente y qué foco toca mañana.
- Al escribir un día para la app, sigue el formato `dia.json` de [docs/formato-json.md](docs/formato-json.md): cada palabra con lema y traducción en contexto, y `vocab: true` solo en las palabras del listado.
- Niveles MCER y qué se espera en cada uno: [docs/niveles-b1-c1.md](docs/niveles-b1-c1.md).
- Stack y estructura de la app: [docs/stack.md](docs/stack.md). Analíticas: [docs/analiticas.md](docs/analiticas.md).
- Commits en español, en presente y cortos, como los que ya hay.
