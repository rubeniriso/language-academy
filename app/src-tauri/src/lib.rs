mod biblioteca;
mod claude;
mod db;
mod repo;
mod srs;

use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{Manager, State};

struct App {
    /// El SQLite de la academia abierta (`outputs/<id>/academia.db`). En memoria si no hay ninguna.
    db: Mutex<db::Db>,
    /// La carpeta de la academia abierta.
    repo: Mutex<Option<PathBuf>>,
    /// La carpeta outputs/ con todas las academias.
    outputs: Mutex<Option<PathBuf>>,
    /// Carpeta de datos de la app: ajustes.json y, de antes, el SQLite de cada curso.
    datos: PathBuf,
    /// Montajes con Claude, por id de academia.
    montajes: Mutex<HashMap<String, claude::Compartido>>,
    /// Corrección o día nuevo pedido a Claude desde la academia abierta (uno a la vez).
    trabajo_dia: Mutex<Option<TrabajoDia>>,
}

/// Qué se le pidió a Claude sobre un día, y su salida.
struct TrabajoDia {
    academia: PathBuf,
    dia: i64,
    extra: Option<i64>,
    corregir: bool,
    siguiente: bool,
    /// Alias del modelo elegido para la historia.
    modelo: Option<String>,
    /// Si ya se ha visto la corrección que ha dejado Claude.
    corregido: bool,
    /// Días que había al lanzar, para saber cuál es el nuevo.
    dias_antes: Vec<(i64, Option<i64>)>,
    desde: std::time::SystemTime,
    m: claude::Compartido,
}

type R<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

impl App {
    fn repo(&self) -> R<PathBuf> {
        self.repo
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| "No hay ninguna academia abierta. Elige una en la biblioteca.".into())
    }

    fn outputs(&self) -> R<PathBuf> {
        self.outputs
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| "No encuentro la carpeta outputs/. Elígela en Ajustes.".into())
    }

    fn academia(&self, id: &str) -> R<PathBuf> {
        biblioteca::carpeta(&self.outputs()?, id)
    }

    fn ajustes(&self) -> biblioteca::Ajustes {
        biblioteca::leer_ajustes(&self.datos)
    }

    /// Abre la carpeta `dir` como academia: su SQLite (migrado del de antes si hace falta) y sus dominadas.
    fn abrir(&self, dir: PathBuf) -> R<()> {
        biblioteca::migrar_db(&self.datos, &dir)?;
        let db = db::Db::abrir(&dir.join(biblioteca::DB)).map_err(err)?;
        db.importar_dominadas(&repo::leer_dominadas_archivo(&dir)).map_err(err)?;
        *self.db.lock().unwrap() = db;
        *self.repo.lock().unwrap() = Some(dir);
        Ok(())
    }
}

/// outputs/: variable LANGUAGE_ACADEMY_OUTPUTS, ajuste guardado, o junto al repositorio
/// subiendo desde la carpeta actual o la del ejecutable.
fn localizar_outputs(aj: &biblioteca::Ajustes) -> Option<PathBuf> {
    std::env::var_os("LANGUAGE_ACADEMY_OUTPUTS")
        .map(PathBuf::from)
        .or_else(|| aj.outputs.as_ref().map(PathBuf::from).filter(|p| p.is_dir()))
        .or_else(|| std::env::current_dir().ok().and_then(|d| biblioteca::buscar_outputs(&d)))
        .or_else(|| std::env::current_exe().ok().and_then(|e| e.parent().and_then(biblioteca::buscar_outputs)))
}

// ── Biblioteca ──

