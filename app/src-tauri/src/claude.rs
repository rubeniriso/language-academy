//! Lanza Claude Code (`claude -p`, sin interfaz) dentro de la carpeta de una academia.
//!
//! La app no habla con la API de Anthropic ni guarda claves: usa el Claude Code que el usuario
//! ya tiene instalado y con sesión iniciada (su suscripción). Claude solo puede leer y escribir
//! archivos y buscar en la web; no se le deja ejecutar comandos. Ver docs/academias.md.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

/// Los pasos de docs/comandos/nueva-academia.md van dentro del ejecutable: así valen aunque
/// la app no esté junto al repositorio.
pub const NUEVA_ACADEMIA: &str = include_str!("../../../docs/comandos/nueva-academia.md");

/// Lo que necesita Claude para corregir una hoja y escribir el día siguiente: las reglas del
/// proyecto, los formatos JSON y los pasos de /corregir y /nuevo-dia. También van dentro del
/// ejecutable, porque la carpeta de la academia no tiene docs/.
const AGENTS: &str = include_str!("../../../AGENTS.md");
const FORMATO_JSON: &str = include_str!("../../../docs/formato-json.md");
const CORREGIR: &str = include_str!("../../../docs/comandos/corregir.md");
const NUEVO_DIA: &str = include_str!("../../../docs/comandos/nuevo-dia.md");

/// Instrucciones de sistema para el trabajo de un día.
pub fn instrucciones_dia() -> String {
    format!(
        "{AGENTS}\n\n---\n\n# Formatos JSON (docs/formato-json.md)\n\n{FORMATO_JSON}\n\n---\n\n{CORREGIR}\n\n---\n\n{NUEVO_DIA}\n\n---\n\n\
         # Desde la app\n\n\
         Te lanza la app de escritorio, sin nadie al otro lado del chat: no hagas preguntas, decide con las reglas de arriba. \
         No puedes ejecutar comandos, así que no uses los .py ni generes PDF ni HTML: escribe los JSON directamente \
         (el día nuevo, en `dias/NN/dia.json` con el formato `dia.json`, cada palabra de la historia con su lema y su traducción en contexto). \
         La app enseña lo que dejes en los archivos. Tu respuesta final es corta: nota, error más frecuente, foco siguiente y, si escribiste un día, su número y su título."
    )
}

/// El encargo de un día. `respuestas` es la ruta, relativa a la academia, del
/// respuestas-dia-NN.json que acaba de exportar la app.
pub fn encargo_dia(nn: &str, respuestas: &str, corregir: bool, siguiente: bool, indicaciones: &str) -> String {
    let mut v = vec![];
    if corregir {
        v.push(format!(
            "Corrige la hoja del día {nn} con los pasos de /corregir. Las respuestas están en `{respuestas}`. \
             Escribe la corrección en `dia-{nn}/correccion-dia-{nn}.json` y actualiza la analítica."
        ));
    } else {
        v.push(format!("El día {nn} ya está corregido en `dia-{nn}/`. Las últimas respuestas exportadas están en `{respuestas}`."));
    }
    if siguiente {
        v.push(format!(
            "{} escribe el día siguiente con los pasos de /nuevo-dia. Usa las `dominadas` y las `sanguijuelas` de `{respuestas}`.",
            if corregir { "Después," } else { "Ahora" }
        ));
    }
    let ind = indicaciones.trim();
    if !ind.is_empty() {
        v.push(format!("Indicaciones del alumno para esta vez (mandan sobre la longitud y el tono, no sobre el formato): {ind}"));
    }
    v.join("\n\n")
}

/// Herramientas que se le permiten a Claude. Sin Bash: no ejecuta nada en el equipo.
const HERRAMIENTAS: &str = "Read,Write,Edit,Glob,Grep,WebSearch,WebFetch";

/// Dónde puede estar `claude`. Una app abierta desde el escritorio no siempre hereda el PATH
/// de la terminal, así que se prueban también las rutas de instalación habituales.
fn candidatos() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = vec!["claude".into()];
    if cfg!(windows) {
        v.push("claude.cmd".into());
    }
    let casa = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    if let Some(h) = casa {
        let exe = if cfg!(windows) { "claude.exe" } else { "claude" };
        v.push(h.join(".local/bin").join(exe));
        v.push(h.join(".claude/local").join(exe));
        v.push(h.join(".npm-global/bin").join(exe));
        if cfg!(windows) {
            v.push(h.join("AppData/Roaming/npm/claude.cmd"));
        }
    }
    if !cfg!(windows) {
        v.push("/usr/local/bin/claude".into());
        v.push("/opt/homebrew/bin/claude".into());
    }
    v
}

