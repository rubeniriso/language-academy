# Cómo se prepara un idioma nuevo

El mismo procedimiento para cualquier par de idiomas. El turco desde el español (`outputs/es-tr`, antes en la raíz del repositorio) es el ejemplo hecho: cada paso dice qué archivo del turco le corresponde.

Vocabulario: **objetivo** es el idioma que se aprende; **origen**, el que habla el alumno. Las explicaciones, traducciones y glosas van en el de origen.

Todo esto lo hace `/nuevo-idioma <objetivo> <origen> <nivel>` (por ejemplo `/nuevo-idioma de es B1`), en Claude Code o en Cursor con cualquier modelo (Claude, Grok, GPT…). Los pasos del comando están en [comandos/nuevo-idioma.md](comandos/nuevo-idioma.md). Los scripts de Python validan cada paso, así que el resultado no depende del modelo: si `comprobar` pasa, el curso está bien formado.

## 0. Crear la carpeta

```sh
python3 programa/crear_curso.py nuevo --objetivo de --origen es --nivel B1
```

Crea `cursos/de-es/` con `curso.json`, `idioma.md` (la plantilla del análisis) y las carpetas `dias/`, `gramatica/`, `analitica/` y `programa/lexico/`. La meta por defecto es dos niveles por encima (B1 → C1); se cambia con `--meta`.

## 1. Perfil del idioma → `idioma.md` y `curso.json`

Rellenar `idioma.md` contestando cada pregunta con fuentes (ver «Fuentes» abajo). Lo que sale de aquí:

| Qué | Dónde | En turco |
| --- | --- | --- |
| Escritura, alfabeto en orden, mayúsculas especiales, letras que ordenan como otra | `curso.json` → `objetivo.escritura`, `alfabeto`, `minusculas`, `equivalentes`, `direccion` | `abcçdefgğhıijklmnoöprsştuüvyz`, I → ı |
| Tipo morfológico (aglutinante, flexivo, aislante) y lo que manda en la frase (casos, género, aspecto, tonos, clasificadores, partículas, orden de palabras) | `idioma.md`, sección 2 | Aglutinante, SOV, armonía vocálica, seis casos |
| Normas de corrección: lo que nunca puede salir mal en un texto del curso | `idioma.md`, sección 4 (equivale a «Normas de turco» de AGENTS.md) | Armonía en todos los sufijos, `p/ç/t/k`, apóstrofo en nombres propios |
| Fuentes de referencia para comprobar formas antes de publicarlas | `idioma.md`, sección 5 | TDK |
| Puentes y trampas desde el idioma de origen: lo que se parece, lo que no existe, los calcos típicos | `idioma.md`, sección 3 | `açım`, no «tengo hambre» calcado |

Si el alfabeto no es una lista corta de letras (chino, japonés), se deja `alfabeto` vacío y la app ordena con `Intl.Collator` del código del idioma.

## 2. Currículo A1–C2 → `curriculo.json`

Lista de puntos de gramática, de A1 a C2, en el orden en que se enseñan. Esquema: [curriculo.schema.json](curriculo.schema.json). Ejemplo: `curriculo.json` de `outputs/es-tr` (turco).

- Un punto por tema de gramática, con `id` (el archivo de `gramatica/`), `foco` (el nombre corto que se usa en `progreso.json`), `titulo`, `categoria` y `nivel`.
- El nivel de cada punto sale del programa oficial del idioma alineado con el MCER (Goethe/Profile Deutsch, Plan curricular del Cervantes, CIEP/DELF, JLPT para japonés como aproximación, programa Maarif para turco…). Si no hay programa oficial, cruzar dos manuales de referencia y marcarlo como inferido en `idioma.md`.
- Dentro de un nivel, el orden es el de la dependencia: lo que hace falta para entender el siguiente punto va antes (en turco, armonía antes que cualquier sufijo).
- `tipos_error`: de 3 a 6 tipos de error que se puedan contar en una corrección y que digan qué repasar. Salen de las normas del paso 1.
- `tipos_dia` y `tematicas`: la rotación de historias. Se pueden copiar las del turco y adaptar las temáticas a la cultura del idioma.

## 3. Gramática → `gramatica/`

Un archivo por punto del currículo, con el mismo frontmatter que el turco (AGENTS.md, «Guía de gramática antes de los ejercicios»): `titulo`, `categoria`, `orden`, `foco`, `nivel`, `estado`. Las categorías van en `gramatica/categorias.json`.

- Los puntos del nivel de partida y el siguiente, en `completo`: cómo se forma (tabla), usos, ejemplos y excepciones.
- El resto puede nacer en `resumen` (qué es y un ejemplo). Se amplía cuando pasa a ser foco, antes de escribir ese día.
- Explicación en el idioma de origen; ejemplos en el idioma objetivo, en cursiva. Negrita dentro de una palabra en cursiva: cursiva con guion bajo (`_oku**duğum** kitap_`); lo comprueba `npm run gramatica`.

## 4. Niveles del alumno → `analitica/` y `programa/estado.json`

```sh
python3 programa/crear_curso.py progreso cursos/de-es            # con el nivel de curso.json
python3 programa/crear_curso.py progreso cursos/de-es --nivel A2  # si el alumno dice otro nivel
```

- Los puntos de niveles por debajo del de partida nacen en «medio»: el alumno los reconoce, pero eso no es dominarlos (la misma regla que una casilla marcada en AGENTS.md).
- Los del nivel de partida y los de arriba nacen en «desconocido».
- Los focos van del primer punto del nivel de partida hasta la meta, en el orden del currículo.
- `fallos.json` empieza a cero con los `tipos_error` del currículo.

## 5. Comprobar y escribir el día 1

```sh
python3 programa/crear_curso.py comprobar cursos/de-es
```

Después, `/nuevo-dia` dentro de la carpeta del curso, con las mismas reglas de AGENTS.md: un foco, historia escrita para ese foco, guía de gramática, drill y cierre. `programa/convertir_dia.py 1 --curso cursos/de-es` genera `dias/01/dia.json`.

## 6. En la app

Este procedimiento es el de los cursos del repositorio (`cursos/`). Para una academia nueva de la biblioteca, la app usa [comandos/nueva-academia.md](comandos/nueva-academia.md), que añade la escritura, el vocabulario por nivel, el iceberg y el test de nivel. Un curso de `cursos/` se pasa a la biblioteca con «Traer a la biblioteca» ([academias.md](academias.md)).

## Fuentes, por orden de preferencia

1. El marco: Consejo de Europa, *CEFR Companion Volume* (2020).
2. El programa oficial del idioma alineado con el MCER, o el del examen oficial.
3. Una gramática académica de referencia del idioma.
4. El diccionario normativo o de uso para comprobar formas (TDK para turco, Duden para alemán, RAE para español…).

Cada afirmación del análisis que no salga de una fuente se marca como *(inferido)*, como en [niveles-b1-c1.md](niveles-b1-c1.md).