/// Las academias de outputs/, la carpeta y la academia abierta (si hay).
#[tauri::command]
fn biblioteca(app: State<App>) -> R<Value> {
    let out = app.outputs.lock().unwrap().clone();
    let academias = out.as_deref().map(biblioteca::listar).unwrap_or_default();
    let abierta = app.repo.lock().unwrap().as_ref().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
    // Cursos del repositorio que aún no se han pasado a outputs/.
    let raiz = out.as_deref().and_then(Path::parent);
    let pendientes: Vec<Value> = raiz
        .map(biblioteca::cursos_del_repo)
        .unwrap_or_default()
        .iter()
        .map(|c| (c, repo::leer_curso(c)))
        .filter(|(_, c)| !academias.iter().any(|a| a["id"] == json!(biblioteca::id_de(c))))
        .map(|(p, c)| json!({ "id": biblioteca::id_de(&c), "nombre": c["nombre"], "ruta": p.display().to_string() }))
        .collect();
    Ok(json!({
        "outputs": out.map(|p| p.display().to_string()),
        "academias": academias,
        "abierta": abierta,
        "ultima": app.ajustes().ultima,
        "por_importar": pendientes,
    }))
}

#[tauri::command]
fn abrir_academia(app: State<App>, id: String) -> R<()> {
    let dir = app.academia(&id)?;
    if !biblioteca::es_academia(&dir) {
        return Err(format!("outputs/{id} no tiene academia.json."));
    }
    app.abrir(dir)?;
    let mut aj = app.ajustes();
    aj.ultima = Some(id);
    biblioteca::guardar_ajustes(&app.datos, &aj)
}

#[tauri::command]
fn cerrar_academia(app: State<App>) {
    *app.repo.lock().unwrap() = None;
    *app.db.lock().unwrap() = db::Db::memoria();
}

#[tauri::command]
fn set_outputs(app: State<App>, ruta: String) -> R<()> {
    let p = PathBuf::from(&ruta);
    std::fs::create_dir_all(&p).map_err(|e| format!("{ruta}: {e}"))?;
    let mut aj = app.ajustes();
    aj.outputs = Some(p.display().to_string());
    biblioteca::guardar_ajustes(&app.datos, &aj)?;
    *app.outputs.lock().unwrap() = Some(p);
    Ok(())
}

/// Copia los cursos del repositorio (la raíz y cursos/*) a outputs/. Se puede repetir para
/// traer días nuevos: no toca academia.db ni las dominadas.
#[tauri::command]
fn importar_cursos(app: State<App>) -> R<Vec<Value>> {
    let out = app.outputs()?;
    let raiz = out.parent().ok_or("outputs/ no tiene carpeta de arriba")?.to_path_buf();
    std::fs::create_dir_all(&out).map_err(err)?;
    let mut v = vec![];
    for c in biblioteca::cursos_del_repo(&raiz) {
        v.push(biblioteca::importar_curso(&c, &out)?);
    }
    // Si la abierta se ha actualizado, se relee su SQLite (las dominadas del archivo).
    if let Ok(r) = app.repo() {
        app.abrir(r)?;
    }
    Ok(v)
}

// ── Nueva academia con Claude Code ──

#[tauri::command]
fn claude_estado() -> Value {
    match claude::detectar() {
        Some((ruta, version)) => json!({ "instalado": true, "ruta": ruta.display().to_string(), "version": version }),
        None => json!({ "instalado": false }),
    }
}

/// Crea outputs/<origen>-<objetivo>/ con academia.json. `origen` y `objetivo`: { codigo,
/// nombre, nombre_en, variante }; `banderas`: { origen, objetivo } (códigos de flag-icons).
#[tauri::command]
fn crear_academia(app: State<App>, origen: Value, objetivo: Value, banderas: Value) -> R<String> {
    let a = biblioteca::esqueleto(&origen, &objetivo, &banderas);
    let id = a["id"].as_str().unwrap_or("").to_string();
    let dir = app.academia(&id)?;
    if dir.join(biblioteca::ARCHIVO).exists() {
        return Err(format!("Ya tienes la academia {id}. Ábrela desde la biblioteca."));
    }
    biblioteca::escribir(&dir.join(biblioteca::ARCHIVO), &a)?;
    Ok(id)
}