/// Ruta y versión del primer `claude` que responde a `--version`.
pub fn detectar() -> Option<(PathBuf, String)> {
    candidatos().into_iter().find_map(|c| {
        let o = Command::new(&c).arg("--version").stdin(Stdio::null()).output().ok()?;
        o.status.success().then(|| (c, String::from_utf8_lossy(&o.stdout).trim().to_string()))
    })
}

/// El encargo para Claude: los dos idiomas, con su variante.
pub fn encargo(academia: &Value, continuar: bool) -> String {
    let o = &academia["origen"];
    let d = &academia["objetivo"];
    let var = |v: &Value| v["variante"].as_str().map(|s| format!(" ({s})")).unwrap_or_default();
    let base = format!(
        "Monta en esta carpeta la academia {id}: el alumno habla {on}{ov} (código {oc}) y quiere aprender {dn}{dv} (código {dc}). \
         Sigue los pasos de «Nueva academia» que tienes en las instrucciones, en orden, y deja cada archivo escrito en cuanto lo termines.",
        id = academia["id"].as_str().unwrap_or(""),
        on = o["nombre"].as_str().unwrap_or(""),
        ov = var(o),
        oc = o["codigo"].as_str().unwrap_or(""),
        dn = d["nombre"].as_str().unwrap_or(""),
        dv = var(d),
        dc = d["codigo"].as_str().unwrap_or(""),
    );
    if continuar {
        format!("{base} El montaje se cortó a medias: mira qué archivos hay ya, no rehagas lo que esté bien y termina lo que falte.")
    } else {
        base
    }
}

/// Lo mismo, para pegarlo en Cursor u otro agente abierto en la carpeta de la academia.
pub fn instrucciones(academia: &Value, dir: &Path) -> String {
    format!(
        "{NUEVA_ACADEMIA}\n\n---\n\nAbre la carpeta {} y haz esto:\n\n{}\n",
        dir.display(),
        encargo(academia, dir.join("idioma.md").exists())
    )
}

/// Un montaje en marcha o terminado: líneas para la pantalla de progreso y el resultado final.
#[derive(Default)]
pub struct Montaje {
    pub lineas: Vec<String>,
    pub fin: Option<Value>,
    pub hijo: Option<Child>,
    /// Hay trabajo en marcha. Entre un paso y el siguiente no hay `hijo`, pero sigue vivo.
    pub vivo: bool,
    /// Qué paso va, contando desde 0.
    pub paso: usize,
    pub cancelado: bool,
}

pub type Compartido = Arc<Mutex<Montaje>>;

/// Lo que se le pide a Claude en un lanzamiento.
#[derive(Default)]
pub struct Paso {
    pub prompt: String,
    /// Alias de `--model`. Sin él, el que use el Claude Code del alumno.
    pub modelo: Option<String>,
    /// Se comprueba justo antes de lanzarlo. Si falla, el trabajo acaba ahí con ese mensaje.
    pub antes: Option<Box<dyn Fn() -> Result<(), String> + Send>>,
}

/// Modelos que se pueden elegir para la historia. Son alias de Claude Code: cada uno apunta
/// siempre a la última versión, así que no hay que tocar la app cuando sale otra.
pub const MODELOS: [&str; 4] = ["opus", "sonnet", "haiku", "fable"];

/// `None` o vacío deja el de Claude Code; cualquier otra cosa tiene que estar en la lista.
pub fn modelo(m: Option<&str>) -> Result<Option<String>, String> {
    match m.map(str::trim).filter(|m| !m.is_empty()) {
        None => Ok(None),
        Some(m) if MODELOS.contains(&m) => Ok(Some(m.into())),
        Some(m) => Err(format!("No conozco el modelo «{m}».")),
    }
}

