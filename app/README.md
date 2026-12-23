# Language Academy · app de escritorio

Tauri 2 + SvelteKit (Svelte 5) + TypeScript + SQLite. Por qué este stack: [docs/stack.md](../docs/stack.md).

## Preparar Fedora (una vez)

Hacen falta tres cosas: Rust (compila la parte nativa), Node.js 22 o más (compila la interfaz) y las librerías de WebKitGTK.

1. **Rust**, con rustup. No uses el paquete `cargo` de dnf: suele ir por detrás de lo que pide Tauri.

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
   source "$HOME/.cargo/env"     # o abre una terminal nueva
   cargo --version               # debe responder, p. ej. cargo 1.9x
   ```

2. **Librerías del sistema y Node.js**:

   ```sh
   sudo dnf group install "c-development"
   sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file \
     libappindicator-gtk3-devel librsvg2-devel libxdo-devel nodejs
   node --version                # debe ser v22 o más
   ```

Si `npm run tauri dev` dice `failed to run 'cargo metadata'`, es que la terminal no encuentra `cargo`: falta el paso 1 o el `source "$HOME/.cargo/env"`.

## Arrancar

```sh
cd app
npm install
npm run tauri dev
```

Al arrancar sale la **biblioteca**: una carta por academia de `outputs/<origen>-<objetivo>/` (por ejemplo `outputs/es-tr`, turco para quien habla español). La carpeta `outputs/` se busca junto al repositorio, subiendo desde la carpeta actual o la del ejecutable; también se puede fijar con `LANGUAGE_ACADEMY_OUTPUTS=/ruta/outputs` o en **Ajustes**. Está en `.gitignore`: es de cada usuario. Cómo funciona todo: [docs/academias.md](../docs/academias.md).

Si la carpeta del repositorio aún tiene los cursos de antes (el turco en la raíz y `cursos/*`), la biblioteca ofrece **traerlos** a `outputs/`, con tu progreso. En el repositorio actual ya no están ([docs/academias.md](../docs/academias.md#cursos-de-antes)).

En el navegador (`npm run dev`, sin Tauri) se enseña `../outputs/es-tr` si existe, o la academia de prueba de `src-tauri/fixtures/academia`.

Tu progreso (palabras dominadas, respuestas, repaso, eventos) va en SQLite dentro de cada academia: `outputs/<id>/academia.db`. Las dominadas se copian además a `analitica/dominadas.json` y viajan en el JSON exportado, campo `dominadas`, para que Claude y Cursor las tengan en cuenta.

Para abrir directamente una carpeta sin pasar por la biblioteca (desarrollo): `LANGUAGE_ACADEMY_CURSO=/ruta/a/la/academia npm run tauri dev`.

## Atajos y tamaño

`Ctrl+?` enseña todos los atajos, `Ctrl+,` abre Ajustes y `Ctrl` con `+`, `−` o `0` cambia el tamaño de la app. En **Ajustes** se eligen el tamaño de la letra de las historias y tu nombre para el saludo; los dos se guardan en el equipo.

## Empaquetar

```sh
npm run tauri build   # .rpm, .deb y AppImage en src-tauri/target/release/bundle/
```

## Una academia nueva

Desde la biblioteca, **Crear nueva academia**: eliges el idioma que hablas y el que quieres aprender (con su variante y bandera) y la app lanza Claude Code (`claude -p`) dentro de `outputs/<origen>-<objetivo>/` con los pasos de [docs/comandos/nueva-academia.md](../docs/comandos/nueva-academia.md). Hace falta tener [Claude Code](https://code.claude.com/docs/en/setup) instalado y con la sesión iniciada; usa tu cuenta de Claude, sin clave de API. Claude solo puede leer y escribir archivos y buscar en la web (sin `Bash`). Si no lo tienes, **Copiar instrucciones** da el mismo texto para Cursor u otro agente.

Cuando está montada, eliges nivel: el iceberg (lo que reconoces de cada nivel) y un test de lectura de 20 preguntas que corrige la propia app.

- Un solo ejecutable para todas las academias. En Fedora salen `.rpm`, `.deb` y AppImage; el `.exe` (NSIS) y el `.msi` se compilan en Windows o desde GitHub → Actions → **Ejecutable** → *Run workflow*.
- El identificador sigue siendo `com.rubeniriso.turkishacademy`: así la app encuentra el SQLite de antes y lo copia a `outputs/es-tr/academia.db` al abrir el turco por primera vez.
- La interfaz sigue en español; la traducción al idioma de origen va en un issue aparte (#44).

## Probar

```sh
npm run check                       # tipos de Svelte y TypeScript
cd src-tauri && cargo test          # biblioteca, lectura de academias (fixtures/academia) y SQLite
python3 ../programa/convertir_dia.py 1 --curso ../outputs/es-tr   # regenera un día de tu academia y lo valida
```

`npm run dev` sin Tauri también funciona en el navegador (http://localhost:1420): lee el repo a través de Vite y guarda lo tuyo en el navegador. Sirve para trabajar la interfaz sin compilar Rust.

## Estructura

| Ruta | Qué |
| --- | --- |
| `src/routes/+page.svelte` | Panel |
| `src/routes/dias/` | Grid de días, del más reciente al más antiguo |
| `src/routes/dia/[n]/` | Día: antes de leer → historia → ejercicios |
| `src/routes/vocabulario/` | Todas las palabras, con el toggle de dominada |
| `src/routes/ajustes/` | Carpeta del repositorio |
| `src/lib/components/Texto.svelte` | Hover con traducción, subrayado de puntos, clic para dominar |
| `src/lib/components/Ejercicios.svelte` | Bloques de ejercicios con guardado automático |
| `src/lib/api.ts` | Llamadas a Rust (o al repo vía Vite en el navegador) |
| `src-tauri/src/repo.rs` | Lee `dias/`, `analitica/` y `programa/` |
| `src-tauri/src/db.rs` | SQLite: dominadas, respuestas, ajustes y eventos |