/// Lanza (o relanza, si se cortó) el montaje de la academia con Claude Code.
#[tauri::command]
fn montar_academia(app: State<App>, id: String) -> R<()> {
    let dir = app.academia(&id)?;
    let a = repo::leer_curso(&dir);
    let (bin, _) = claude::detectar().ok_or("No encuentro Claude Code. Instálalo e inicia sesión (claude en una terminal), o usa «Copiar instrucciones».")?;
    let m = app.montajes.lock().unwrap().entry(id).or_default().clone();
    if m.lock().unwrap().vivo {
        return Err("Ya se está montando.".into());
    }
    let continuar = dir.join("idioma.md").exists();
    claude::lanzar(&bin, &dir, &claude::encargo(&a, continuar), claude::NUEVA_ACADEMIA, m)
}

#[tauri::command]
fn cancelar_montaje(app: State<App>, id: String) {
    if let Some(m) = app.montajes.lock().unwrap().get(&id) {
        claude::cancelar(m);
    }
}

/// Pasos hechos, registro y, al terminar, si la academia está completa. Si lo está, pasa
/// a estado «nivel» (iceberg y test).
#[tauri::command]
fn estado_montaje(app: State<App>, id: String) -> R<Value> {
    let dir = app.academia(&id)?;
    let (lineas, fin, corriendo) = match app.montajes.lock().unwrap().get(&id) {
        Some(m) => {
            let g = m.lock().unwrap();
            let n = g.lineas.len();
            (g.lineas[n.saturating_sub(60)..].to_vec(), g.fin.clone(), g.vivo)
        }
        None => (vec![], None, false),
    };
    let mut a = repo::leer_curso(&dir);
    let problemas = if corriendo { vec![] } else { biblioteca::comprobar(&dir) };
    if !corriendo && problemas.is_empty() && biblioteca::estado(&a) == "montando" {
        a["estado"] = json!("nivel");
        biblioteca::escribir(&dir.join(biblioteca::ARCHIVO), &a)?;
    }
    Ok(json!({
        "academia": biblioteca::resumen(&dir),
        "pasos": biblioteca::pasos(&dir),
        "corriendo": corriendo,
        "lineas": lineas,
        "fin": fin,
        "problemas": problemas,
    }))
}

/// El texto para pegar en Cursor u otro agente.
#[tauri::command]
fn instrucciones_academia(app: State<App>, id: String) -> R<String> {
    let dir = app.academia(&id)?;
    Ok(claude::instrucciones(&repo::leer_curso(&dir), &dir))
}

/// escritura.md o idioma.md de una academia, para enseñarlos antes de elegir nivel.
#[tauri::command]
fn texto_academia(app: State<App>, id: String, archivo: String) -> R<Option<String>> {
    if !["escritura.md", "idioma.md"].contains(&archivo.as_str()) {
        return Err(format!("{archivo} no se puede leer desde aquí"));
    }
    Ok(std::fs::read_to_string(app.academia(&id)?.join(archivo)).ok())
}

// ── Nivel de partida: iceberg y test ──

#[tauri::command]
fn get_iceberg(app: State<App>, id: String) -> R<Value> {
    let dir = app.academia(&id)?;
    let s = std::fs::read_to_string(dir.join("iceberg.json")).map_err(|e| format!("iceberg.json: {e}"))?;
    serde_json::from_str(&s).map_err(err)
}

#[tauri::command]
fn get_test(app: State<App>, id: String) -> R<Value> {
    biblioteca::test_sin_soluciones(&app.academia(&id)?)
}

#[tauri::command]
fn corregir_test(app: State<App>, id: String, respuestas: Vec<Option<usize>>) -> R<Value> {
    biblioteca::corregir_test(&app.academia(&id)?, &respuestas)
}