/// Resume un evento de `--output-format stream-json` en una línea legible.
pub fn resumir(ev: &Value) -> Vec<String> {
    let mut v = vec![];
    match ev["type"].as_str() {
        Some("system") if ev["subtype"] == "init" => {
            v.push(format!("Claude Code {} · {}", ev["claude_code_version"].as_str().unwrap_or(""), ev["model"].as_str().unwrap_or("")));
        }
        Some("assistant") => {
            for c in ev["message"]["content"].as_array().into_iter().flatten() {
                match c["type"].as_str() {
                    Some("text") => {
                        let t = c["text"].as_str().unwrap_or("").trim();
                        if !t.is_empty() {
                            v.push(t.lines().next().unwrap_or("").chars().take(200).collect());
                        }
                    }
                    Some("tool_use") => {
                        let i = &c["input"];
                        let que = i["file_path"].as_str().or(i["query"].as_str()).or(i["url"].as_str()).or(i["pattern"].as_str()).unwrap_or("");
                        let que = que.rsplit_once("/outputs/").map(|(_, r)| r).unwrap_or(que);
                        v.push(format!("{} {que}", c["name"].as_str().unwrap_or("?")));
                    }
                    _ => {}
                }
            }
        }
        Some("result") => {
            let coste = ev["total_cost_usd"].as_f64().map(|c| format!(" · {c:.2} $ (estimado)")).unwrap_or_default();
            v.push(if ev["is_error"].as_bool().unwrap_or(false) {
                format!("Claude terminó con un error: {}", ev["result"].as_str().unwrap_or(""))
            } else {
                format!("Claude ha terminado{coste}.")
            });
        }
        _ => {}
    }
    v
}

fn arrancar(bin: &Path, dir: &Path, paso: &Paso, sistema: &str) -> Result<Child, String> {
    let mut c = Command::new(bin);
    c.current_dir(dir)
        .args(["-p", &paso.prompt, "--output-format", "stream-json", "--verbose", "--allowedTools", HERRAMIENTAS])
        .args(["--append-system-prompt", sistema]);
    if let Some(m) = &paso.modelo {
        c.args(["--model", m]);
    }
    c.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("No he podido lanzar Claude Code ({}): {e}", bin.display()))
}

/// Lee la salida de un Claude ya arrancado hasta que termina. Devuelve su código de salida y
/// su evento `result`.
fn seguir(m: &Compartido, registro: &mut Option<std::fs::File>) -> (Option<i32>, Option<Value>) {
    let (salida, errores) = {
        let mut g = m.lock().unwrap();
        let Some(h) = g.hijo.as_mut() else { return (None, None) };
        (h.stdout.take(), h.stderr.take())
    };
    // stderr va en su hilo: si se llenara mientras se lee stdout, Claude se quedaría parado.
    let errores = errores.map(|e| std::thread::spawn(move || BufReader::new(e).lines().map_while(Result::ok).collect::<Vec<_>>()));
    let mut ultimo = None;
    for l in salida.into_iter().flat_map(|s| BufReader::new(s).lines().map_while(Result::ok)) {
        if let Some(r) = registro.as_mut() {
            let _ = writeln!(r, "{l}");
        }
        let Ok(ev) = serde_json::from_str::<Value>(&l) else { continue };
        m.lock().unwrap().lineas.extend(resumir(&ev));
        if ev["type"] == "result" {
            ultimo = Some(ev);
        }
    }
    let err = errores.and_then(|h| h.join().ok()).unwrap_or_default();
    let mut g = m.lock().unwrap();
    let codigo = g.hijo.take().and_then(|mut h| h.wait().ok()).and_then(|s| s.code());
    g.lineas.extend(err.iter().filter(|l| !l.trim().is_empty()).take(20).map(|l| format!("! {l}")));
    (codigo, ultimo)
}

/// Arranca Claude en `dir` con `sistema` como instrucciones añadidas y lee su salida en otro
/// hilo. Todo lo que llega se guarda además en `.montaje/registro.jsonl`, para poder ver qué
/// pasó si algo sale mal.
pub fn lanzar(bin: &Path, dir: &Path, prompt: &str, sistema: &str, m: Compartido) -> Result<(), String> {
    lanzar_pasos(bin, dir, vec![Paso { prompt: prompt.into(), ..Default::default() }], sistema, m)
}

