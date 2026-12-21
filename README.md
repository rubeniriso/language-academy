# Language Academy

Historias y ejercicios para aprender un idioma desde otro, de A1 a C2. Cada día dura una hora y media y tiene un solo foco. El primer curso es **Turkish Academy**: turco desde español, B1 → C1. El repositorio tiene la app y las reglas; el contenido de cada academia (días, gramática, progreso) vive en `outputs/`, en el equipo de cada uno.

## Academias

La app abre una **biblioteca**: cada carpeta `outputs/<origen>-<objetivo>/` es una academia (`outputs/es-tr` es turco para quien habla español). `outputs/` está en `.gitignore`, así que cada usuario tiene las suyas. Todo el detalle: [docs/academias.md](docs/academias.md).

- **Crear una academia**: en la app, «Crear nueva academia». Eliges los dos idiomas y la app lanza Claude Code, que monta el análisis del idioma, el currículo A1–C2, el vocabulario, la gramática, el iceberg de niveles y un test de 20 preguntas. Sin Claude Code, «Copiar instrucciones» sirve para Cursor u otro agente.
- **Estudiar**: historias con ejercicios, guías de gramática y repaso SRS. Para corregir la hoja y escribir el día siguiente, `/corregir` y `/nuevo-dia` en Claude Code o Cursor, abiertos en la carpeta de la academia.
- **Corregir y escribir días**: en tu equipo, con Claude Code o Cursor abiertos en el repositorio o en la carpeta de la academia (`/corregir`, `/nuevo-dia`). Lo que escriben queda en `outputs/`, no en GitHub.
- **Ejecutable**: uno solo para todas las academias. `cd app && npm run tauri build`, o GitHub Actions → «Ejecutable».

## El curso de turco

El día abre con una introducción en español. Después va la historia en dos columnas: el turco a la izquierda y el glosario a la derecha, en orden alfabético turco. La traducción de las frases queda al final. El drill va en un PDF rellenable.

| Dónde | Qué |
| --- | --- |
| `app/` | App de escritorio (Tauri + Svelte). Cómo arrancarla: [app/README.md](app/README.md) |
| `AGENTS.md` | Cómo se escribe el día siguiente (Cursor y Claude) |
| `CLAUDE.md`, `.claude/commands/`, `.cursor/commands/` | Perfil de Claude y comandos `/corregir`, `/nuevo-dia` y `/nuevo-idioma` para Claude Code y Cursor. Los pasos de cada uno están en `docs/comandos/` |
| `docs/` | Academias, stack de la app, niveles, analíticas, formatos JSON y cómo preparar un idioma nuevo |
| `programa/` | Plantillas, estilos y los scripts de Python de antes (`convertir_dia.py`, `crear_curso.py`…) |
| `mockups/` | Mockups navegables de la app |
| `outputs/<origen>-<objetivo>/` | Cada academia, solo en tu equipo (en `.gitignore`): `dias/`, `dia-NN/`, `gramatica/`, `analitica/`, `academia.db`… ([docs/academias.md](docs/academias.md)) |

El día siguiente se escribe al devolver la hoja rellena.