#[tauri::command]
fn guardar_nivel(app: State<App>, id: String, conocidos: Vec<String>, nivel: String, test: Option<Value>) -> R<Value> {
    biblioteca::guardar_nivel(&app.academia(&id)?, &conocidos, &nivel, test)
}

#[tauri::command]
fn get_repo(app: State<App>) -> Option<String> {
    app.repo.lock().unwrap().as_ref().map(|p| p.display().to_string())
}

/// academia.json de la academia abierta: idioma objetivo y de origen, alfabeto, nombre.
#[tauri::command]
fn get_curso(app: State<App>) -> R<serde_json::Value> {
    Ok(repo::leer_curso(&app.repo()?))
}

#[tauri::command]
fn list_dias(app: State<App>) -> R<Vec<repo::DiaResumen>> {
    let r = app.repo()?;
    if !r.join("dias").is_dir() {
        return Ok(vec![]);
    }
    let mut v = repo::listar_dias(&r)?;
    for d in &mut v {
        d.nota = correccion(&app, &r, d.dia, d.extra)?.and_then(|(c, _)| c["nota"].as_f64());
        let resp = app.db.lock().unwrap().respuestas(repo::clave_dia(d.dia, d.extra)).map_err(err)?;
        d.hechas = contar_hechas(&d.ejercicios, &resp);
    }
    Ok(v)
}

/// Cuántos ejercicios de la hoja tienen algo escrito.
fn contar_hechas(ejercicios: &[String], respuestas: &BTreeMap<String, String>) -> usize {
    ejercicios.iter().filter(|id| respuestas.get(*id).is_some_and(|v| !v.trim().is_empty())).count()
}

/// La importada en la app manda sobre la del repositorio. Devuelve también de dónde viene.
fn correccion(app: &App, r: &std::path::Path, dia: i64, extra: Option<i64>) -> R<Option<(Value, &'static str)>> {
    let clave = repo::clave_dia(dia, extra);
    if let Some(s) = app.db.lock().unwrap().correccion(clave).map_err(err)? {
        if let Ok(v) = serde_json::from_str::<Value>(&s) {
            return Ok(Some((v, "importada")));
        }
    }
    Ok(repo::leer_correccion(r, dia, extra).map(|v| (v, "repositorio")))
}

/// Corrección del día con las soluciones, o null si aún no está corregido.
#[tauri::command]
fn get_correccion(app: State<App>, dia: i64, extra: Option<i64>) -> R<Value> {
    let r = app.repo()?;
    Ok(match correccion(&app, &r, dia, extra)? {
        Some((c, origen)) => json!({ "correccion": c, "soluciones": repo::leer_soluciones(&r, dia, extra)?, "origen": origen }),
        None => Value::Null,
    })
}

/// Importa un correccion-dia-NN.json pegado o leído de un archivo. Devuelve el día.
#[tauri::command]
fn import_correccion(app: State<App>, dia: Option<i64>, extra: Option<i64>, texto: String) -> R<i64> {
    let v: Value = serde_json::from_str(texto.trim()).map_err(|e| format!("No es un JSON válido: {e}"))?;
    let d = repo::validar_correccion(&v, dia)?;
    let clave = repo::clave_dia(d, extra);
    let db = app.db.lock().unwrap();
    db.guardar_correccion(clave, &v.to_string()).map_err(err)?;
    db.evento("correccion_importada", Some(clave), &json!({ "nota": v["nota"] }).to_string()).map_err(err)?;
    Ok(d)
}

/// Quita la corrección importada; vuelve a verse la del repositorio, si hay.
#[tauri::command]
fn delete_correccion(app: State<App>, dia: i64, extra: Option<i64>) -> R<()> {
    app.db.lock().unwrap().borrar_correccion(repo::clave_dia(dia, extra)).map_err(err)
}

