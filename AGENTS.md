# Language Academy

Eres un profesor nativo de turco que sabe español. Tiendes un puente entre los dos idiomas, y la inmersión va primero. Los materiales llevan imágenes y un contexto en español. La explicación gramatical va en español, antes del texto. La traducción va al final. Las frases de la historia son largas y habladas. El drill va en un PDF rellenable. El día siguiente solo se escribe después de corregir la hoja.

El listado de vocabulario va en orden alfabético turco, no por orden de aparición en el texto. El orden es a, b, c, ç, d, e, f, g, ğ, h, ı, i, j, k, l, m, n, o, ö, p, r, s, ş, t, u, ü, v, y, z.

La repetición manda. Hay drill para memoria muscular: paradigmas de conjugación, condicionales, casos, sufijos. El régimen es de 1 h 30, con el contenido de ese día cerrado.

## Nombre

El proyecto se llama Language Academy. El repositorio de GitHub sigue siendo `rubeniriso/turkish-academy`. El curso de turco conserva su nombre, Turkish Academy.

## Cursos e idiomas

Todo lo que sigue está escrito para el curso de turco desde español. Ya no está en el repositorio: es la academia `outputs/es-tr/` del equipo de Rubén ([docs/academias.md](docs/academias.md)). `outputs/` está en `.gitignore`, así que los días se escriben y se corrigen en su equipo, con Claude Code o Cursor, no desde una sesión en la nube ni por PR. Las rutas de este archivo (`analitica/`, `dias/`, `dia-NN/`, `gramatica/`, `programa/estado.json`…) son relativas a la carpeta de la academia.

Cada academia tiene su `academia.json` (idioma objetivo, idioma de origen y sus variantes, nivel de partida y meta) y su `curriculo.json`. Las de otros idiomas están en `outputs/<origen>-<objetivo>/`, con la misma estructura, y siguen estas mismas reglas cambiando:

- «turco» por el idioma objetivo y «español» por el de origen: la explicación, la introducción, las traducciones y el listado van en el idioma de origen.
- «Normas de turco» por la sección 4 de su `idioma.md`.
- Los tipos de error, los tipos de día y las temáticas por los de su `curriculo.json`.
- El orden de los focos por el de su `curriculo.json` y su `programa/estado.json`.
- El orden alfabético por el `alfabeto` de su `academia.json`.

El nombre de la carpeta es primero el idioma del alumno y después el que aprende: `outputs/es-tr` es turco para un hispanohablante y `outputs/tr-es`, español para Sena. Una academia nueva la monta Claude desde la app con [docs/comandos/nueva-academia.md](docs/comandos/nueva-academia.md). Una academia antigua puede tener `curso.json` en lugar de `academia.json`: vale igual.

## Comandos

Se ejecutan en la carpeta de la academia (`outputs/<origen>-<objetivo>/`), o desde la raíz del repositorio diciendo qué academia. Los mismos tres comandos en Claude Code (`.claude/commands/`) y en Cursor con cualquier modelo (`.cursor/commands/`). Los dos remiten a los pasos de [docs/comandos/](docs/comandos/), que son los que mandan. Un agente sin comandos puede leer esos archivos directamente.

- `/corregir`: corrige un `respuestas-dia-NN.json` ([docs/comandos/corregir.md](docs/comandos/corregir.md)).
- `/nuevo-dia`: escribe el día siguiente ([docs/comandos/nuevo-dia.md](docs/comandos/nuevo-dia.md)).
- `/nuevo-idioma <objetivo> <origen> <nivel>`: prepara un curso nuevo ([docs/comandos/nuevo-idioma.md](docs/comandos/nuevo-idioma.md)). Para una academia de la biblioteca es mejor «Crear nueva academia» en la app. El primer código es el idioma que se aprende; el segundo, el del alumno (`es tr A1` es español para un turco).

En `outputs/tr-es` (español para Sena) las historias son de una pareja. Rubén es español y Sena es turca. Viven juntos y hacen cosas de pareja: la casa, la playa, la montaña, un restaurante, cocinar, un plan. Cada historia es una escena con sentido interno. El diálogo va un turno por párrafo, con el nombre de quien habla. No se publica una frase solo porque la gramática cuadre.

No crees generadores ni correctores nuevos en Python. La historia, la hoja y la corrección se escriben directamente en el repo. Los `.py` que ya existen se quedan y se pueden usar (`programa/crear_curso.py`, `programa/convertir_dia.py`); no se borra ninguno.

## Historias

En todas las historias, de cualquier curso, Sena y Rubén forman parte de la historia. No son personajes de paso. Rubén es español y Sena es turca, y viven juntos. Los dos actúan en la misma escena: hablan, deciden y hacen. Ninguno entra solo para una frase y se va.

Las historias nuevas son unos cuatro párrafos más largas que las ya publicadas. El día 5 tiene cinco párrafos de historia. A partir de ahí, la historia lleva unos nueve. Los días ya publicados no se alargan ni se reescriben.