/// Como `lanzar`, con varios encargos seguidos: cada uno empieza si el anterior acabó bien y
/// nadie ha cancelado.
pub fn lanzar_pasos(bin: &Path, dir: &Path, pasos: Vec<Paso>, sistema: &str, m: Compartido) -> Result<(), String> {
    let mut pasos = pasos.into_iter();
    let primero = pasos.next().ok_or("No hay nada que pedir.")?;
    if let Some(antes) = &primero.antes {
        antes()?;
    }
    let hijo = arrancar(bin, dir, &primero, sistema)?;
    *m.lock().unwrap() = Montaje {
        lineas: vec![format!("$ claude -p … (en {})", dir.display())],
        hijo: Some(hijo),
        vivo: true,
        ..Default::default()
    };
    let reg_dir = dir.join(".montaje");
    let _ = std::fs::create_dir_all(&reg_dir);
    let mut registro = std::fs::OpenOptions::new().create(true).append(true).open(reg_dir.join("registro.jsonl")).ok();
    let (bin, dir, sistema) = (bin.to_path_buf(), dir.to_path_buf(), sistema.to_string());
    std::thread::spawn(move || {
        let mut coste: Option<f64> = None;
        loop {
            let (codigo, ultimo) = seguir(&m, &mut registro);
            if let Some(c) = ultimo.as_ref().and_then(|u| u["total_cost_usd"].as_f64()) {
                coste = Some(coste.unwrap_or(0.0) + c);
            }
            let mut ok = codigo == Some(0) && ultimo.as_ref().is_some_and(|u| !u["is_error"].as_bool().unwrap_or(false));
            let mut resultado = ultimo.as_ref().and_then(|u| u["result"].as_str()).unwrap_or("").to_string();
            let mut g = m.lock().unwrap();
            ok = ok && !g.cancelado;
            if ok {
                if let Some(paso) = pasos.next() {
                    // Con el cerrojo echado: así «Cancelar» no cae entre un paso y el siguiente.
                    match paso.antes.as_ref().map_or(Ok(()), |f| f()).and_then(|_| arrancar(&bin, &dir, &paso, &sistema)) {
                        Ok(h) => {
                            g.hijo = Some(h);
                            g.paso += 1;
                            continue;
                        }
                        Err(e) => {
                            g.lineas.push(format!("! {e}"));
                            ok = false;
                            resultado = e;
                        }
                    }
                }
            }
            g.fin = Some(json!({ "ok": ok, "cancelado": g.cancelado, "codigo": codigo, "coste_usd": coste, "resultado": resultado }));
            g.vivo = false;
            return;
        }
    });
    Ok(())
}