#[tauri::command]
fn get_dia(app: State<App>, dia: i64, extra: Option<i64>) -> R<Value> {
    let d = repo::leer_dia(&app.repo()?, dia, extra)?;
    app.db.lock().unwrap().evento("dia_abierto", Some(repo::clave_dia(dia, extra)), "{}").map_err(err)?;
    Ok(d)
}

#[tauri::command]
fn get_imagen(app: State<App>, dia: i64, extra: Option<i64>, src: String) -> R<String> {
    repo::leer_imagen(&app.repo()?, dia, extra, &src)
}

#[tauri::command]
fn get_progreso(app: State<App>) -> R<Value> {
    repo::leer_progreso(&app.repo()?)
}

#[tauri::command]
fn get_dialogo(app: State<App>) -> R<Value> {
    repo::leer_dialogo(&app.repo()?)
}

#[tauri::command]
fn list_gramatica(app: State<App>) -> R<Value> {
    repo::listar_gramatica(&app.repo()?)
}

#[tauri::command]
fn get_gramatica(app: State<App>, id: String) -> R<Value> {
    repo::leer_gramatica(&app.repo()?, &id)
}

#[tauri::command]
fn get_dominadas(app: State<App>) -> R<Vec<String>> {
    app.db.lock().unwrap().dominadas().map_err(err)
}

/// Marca o desmarca una palabra y reescribe analitica/dominadas.json.
#[tauri::command]
fn set_dominada(app: State<App>, lema: String, dominada: bool) -> R<Vec<String>> {
    let db = app.db.lock().unwrap();
    db.fijar_dominada(&lema, dominada).map_err(err)?;
    let v = db.dominadas().map_err(err)?;
    if let Ok(r) = app.repo() {
        repo::escribir_dominadas(&r, &v)?;
    }
    Ok(v)
}

#[tauri::command]
fn get_respuestas(app: State<App>, dia: i64, extra: Option<i64>) -> R<BTreeMap<String, String>> {
    app.db.lock().unwrap().respuestas(repo::clave_dia(dia, extra)).map_err(err)
}

#[tauri::command]
fn save_respuesta(app: State<App>, dia: i64, extra: Option<i64>, item: String, valor: String) -> R<()> {
    app.db.lock().unwrap().guardar_respuesta(repo::clave_dia(dia, extra), &item, &valor).map_err(err)
}

#[tauri::command]
fn log_evento(app: State<App>, tipo: String, dia: Option<i64>, datos: Value) -> R<()> {
    app.db.lock().unwrap().evento(&tipo, dia, &datos.to_string()).map_err(err)
}

/// Construye respuestas-dia-NN.json (docs/formato-json.md). Si llega `ruta`, lo escribe ahí.
#[tauri::command]
fn export_respuestas(
    app: State<App>,
    dia: i64,
    extra: Option<i64>,
    exportado: String,
    tiempos_min: Value,
    dominadas_nuevas: Vec<String>,
    ruta: Option<String>,
) -> R<String> {
    let db = app.db.lock().unwrap();
    let mut resp = db.respuestas(repo::clave_dia(dia, extra)).map_err(err)?;
    let cierre = resp.remove("cierre");
    let mut dominadas = db.dominadas().map_err(err)?;
    dominadas.sort();
    let sanguijuelas = db.sanguijuelas().map_err(err)?;
    let out = json!({
        "formato": "turkish-academy/respuestas@1",
        "dia": dia,
        "exportado": exportado,
        "tiempos_min": tiempos_min,
        "cierre": cierre,
        "respuestas": resp,
        "dominadas_nuevas": dominadas_nuevas,
        // Lista completa: analitica/dominadas.json no se sube al repo, así llega a Claude y Cursor.
        "dominadas": dominadas,
        // Palabras del repaso que se fallan una y otra vez: Claude las mete en la historia siguiente.
        "sanguijuelas": sanguijuelas,
    });
    let s = serde_json::to_string_pretty(&out).map_err(err)? + "\n";
    if let Some(r) = ruta {
        std::fs::write(&r, &s).map_err(|e| format!("{r}: {e}"))?;
    }
    db.evento("export_respuestas", Some(repo::clave_dia(dia, extra)), "{}").map_err(err)?;
    Ok(s)
}