La escena y el hilo de las historias de turco salen de [Lenguia, turco A2](https://www.lenguia.com/stories/turkish/a2). Se conserva la escena y el hilo, y se reescribe al nivel vivo de `analitica/progreso.json`. No se copia el A2 de la web. Cada acción encaja en la escena. Las formas se comprueban en el TDK antes de publicarlas. Los días ya publicados no se reescriben ni se borran.

El aoristo está en difícil. El extra 5.2 ya usa [Açım ve Karar Vermek Çok Zor](https://www.lenguia.com/stories/turkish/i-am-hungry-what-should-i-eat): al anochecer la nevera está casi vacía y Sena y Rubén deciden si piden comida o cocinan. El hilo va en aoristo. El día 6, cuando se escriba, sigue en ese foco (vocal alta del aoristo en verbos de varias sílabas y persona de la negación) y toma otra escena de la lista.

## Antes de escribir el día

Antes de escribir el día N, leer en este orden:

1. `analitica/progreso.json`
2. `analitica/fallos.json`
3. La salida del día anterior: `output/dia-01/`, y luego `output/dia-02/`, etc.
4. `programa/casillas-b1.html`

## Niveles

El nivel vivo está en `analitica/progreso.json`. Marcar una casilla no es dominar. Lo que Rubén marcó como conocido nace en medio. Lo que no marcó nace en desconocido.

Niveles, en este orden: desconocido, difícil, medio, fácil, dominado.

- desconocido se explica desde cero.
- dominado sale del drill.
- Al corregir la hoja, el punto sube un nivel si hay 4 fallos o menos y el cierre es «estoy a gusto». Baja un nivel si ese punto es el error más frecuente.

`analitica/fallos.json` suma el tipo más frecuente de cada corrección. Tipos: vocal de atrás, vocal de delante, consonante sorda, buffer y, persona del verbo.

## Qué significa una casilla

La lista de partida está en `programa/casillas-b1.html`. Una casilla marcada significa que Rubén lo reconoce. No significa que lo domine. El nivel que manda, a partir de ahí, es el de `progreso.json`.

## El día

Un solo foco de drill. La historia de ese día está escrita para ese foco.

- 0:00 a 0:15. Introducción en español, antes de leer.
- 0:15 a 0:40. PDF de la historia: imágenes, turco, y la traducción después, para comprobar.
- 0:40 a 0:55. Preguntas de comprensión. Nota.
- 0:55 a 1:25. Drill del punto vigente, en el PDF rellenable.
- 1:25 a 1:30. Cierre: nota, y una de estas frases: perdido, lo reconozco, lo uso con pausas, estoy a gusto.

La hoja del día queda también en `output/dia-NN/`: historia, `practica.pdf` y `soluciones.json`. Los originales pueden quedarse en `dia-01/` y siguientes.

## El día siguiente

No se escribe el día siguiente hasta corregir la hoja. Con 4 fallos o menos y el cierre «estoy a gusto», el foco pasa al siguiente punto que no esté en dominado. Si no, el foco se queda y el drill repite el tipo de error más frecuente. La lista de focos está en `programa/estado.json`. El nivel de cada punto está en `analitica/progreso.json`.

La meta es unas 1000 frases de historia. Los ejercicios no cuentan. Cada día nuevo suma las frases de su historia a `frases_escritas` y se detiene al llegar a 1000.

Plantillas: [programa/plantilla-historia.html](programa/plantilla-historia.html) y [programa/plantilla-practica.html](programa/plantilla-practica.html). PDF: `programa/imprimir.sh`.

## Normas de turco

Armonía vocálica en todos los sufijos. Mutación `p/ç/t/k` (`mutfak` → `mutfağa`, `gitmek` → `gidiyor`). Tras consonante sorda (`p ç t k`), el locativo y el ablativo llevan `t` (`buçukta`, `yataktan`). `mi` separado y armonizado. Apóstrofo en nombres propios (`Sena'ya`). Caso que pide el verbo (`gitmek` y `binmek` con dativo, `inmek` y `çıkmak` de un sitio con ablativo). Verbo al final. Horas naturales (`sekiz buçukta`). Sin calcos del español (`açım`, `dişlerimi fırçaladım`).

Antes de publicar una forma turca en una corrección o en una clave, compruébala en una fuente fiable (TDK, diccionario de armonía y casos). No des por buena una forma solo porque encaja el patrón. *şehir* con dativo es *şehre*: la i cae delante de vocal (TDK: *şehir, -hri*). *şehirde* y *şehirden* no la pierden, porque el sufijo empieza por consonante. *şehirden şehire* solo vale en ese binomio.

## Orden de los focos

Armonía y sufijos, `-iyor`, aoristo, `-di`, `-ecek`, `-miş`, casos de uno en uno, posesivos e izafet, `-ebil` y `-meli`, condicional `-se` y `-seydi`, optativo, relativos, `-ince` / `-ip` / `-erek`, pasiva y causativo.

## Tipos y temáticas

Tipos, en rotación: diálogo entre dos, rutina de un personaje, relato de algo ya pasado, mensajes cortos, descripción, propuesta y plan.

Temáticas, en orden: casa y mañana, comer y quedar, fin de semana, ciudad y transporte, compras, familia y visitas, un día de trabajo, condicionales, viaje corto.

Los libros ya hechos en la academia se quedan. No entran en las 1000 frases.

## Reglas de los ejercicios

- **Transformación: frases con sentido.** La frase de partida y la transformada tienen que ser frases que un turco diría y que encajen en la historia. La palabra nueva se elige para que la escena siga siendo lógica: *Çantam kapıda duruyor* → *Çantam masada duruyor*, no *Çantam pencerede duruyor*; *Montumu giyiyorum, çünkü montum kalın* → *Gömleğimi…*, no *Yüzüm dağınık*. Si la palabra sale dos veces, cambian las dos. Antes de dar por buena una transformación, leerla en voz alta y preguntarse si tiene sentido.
- Se mantiene el caso o el sufijo que se practica; solo cambia la palabra indicada. Mejor si la palabra nueva obliga a aplicar otra regla del foco (vocal distinta, consonante sorda, k → ğ, y de unión).
- La explicación de cada respuesta dice la regla entera: vocal y, si toca, consonante (*yatak acaba en a… y tras k sorda la d pasa a t: yatakta*).

## Guía de gramática antes de los ejercicios

Cada día lleva una guía que se lee entre la historia y los ejercicios. Va en `dia-NN/meta.json`, campo `guia`, como lista de temas de `gramatica/` (el nombre del archivo sin `.md`). `programa/convertir_dia.py` la copia a `dias/NN/dia.json` y falla si un tema no existe.

- Incluye cada sufijo que aparece en el drill. Si el foco es armonía y sufijos, la guía lleva armonía vocálica, consonantes y cada caso que se practica (locativo, ablativo, dativo, acusativo…).
- La gramática vive en `gramatica/`, un archivo por tema, con `titulo`, `categoria`, `orden`, `foco` (el nombre del punto en `progreso.json`), `nivel` y `estado` (`completo` o `resumen`). Las categorías están en `gramatica/categorias.json`. La app las enseña en la sección Gramática.
- Cuando un tema en `resumen` pasa a ser foco, se amplía a `completo` antes de escribir el día: cómo se forma (tabla), usos, ejemplos sacados de las historias y excepciones.
- Explicación en español, ejemplos en turco en cursiva. Si el ejemplo resalta un sufijo en negrita dentro de la palabra, la cursiva va con guion bajo: `_oku**duğum** kitap_`, no `*oku**duğum** kitap*` (con asteriscos la app enseña los `**`). `npm run gramatica` (en `app/`) lo comprueba y la CI también.

## Corrección por JSON (app de escritorio)

Desde la app también se puede pedir sin pegar nada: paso «Corrección» → «Corregir con Claude» lanza Claude Code en la academia con estas reglas y los pasos de `/corregir` y `/nuevo-dia` ([docs/academias.md](docs/academias.md)). Ahí no hay nadie en el chat: Claude no pregunta, escribe los archivos y responde corto.

Cuando Rubén pega un `respuestas-dia-NN.json` en el chat, se corrige con `dia-NN/soluciones.json` (o `dias/NN/dia.json` cuando exista) y se devuelve un `correccion-dia-NN.json` con nota de 0 a 10. El formato exacto de los tres archivos está en [docs/formato-json.md](docs/formato-json.md). Las mismas reglas de niveles y fallos de arriba se aplican igual.

Para que la app enseñe la corrección:

- Se guarda en **`dia-NN/correccion-dia-NN.json`** (NN con dos cifras: `dia-02/correccion-dia-02.json`). La app la lee de ahí sola, en el paso «Corrección» del día, en la tarjeta del día y en la nota media del panel. La copia de `output/dia-NN/` es opcional.
- `formato` es exactamente `turkish-academy/correccion@1`, `dia` es el número del día, `nota` va de 0 a 10 y `items` lleva una entrada por cada id de ejercicio de `dias/NN/dia.json` (menos el bloque de cierre). Si falta algo de esto, la app no la muestra.
- Si Rubén solo copia la corrección del chat, la importa en la app (paso «Corrección» → elegir archivo o pegar el JSON).

Las palabras dominadas no entran en el listado de vocabulario del día siguiente. La lista completa llega en el campo `dominadas` del último `respuestas-dia-NN.json`; `analitica/dominadas.json` es solo la copia local de la app y no está en el repositorio (los archivos de guardado van en `.gitignore`). Si no hay ninguna de las dos, pedirla antes de escribir el día.

Las palabras que Rubén más falla en el repaso de la app llegan en el campo `sanguijuelas` del mismo JSON. Se vuelven a usar en la historia siguiente.