/// Corta el trabajo de Claude. Lo que ya escribió se queda: se puede continuar después.
pub fn cancelar(m: &Compartido) {
    let mut g = m.lock().unwrap();
    if !g.vivo {
        return;
    }
    g.cancelado = true;
    if let Some(h) = g.hijo.as_mut() {
        let _ = h.kill();
    }
    g.lineas.push("Cancelado. Lo ya escrito se queda; puedes continuar luego.".into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resume_eventos() {
        let ev = json!({ "type": "assistant", "message": { "content": [
            { "type": "text", "text": "Empiezo por idioma.md\nmás" },
            { "type": "tool_use", "name": "Write", "input": { "file_path": "/home/r/la/outputs/es-ja/idioma.md" } },
            { "type": "tool_use", "name": "WebSearch", "input": { "query": "JLPT N5 grammar" } }
        ]}});
        assert_eq!(resumir(&ev), vec!["Empiezo por idioma.md", "Write es-ja/idioma.md", "WebSearch JLPT N5 grammar"]);
        let fin = json!({ "type": "result", "is_error": false, "total_cost_usd": 1.234 });
        assert_eq!(resumir(&fin), vec!["Claude ha terminado · 1.23 $ (estimado)."]);
    }

    #[test]
    fn el_encargo_nombra_los_idiomas() {
        let a = json!({ "id": "es-ja", "origen": { "codigo": "es", "nombre": "español", "variante": "España" }, "objetivo": { "codigo": "ja", "nombre": "japonés" } });
        let e = encargo(&a, false);
        assert!(e.contains("español (España)") && e.contains("japonés (código ja)"));
        assert!(encargo(&a, true).contains("se cortó"));
    }

    #[test]
    fn solo_modelos_de_la_lista() {
        assert_eq!(modelo(Some("sonnet")), Ok(Some("sonnet".into())));
        assert_eq!(modelo(None), Ok(None));
        assert_eq!(modelo(Some(" ")), Ok(None));
        assert!(modelo(Some("--dangerously-skip-permissions")).is_err());
    }

    /// Un `claude` de mentira que apunta sus argumentos en args.txt.
    #[cfg(unix)]
    fn falso(nombre: &str, cuerpo: &str) -> (PathBuf, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("la-claude-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let bin = dir.join("claude");
        std::fs::write(&bin, format!("#!/bin/sh\necho \"$2 $*\" | tr '\\n' ' ' >> args.txt\necho >> args.txt\n{cuerpo}\n")).unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        (dir, bin)
    }

    #[cfg(unix)]
    fn esperar(m: &Compartido) -> Value {
        for _ in 0..500 {
            if let Some(f) = m.lock().unwrap().fin.clone() {
                return f;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("no termina");
    }

    #[cfg(unix)]
    const BIEN: &str = r#"echo '{"type":"result","is_error":false,"total_cost_usd":0.5,"result":"hecho"}'"#;

    #[cfg(unix)]
    #[test]
    fn el_modelo_va_solo_en_su_paso() {
        let (dir, bin) = falso("pasos", BIEN);
        let m = Compartido::default();
        let pasos = vec![
            Paso { prompt: "corrige".into(), ..Default::default() },
            Paso { prompt: "escribe".into(), modelo: Some("sonnet".into()), ..Default::default() },
        ];
        lanzar_pasos(&bin, &dir, pasos, "reglas", m.clone()).unwrap();
        let fin = esperar(&m);
        assert_eq!((fin["ok"].as_bool(), fin["coste_usd"].as_f64()), (Some(true), Some(1.0)));
        assert_eq!(m.lock().unwrap().paso, 1);
        let args = std::fs::read_to_string(dir.join("args.txt")).unwrap();
        let l: Vec<&str> = args.lines().collect();
        assert_eq!(l.len(), 2);
        assert!(l[0].starts_with("corrige") && !l[0].contains("--model"));
        assert!(l[1].starts_with("escribe") && l[1].contains("--model sonnet"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn no_escribe_si_no_hay_correccion() {
        let (dir, bin) = falso("previa", BIEN);
        let m = Compartido::default();
        let pasos = vec![
            Paso { prompt: "corrige".into(), ..Default::default() },
            Paso { prompt: "escribe".into(), antes: Some(Box::new(|| Err("sin corrección".into()))), ..Default::default() },
        ];
        lanzar_pasos(&bin, &dir, pasos, "", m.clone()).unwrap();
        let fin = esperar(&m);
        assert_eq!((fin["ok"].as_bool(), fin["resultado"].as_str()), (Some(false), Some("sin corrección")));
        assert_eq!(std::fs::read_to_string(dir.join("args.txt")).unwrap().lines().count(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn cancelar_para_los_pasos_que_faltan() {
        let (dir, bin) = falso("cancelar", "exec sleep 5");
        let m = Compartido::default();
        let pasos = vec![Paso { prompt: "corrige".into(), ..Default::default() }, Paso { prompt: "escribe".into(), ..Default::default() }];
        lanzar_pasos(&bin, &dir, pasos, "", m.clone()).unwrap();
        cancelar(&m);
        let fin = esperar(&m);
        assert_eq!((fin["ok"].as_bool(), fin["cancelado"].as_bool()), (Some(false), Some(true)));
        assert_eq!(m.lock().unwrap().paso, 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn el_encargo_del_dia_dice_que_hacer() {
        let e = encargo_dia("07", "respuestas/respuestas-dia-07.json", true, true, "Más corta, la mitad");
        assert!(e.contains("Corrige la hoja del día 07") && e.contains("dia-07/correccion-dia-07.json"));
        assert!(e.contains("Después, escribe el día siguiente") && e.contains("la mitad"));
        let solo = encargo_dia("07", "r.json", true, false, " ");
        assert!(!solo.contains("siguiente") && !solo.contains("Indicaciones"));
        assert!(encargo_dia("07", "r.json", false, true, "").contains("ya está corregido"));
        let s = instrucciones_dia();
        assert!(s.contains("# /corregir") && s.contains("# /nuevo-dia") && s.contains("Desde la app"));
    }
}