// ── Corrección y día siguiente con Claude Code ──

fn dias_de(r: &Path) -> Vec<(i64, Option<i64>)> {
    repo::listar_dias(r).map(|v| v.into_iter().map(|d| (d.dia, d.extra)).collect()).unwrap_or_default()
}

/// Deja `respuestas` (el JSON que acaba de exportar la app) en `respuestas/` de la academia y
/// lanza Claude Code allí para que corrija la hoja (`corregir`) y/o escriba el día siguiente
/// (`siguiente`), con las reglas de AGENTS.md y los pasos de docs/comandos/.
#[tauri::command]
fn pedir_dia(
    app: State<App>,
    dia: i64,
    extra: Option<i64>,
    respuestas: String,
    corregir: bool,
    siguiente: bool,
    indicaciones: Option<String>,
    modelo: Option<String>,
) -> R<()> {
    let modelo = claude::modelo(modelo.as_deref())?;
    if !corregir && !siguiente {
        return Err("No hay nada que pedir.".into());
    }
    let r = app.repo()?;
    let mut t = app.trabajo_dia.lock().unwrap();
    if t.as_ref().is_some_and(|t| t.m.lock().unwrap().vivo) {
        return Err("Claude ya está trabajando en un día. Espera a que termine o cancélalo.".into());
    }
    serde_json::from_str::<Value>(&respuestas).map_err(|e| format!("Las respuestas no son un JSON válido: {e}"))?;
    if siguiente && !corregir && correccion(&app, &r, dia, extra)?.is_none() {
        return Err("Este día aún no está corregido: primero hay que corregir la hoja.".into());
    }
    let (bin, _) = claude::detectar().ok_or("No encuentro Claude Code. Instálalo e inicia sesión (claude en una terminal), o exporta el JSON y pégalo en el chat.")?;
    let nn = repo::carpeta_dia(dia, extra);
    let rel = format!("respuestas/respuestas-dia-{nn}.json");
    let ruta = r.join(&rel);
    std::fs::create_dir_all(ruta.parent().unwrap()).map_err(err)?;
    std::fs::write(&ruta, &respuestas).map_err(|e| format!("{}: {e}", ruta.display()))?;
    let m = claude::Compartido::default();
    let dias_antes = dias_de(&r);
    // Corregir y escribir van en dos lanzamientos: la nota se ve en cuanto está, y el modelo
    // elegido solo cuenta para la historia. Las indicaciones van al último.
    let desde = std::time::SystemTime::now();
    let ind = indicaciones.as_deref().unwrap_or("");
    let mut pasos = vec![];
    if corregir {
        let prompt = claude::encargo_dia(&nn, &rel, true, false, if siguiente { "" } else { ind });
        pasos.push(claude::Paso { prompt, ..Default::default() });
    }
    if siguiente {
        let academia = r.clone();
        pasos.push(claude::Paso {
            prompt: claude::encargo_dia(&nn, &rel, false, true, ind),
            modelo: modelo.clone(),
            antes: corregir.then(|| {
                Box::new(move || {
                    if correccion_reciente(&academia, dia, extra, desde) {
                        Ok(())
                    } else {
                        Err("Claude no ha dejado la corrección donde la app la lee, así que no ha escrito el día siguiente.".to_string())
                    }
                }) as Box<dyn Fn() -> R<()> + Send>
            }),
        });
    }
    claude::lanzar_pasos(&bin, &r, pasos, &claude::instrucciones_dia(), m.clone())?;
    app.db.lock().unwrap().evento("pedir_dia", Some(repo::clave_dia(dia, extra)), &json!({ "corregir": corregir, "siguiente": siguiente, "modelo": modelo }).to_string()).map_err(err)?;
    *t = Some(TrabajoDia { academia: r.clone(), dia, extra, corregir, siguiente, modelo, corregido: false, dias_antes, desde, m });
    Ok(())
}

/// Si Claude ha dejado en dia-NN/ una corrección válida desde que se le pidió.
fn correccion_reciente(academia: &Path, dia: i64, extra: Option<i64>, desde: std::time::SystemTime) -> bool {
    std::fs::metadata(&repo::rutas_correccion(academia, dia, extra)[0])
        .and_then(|m| m.modified())
        .is_ok_and(|m| m >= desde)
        && repo::leer_correccion(academia, dia, extra).is_some()
}

/// Dónde va Claude con el día pedido: en qué paso, si ya hay corrección nueva (también mientras
/// escribe la historia) y, al terminar, qué día escribió. Si Claude dejó la corrección en dia-NN/, se quita la importada a mano, que la taparía.
#[tauri::command]
fn estado_pedir_dia(app: State<App>) -> R<Value> {
    let r = app.repo.lock().unwrap().clone();
    let mut t = app.trabajo_dia.lock().unwrap();
    let Some(t) = t.as_mut().filter(|t| Some(&t.academia) == r.as_ref()) else {
        return Ok(Value::Null);
    };
    let (lineas, fin, corriendo, paso) = {
        let g = t.m.lock().unwrap();
        let n = g.lineas.len();
        (g.lineas[n.saturating_sub(60)..].to_vec(), g.fin.clone(), g.vivo, g.paso)
    };
    // Una sola vez: si después se importa otra corrección a mano, esa se queda.
    if t.corregir && !t.corregido && (paso > 0 || !corriendo) && correccion_reciente(&t.academia, t.dia, t.extra, t.desde) {
        app.db.lock().unwrap().borrar_correccion(repo::clave_dia(t.dia, t.extra)).map_err(err)?;
        t.corregido = true;
    }
    let mut nuevo = Value::Null;
    if !corriendo && fin.is_some() {
        if t.siguiente {
            nuevo = dias_de(&t.academia)
                .into_iter()
                .filter(|d| !t.dias_antes.contains(d))
                .max()
                .map(|(dia, extra)| json!({ "dia": dia, "extra": extra }))
                .unwrap_or(Value::Null);
        }
    }
    Ok(json!({
        "dia": t.dia,
        "extra": t.extra,
        "corregir": t.corregir,
        "siguiente": t.siguiente,
        "corriendo": corriendo,
        "lineas": lineas,
        "fin": fin,
        "fase": if t.corregir && paso == 0 { "corregir" } else { "escribir" },
        "modelo": t.modelo,
        "corregido": t.corregido,
        "nuevo": nuevo,
    }))
}

#[tauri::command]
fn cancelar_pedir_dia(app: State<App>) {
    if let Some(t) = app.trabajo_dia.lock().unwrap().as_ref() {
        claude::cancelar(&t.m);
    }
}

// ── Repaso espaciado (tipo Anki) ──

#[tauri::command]
fn srs_cola(app: State<App>, reloj: db::Reloj) -> R<db::Cola> {
    let db = app.db.lock().unwrap();
    let o = db.opciones_srs().map_err(err)?;
    db.cola(&reloj, &o).map_err(err)
}

/// Responde 1 (Again), 2 (Hard) o 3 (Good) y devuelve la cola siguiente.
#[tauri::command]
fn srs_responder(app: State<App>, id: i64, boton: u8, reloj: db::Reloj, ms: i64) -> R<db::Cola> {
    let db = app.db.lock().unwrap();
    let o = db.opciones_srs().map_err(err)?;
    db.responder(id, boton, &reloj, ms, &o)?;
    db.cola(&reloj, &o).map_err(err)
}

#[tauri::command]
fn srs_deshacer(app: State<App>, reloj: db::Reloj) -> R<db::Cola> {
    let db = app.db.lock().unwrap();
    let o = db.opciones_srs().map_err(err)?;
    match db.deshacer().map_err(err)? {
        Some(t) => db.cola_con(t, &reloj, &o).map_err(err),
        None => db.cola(&reloj, &o).map_err(err),
    }
}

/// Mete palabras en el mazo y devuelve todos los lemas que hay en él.
#[tauri::command]
fn srs_anadir(app: State<App>, tarjetas: Vec<db::NuevaTarjeta>) -> R<Vec<String>> {
    let db = app.db.lock().unwrap();
    db.anadir_tarjetas(&tarjetas).map_err(err)?;
    db.lemas_mazo().map_err(err)
}

#[tauri::command]
fn srs_lemas(app: State<App>) -> R<Vec<String>> {
    app.db.lock().unwrap().lemas_mazo().map_err(err)
}

#[tauri::command]
fn srs_resumen(app: State<App>, reloj: db::Reloj) -> R<db::Resumen> {
    let db = app.db.lock().unwrap();
    let o = db.opciones_srs().map_err(err)?;
    db.resumen_repaso(&reloj, &o).map_err(err)
}

#[tauri::command]
fn srs_opciones(app: State<App>) -> R<srs::Opciones> {
    app.db.lock().unwrap().opciones_srs().map_err(err)
}

#[tauri::command]
fn srs_fijar_opciones(app: State<App>, opciones: srs::Opciones) -> R<()> {
    app.db.lock().unwrap().fijar_opciones_srs(&opciones).map_err(err)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let datos = app.path().app_data_dir()?;
            std::fs::create_dir_all(&datos)?;
            let aj = biblioteca::leer_ajustes(&datos);
            let estado = App {
                db: Mutex::new(db::Db::memoria()),
                repo: Mutex::new(None),
                outputs: Mutex::new(localizar_outputs(&aj)),
                datos,
                montajes: Mutex::new(HashMap::new()),
                trabajo_dia: Mutex::new(None),
            };
            // Para desarrollar con una carpeta concreta: se abre sin pasar por la biblioteca.
            if let Some(c) = std::env::var_os("LANGUAGE_ACADEMY_CURSO").map(PathBuf::from) {
                if biblioteca::es_academia(&c) {
                    estado.abrir(c)?;
                }
            }
            app.manage(estado);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            biblioteca,
            abrir_academia,
            cerrar_academia,
            set_outputs,
            importar_cursos,
            claude_estado,
            crear_academia,
            montar_academia,
            cancelar_montaje,
            estado_montaje,
            instrucciones_academia,
            texto_academia,
            get_iceberg,
            get_test,
            corregir_test,
            guardar_nivel,
            get_repo,
            get_curso,
            list_dias,
            get_dia,
            get_imagen,
            get_progreso,
            get_dialogo,
            list_gramatica,
            get_gramatica,
            get_dominadas,
            set_dominada,
            get_respuestas,
            save_respuesta,
            log_evento,
            export_respuestas,
            pedir_dia,
            estado_pedir_dia,
            cancelar_pedir_dia,
            get_correccion,
            import_correccion,
            delete_correccion,
            srs_cola,
            srs_responder,
            srs_deshacer,
            srs_anadir,
            srs_lemas,
            srs_resumen,
            srs_opciones,
            srs_fijar_opciones
        ])
        .run(tauri::generate_context!())
        .expect("error al arrancar Language Academy");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuenta_solo_respuestas_escritas_de_la_hoja() {
        let ids = ["a", "b", "c"].map(String::from);
        let r = BTreeMap::from([("a", "evde"), ("b", "  "), ("vieja", "x")].map(|(k, v)| (k.to_string(), v.to_string())));
        assert_eq!(contar_hechas(&ids, &r), 1);
    }
}
