//! Biblioteca de academias: cada carpeta `outputs/<origen>-<objetivo>/` con `academia.json` es
//! una academia (`outputs/es-tr` es turco para un hispanohablante). `outputs/` está en .gitignore:
//! es de cada usuario. Ver docs/academias.md.

use crate::repo;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub const ARCHIVO: &str = "academia.json";
pub const DB: &str = "academia.db";
pub const NIVELES: [&str; 6] = ["A1", "A2", "B1", "B2", "C1", "C2"];
const ESCALA: [&str; 5] = ["desconocido", "difícil", "medio", "fácil", "dominado"];

/// Lo que la app recuerda entre arranques (en su carpeta de datos, no en la academia).
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Ajustes {
    /// La carpeta outputs/ elegida a mano. Sin ella, se busca junto al repositorio.
    pub outputs: Option<String>,
    /// La última academia abierta.
    pub ultima: Option<String>,
}

pub fn leer_ajustes(datos: &Path) -> Ajustes {
    fs::read_to_string(datos.join("ajustes.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn guardar_ajustes(datos: &Path, a: &Ajustes) -> Result<(), String> {
    let s = serde_json::to_string_pretty(a).map_err(|e| e.to_string())?;
    fs::write(datos.join("ajustes.json"), s + "\n").map_err(|e| e.to_string())
}

pub fn es_academia(p: &Path) -> bool {
    p.join(ARCHIVO).is_file() || p.join("curso.json").is_file()
}

/// Sube desde `desde` hasta una carpeta que tenga `outputs/` o que sea el repositorio
/// (AGENTS.md y app/): ahí va `outputs/`, aunque aún no exista.
pub fn buscar_outputs(desde: &Path) -> Option<PathBuf> {
    desde.ancestors().find_map(|p| {
        let o = p.join("outputs");
        (o.is_dir() || (p.join("AGENTS.md").is_file() && p.join("app").is_dir())).then_some(o)
    })
}

/// `es-tr`: letras, números y un guion. Nada de rutas.
pub fn id_valido(id: &str) -> bool {
    let partes: Vec<&str> = id.split('-').collect();
    partes.len() == 2
        && partes.iter().all(|p| !p.is_empty() && p.len() <= 8 && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

pub fn carpeta(outputs: &Path, id: &str) -> Result<PathBuf, String> {
    if !id_valido(id) {
        return Err(format!("«{id}» no es un nombre de academia (origen-objetivo, como es-tr)."));
    }
    Ok(outputs.join(id))
}

fn leer(p: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(p).ok()?).ok()
}

pub fn escribir(p: &Path, v: &Value) -> Result<(), String> {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let s = serde_json::to_string_pretty(v).map_err(|e| e.to_string())? + "\n";
    fs::write(p, s).map_err(|e| format!("{}: {e}", p.display()))
}

/// Estado de una academia: `montando` (Claude la está preparando), `nivel` (falta el iceberg
/// y el test) o `lista`. Una academia antigua sin el campo está lista.
pub fn estado(a: &Value) -> &str {
    a["estado"].as_str().unwrap_or("lista")
}

/// Datos para la carta de la biblioteca.
pub fn resumen(dir: &Path) -> Value {
    let mut a = repo::leer_curso(dir);
    let id = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let dias = repo::listar_dias(dir).map(|v| v.len()).unwrap_or(0);
    let e = estado(&a).to_string();
    // Academias de antes o hechas a mano sin `banderas`: las de sus idiomas.
    for (lado, k) in [("origen", "origen"), ("objetivo", "objetivo")] {
        if a["banderas"][lado].as_str().unwrap_or("").is_empty() {
            let b = bandera(a[k]["codigo"].as_str().unwrap_or("")).to_string();
            if !a["banderas"].is_object() {
                a["banderas"] = json!({});
            }
            a["banderas"][lado] = json!(b);
        }
    }
    let o = a.as_object_mut().expect("academia.json es un objeto");
    o.insert("id".into(), json!(id));
    o.insert("ruta".into(), json!(dir.display().to_string()));
    o.insert("dias".into(), json!(dias));
    o.insert("estado".into(), json!(e));
    a
}

pub fn listar(outputs: &Path) -> Vec<Value> {
    let Ok(rd) = fs::read_dir(outputs) else { return vec![] };
    let mut v: Vec<Value> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && es_academia(p))
        .filter(|p| p.file_name().is_some_and(|n| id_valido(&n.to_string_lossy())))
        .map(|p| resumen(&p))
        .collect();
    v.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    v
}

// ── Migración desde los cursos del repositorio ──

/// Cursos del repositorio clonado: la raíz (turco) y `cursos/*/`.
pub fn cursos_del_repo(raiz: &Path) -> Vec<PathBuf> {
    let mut v = vec![];
    if raiz.join("curso.json").is_file() && raiz.join("dias").is_dir() {
        v.push(raiz.to_path_buf());
    }
    if let Ok(rd) = fs::read_dir(raiz.join("cursos")) {
        let mut c: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.join("curso.json").is_file()).collect();
        c.sort();
        v.extend(c);
    }
    v
}

/// `es-tr`: origen y objetivo, al revés que en `cursos/` (allí `tr-es` era el turco).
pub fn id_de(curso: &Value) -> String {
    format!(
        "{}-{}",
        curso["origen"]["codigo"].as_str().unwrap_or("xx"),
        curso["objetivo"]["codigo"].as_str().unwrap_or("xx")
    )
}

/// Bandera por defecto de cada idioma (código de flag-icons). La pantalla de nueva academia
/// deja elegir otra variante; esto es para los cursos que vienen del repositorio.
pub fn bandera(idioma: &str) -> &str {
    match idioma {
        "en" => "gb",
        "ja" => "jp",
        "ko" => "kr",
        "zh" => "cn",
        "ar" => "sa",
        "sv" => "se",
        "da" => "dk",
        "uk" => "ua",
        "cs" => "cz",
        "el" => "gr",
        "he" => "il",
        "hi" => "in",
        "vi" => "vn",
        "sw" => "ke",
        "ca" => "es-ct",
        "ga" => "ie",
        "cy" => "gb-wls",
        "la" => "va",
        "fa" => "ir",
        "pt" => "pt",
        o => o,
    }
}

fn copiar(src: &Path, dst: &Path, n: &mut usize) -> Result<(), String> {
    if src.is_dir() {
        fs::create_dir_all(dst).map_err(|e| format!("{}: {e}", dst.display()))?;
        for e in fs::read_dir(src).map_err(|e| format!("{}: {e}", src.display()))?.flatten() {
            let nombre = e.file_name();
            let s = nombre.to_string_lossy();
            // Lo del alumno no se pisa: lo escribe la app y vive solo en la academia.
            if s == "dominadas.json" || s == "__pycache__" || s.ends_with(".py") || s.starts_with('.') {
                continue;
            }
            copiar(&e.path(), &dst.join(&nombre), n)?;
        }
    } else if src.is_file() {
        if let Some(d) = dst.parent() {
            fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        fs::copy(src, dst).map_err(|e| format!("{} → {}: {e}", src.display(), dst.display()))?;
        *n += 1;
    }
    Ok(())
}

/// Copia (no mueve) un curso del repositorio a `outputs/<origen>-<objetivo>/`. Se puede repetir
/// para traer los días nuevos: pisa el contenido, pero no `academia.db` ni las dominadas.
pub fn importar_curso(curso: &Path, outputs: &Path) -> Result<Value, String> {
    let c = repo::leer_curso(curso);
    let id = id_de(&c);
    let dst = carpeta(outputs, &id)?;
    fs::create_dir_all(&dst).map_err(|e| format!("{}: {e}", dst.display()))?;
    let mut n = 0;
    for f in ["curriculo.json", "idioma.md"] {
        copiar(&curso.join(f), &dst.join(f), &mut n)?;
    }
    for d in ["dias", "gramatica", "analitica", "output"] {
        copiar(&curso.join(d), &dst.join(d), &mut n)?;
    }
    if let Ok(rd) = fs::read_dir(curso) {
        for e in rd.flatten() {
            let nombre = e.file_name().to_string_lossy().into_owned();
            if nombre.starts_with("dia-") && e.path().is_dir() {
                copiar(&e.path(), &dst.join(&nombre), &mut n)?;
            }
        }
    }
    // De programa/ solo los datos: los scripts se quedan en el repositorio.
    let prog = curso.join("programa");
    if let Ok(rd) = fs::read_dir(&prog) {
        for e in rd.flatten() {
            let nombre = e.file_name().to_string_lossy().into_owned();
            if nombre.ends_with(".json") || nombre.ends_with(".html") || nombre == "lexico" {
                copiar(&e.path(), &dst.join("programa").join(&nombre), &mut n)?;
            }
        }
    }
    let mut a = leer(&dst.join(ARCHIVO)).unwrap_or_else(|| c.clone());
    for k in ["nombre", "siglas", "descripcion", "objetivo", "origen", "app"] {
        if !c[k].is_null() {
            a[k] = c[k].clone();
        }
    }
    if a["nivel"].is_null() {
        a["nivel"] = c["nivel"].clone();
    }
    a["formato"] = json!("language-academy/academia@1");
    a["id"] = json!(id);
    if a["banderas"].is_null() {
        a["banderas"] = json!({
            "origen": bandera(c["origen"]["codigo"].as_str().unwrap_or("")),
            "objetivo": bandera(c["objetivo"]["codigo"].as_str().unwrap_or("")),
        });
    }
    a["estado"] = json!("lista");
    a["importada_de"] = json!(curso.display().to_string());
    escribir(&dst.join(ARCHIVO), &a)?;
    Ok(json!({ "id": id, "archivos": n }))
}

/// Antes cada curso guardaba su SQLite en la carpeta de datos de su identificador
/// (`~/.local/share/com.rubeniriso.turkishacademy/academy.db`). Si la academia aún no tiene
/// `academia.db`, se copia de ahí con VACUUM INTO, que incluye lo que quede en el WAL.
/// El original no se toca.
pub fn migrar_db(datos_app: &Path, academia: &Path) -> Result<Option<PathBuf>, String> {
    let destino = academia.join(DB);
    if destino.exists() {
        return Ok(None);
    }
    let a = repo::leer_curso(academia);
    let Some(ident) = a["app"]["identificador"].as_str() else { return Ok(None) };
    let Some(base) = datos_app.parent() else { return Ok(None) };
    let viejo = base.join(ident).join("academy.db");
    if !viejo.is_file() {
        return Ok(None);
    }
    let c = rusqlite::Connection::open_with_flags(&viejo, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| e.to_string())?;
    c.execute("VACUUM INTO ?1", [destino.to_string_lossy()]).map_err(|e| e.to_string())?;
    Ok(Some(viejo))
}

// ── Academia nueva ──

/// Esqueleto que la app escribe antes de llamar a Claude: el resto lo monta Claude.
pub fn esqueleto(origen: &Value, objetivo: &Value, banderas: &Value) -> Value {
    let (o, d) = (origen["codigo"].as_str().unwrap_or(""), objetivo["codigo"].as_str().unwrap_or(""));
    json!({
        "formato": "language-academy/academia@1",
        "id": format!("{o}-{d}"),
        "nombre": format!("{} Academy", objetivo["nombre_en"].as_str().unwrap_or(d)),
        "objetivo": { "codigo": d, "nombre": objetivo["nombre"], "variante": objetivo["variante"] },
        "origen": { "codigo": o, "nombre": origen["nombre"], "variante": origen["variante"] },
        "nivel": { "inicio": "A1", "meta": "C2" },
        "banderas": banderas,
        "estado": "montando",
    })
}

/// Lo que tiene que dejar Claude para que la academia pase al iceberg.
pub const PASOS: [(&str, &str); 7] = [
    ("idioma", "idioma.md"),
    ("escritura", "escritura.md"),
    ("curriculo", "curriculo.json"),
    ("vocabulario", "vocabulario"),
    ("gramatica", "gramatica/categorias.json"),
    ("iceberg", "iceberg.json"),
    ("test", "test-nivel.json"),
];

/// Qué pasos del montaje están ya en disco. `escritura` solo se exige si el idioma objetivo
/// no se escribe con el mismo alfabeto que el de origen (lo decide Claude en academia.json).
pub fn pasos(dir: &Path) -> Value {
    let mut m = serde_json::Map::new();
    for (k, rel) in PASOS {
        let p = dir.join(rel);
        let ok = if p.is_dir() { fs::read_dir(&p).map(|mut r| r.next().is_some()).unwrap_or(false) } else { p.is_file() };
        m.insert(k.into(), json!(ok));
    }
    Value::Object(m)
}

/// Comprueba lo que la app necesita leer. Devuelve la lista de problemas (vacía si vale).
pub fn comprobar(dir: &Path) -> Vec<String> {
    let mut e = vec![];
    let a = leer(&dir.join(ARCHIVO));
    if a.is_none() {
        e.push(format!("falta o no se lee {ARCHIVO}"));
    }
    if !dir.join("idioma.md").is_file() {
        e.push("falta idioma.md".into());
    }
    let necesita_escritura = a.as_ref().is_some_and(|a| a["objetivo"]["escritura"].as_str().is_some_and(|s| s != "latina"));
    if necesita_escritura && !dir.join("escritura.md").is_file() {
        e.push("el idioma no usa el alfabeto latino y falta escritura.md".into());
    }
    match leer(&dir.join("curriculo.json")) {
        None => e.push("falta o no se lee curriculo.json".into()),
        Some(c) => {
            let puntos = c["puntos"].as_array().cloned().unwrap_or_default();
            if puntos.is_empty() {
                e.push("curriculo.json no tiene puntos".into());
            }
            for p in &puntos {
                if let Some(id) = p["id"].as_str() {
                    if !dir.join("gramatica").join(format!("{id}.md")).is_file() {
                        e.push(format!("falta gramatica/{id}.md"));
                    }
                }
            }
        }
    }
    if leer(&dir.join("gramatica/categorias.json")).is_none() {
        e.push("falta gramatica/categorias.json".into());
    }
    match leer(&dir.join("iceberg.json")) {
        None => e.push("falta o no se lee iceberg.json".into()),
        Some(i) => {
            let n = i["niveles"].as_array().map(|v| v.len()).unwrap_or(0);
            if n < 5 {
                e.push(format!("iceberg.json tiene {n} niveles; hacen falta de A1 a C1 por lo menos"));
            }
        }
    }
    match leer(&dir.join("test-nivel.json")) {
        None => e.push("falta o no se lee test-nivel.json".into()),
        Some(t) => {
            let qs = t["preguntas"].as_array().cloned().unwrap_or_default();
            if qs.len() != 20 {
                e.push(format!("test-nivel.json tiene {} preguntas, no 20", qs.len()));
            }
            for (i, q) in qs.iter().enumerate() {
                let n = q["opciones"].as_array().map(|v| v.len()).unwrap_or(0);
                let c = q["correcta"].as_u64().unwrap_or(99) as usize;
                if n < 2 || c >= n {
                    e.push(format!("test-nivel.json, pregunta {}: opciones o correcta mal", i + 1));
                }
            }
        }
    }
    e
}

/// El test, sin las respuestas: la app las corrige en Rust.
pub fn test_sin_soluciones(dir: &Path) -> Result<Value, String> {
    let mut t = leer(&dir.join("test-nivel.json")).ok_or("falta test-nivel.json")?;
    if let Some(qs) = t["preguntas"].as_array_mut() {
        for q in qs {
            if let Some(o) = q.as_object_mut() {
                o.remove("correcta");
                o.remove("explicacion");
            }
        }
    }
    Ok(t)
}

/// Corrige el test: aciertos por nivel y nivel recomendado (el primero que no se supera
/// con 3 de 4; si se superan todos, C2). `respuestas[i]` es la opción elegida, o null.
pub fn corregir_test(dir: &Path, respuestas: &[Option<usize>]) -> Result<Value, String> {
    let t = leer(&dir.join("test-nivel.json")).ok_or("falta test-nivel.json")?;
    let qs = t["preguntas"].as_array().cloned().unwrap_or_default();
    let mut por: Vec<(usize, usize)> = vec![(0, 0); NIVELES.len()];
    for (i, q) in qs.iter().enumerate() {
        let Some(n) = q["nivel"].as_str().and_then(|n| NIVELES.iter().position(|x| *x == n)) else { continue };
        por[n].1 += 1;
        if respuestas.get(i).copied().flatten() == q["correcta"].as_u64().map(|c| c as usize) {
            por[n].0 += 1;
        }
    }
    let supera = |(a, t): (usize, usize)| t == 0 || a * 4 >= t * 3;
    let recomendado = (0..NIVELES.len())
        .find(|&i| por[i].1 > 0 && !supera(por[i]))
        .map(|i| NIVELES[i])
        .unwrap_or_else(|| {
            // Todo superado: el nivel siguiente al último que se probó.
            let ult = (0..NIVELES.len()).rev().find(|&i| por[i].1 > 0).unwrap_or(0);
            NIVELES[(ult + 1).min(NIVELES.len() - 1)]
        });
    let niveles: Vec<Value> = NIVELES
        .iter()
        .zip(&por)
        .filter(|(_, p)| p.1 > 0)
        .map(|(n, p)| json!({ "nivel": n, "aciertos": p.0, "total": p.1 }))
        .collect();
    let soluciones: Vec<Value> = qs.iter().map(|q| json!({ "correcta": q["correcta"], "explicacion": q["explicacion"] })).collect();
    Ok(json!({ "niveles": niveles, "recomendado": recomendado, "soluciones": soluciones }))
}

/// Guarda el nivel elegido y crea el nivel vivo: lo marcado en el iceberg nace en «medio», lo
/// que no, en «desconocido» (AGENTS.md, «Niveles»). Los puntos del currículo que no están en
/// el iceberg nacen en «medio» si son de un nivel por debajo del elegido. Los focos son todo
/// lo que no está en «medio» hasta la meta, en el orden del currículo.
pub fn guardar_nivel(dir: &Path, conocidos: &[String], nivel: &str, test: Option<Value>) -> Result<Value, String> {
    let i0 = NIVELES.iter().position(|n| *n == nivel).ok_or(format!("nivel desconocido: {nivel}"))?;
    let i1 = (i0 + 2).min(NIVELES.len() - 1);
    let mut a = leer(&dir.join(ARCHIVO)).ok_or(format!("falta {ARCHIVO}"))?;
    let cur = leer(&dir.join("curriculo.json")).ok_or("falta curriculo.json")?;
    let mut ice = leer(&dir.join("iceberg.json")).unwrap_or(json!({}));
    let en_iceberg: Vec<String> = ice["niveles"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|n| n["puntos"].as_array().cloned().unwrap_or_default())
        .filter_map(|p| p["foco"].as_str().or(p["id"].as_str()).map(str::to_string))
        .collect();
    let mut puntos = serde_json::Map::new();
    let mut focos = vec![];
    for p in cur["puntos"].as_array().into_iter().flatten() {
        let Some(f) = p["foco"].as_str() else { continue };
        if puntos.contains_key(f) {
            continue;
        }
        let n = p["nivel"].as_str().and_then(|n| NIVELES.iter().position(|x| *x == n)).unwrap_or(0);
        let medio = if en_iceberg.iter().any(|x| x == f) { conocidos.iter().any(|x| x == f) } else { n < i0 };
        puntos.insert(f.into(), json!(if medio { "medio" } else { "desconocido" }));
        if !medio && n <= i1 {
            focos.push(f.to_string());
        }
    }
    let Some(primero) = focos.first().cloned() else { return Err(format!("no queda nada por aprender hasta {}", NIVELES[i1])) };
    escribir(&dir.join("analitica/progreso.json"), &json!({ "escala": ESCALA, "puntos": puntos }))?;
    let fallos: serde_json::Map<String, Value> =
        cur["tipos_error"].as_array().into_iter().flatten().filter_map(|t| t.as_str()).map(|t| (t.to_string(), json!(0))).collect();
    if !dir.join("analitica/fallos.json").is_file() {
        escribir(&dir.join("analitica/fallos.json"), &Value::Object(fallos))?;
    }
    escribir(
        &dir.join("programa/estado.json"),
        &json!({
            "proyecto": dir.file_name().map(|n| n.to_string_lossy().into_owned()),
            "frases_escritas": 0,
            "frases_meta": 1000,
            "dia_escrito": 0,
            "nivel_inicio": nivel,
            "nivel_meta": NIVELES[i1],
            "foco_drill": primero,
            "dia_siguiente": format!("Escribir el día 1. El foco es {primero}."),
            "focos_restantes": focos,
        }),
    )?;
    ice["conocidos"] = json!(conocidos);
    ice["nivel_elegido"] = json!(nivel);
    escribir(&dir.join("iceberg.json"), &ice)?;
    if let Some(t) = test {
        let mut tn = leer(&dir.join("test-nivel.json")).unwrap_or(json!({}));
        tn["resultado"] = t;
        escribir(&dir.join("test-nivel.json"), &tn)?;
    }
    a["nivel"] = json!({ "inicio": nivel, "meta": NIVELES[i1] });
    a["estado"] = json!("lista");
    escribir(&dir.join(ARCHIVO), &a)?;
    fs::create_dir_all(dir.join("dias")).map_err(|e| e.to_string())?;
    Ok(json!({ "focos": focos.len(), "primero": primero, "meta": NIVELES[i1] }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("la-bib-{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn ids_validos() {
        assert!(id_valido("es-tr"));
        assert!(id_valido("es-zh"));
        assert!(!id_valido("../x"));
        assert!(!id_valido("es"));
        assert!(!id_valido("es-tr-x"));
        assert!(!id_valido("ES-tr"));
    }

    #[test]
    fn el_turco_va_a_es_tr() {
        // curso.json de antes (objetivo-origen: tr-es) → academia es-tr.
        let c = json!({ "id": "tr-es", "objetivo": { "codigo": "tr" }, "origen": { "codigo": "es" } });
        assert_eq!(id_de(&c), "es-tr");
        let base = tmp("raiz");
        fs::create_dir_all(base.join("dias")).unwrap();
        fs::create_dir_all(base.join("cursos/es-tr")).unwrap();
        fs::write(base.join("curso.json"), c.to_string()).unwrap();
        fs::write(base.join("cursos/es-tr/curso.json"), "{}").unwrap();
        assert_eq!(cursos_del_repo(&base), vec![base.clone(), base.join("cursos/es-tr")]);
        // Sin cursos en el repositorio (ya migrados), no hay nada que traer.
        assert!(cursos_del_repo(&tmp("vacio")).is_empty());
    }

    #[test]
    fn importa_y_lista() {
        let base = tmp("importa");
        let curso = base.join("repo");
        fs::create_dir_all(curso.join("dias/01")).unwrap();
        fs::create_dir_all(curso.join("analitica")).unwrap();
        fs::create_dir_all(curso.join("programa")).unwrap();
        fs::write(curso.join("curso.json"), r#"{"id":"de-es","nombre":"Deutsch","objetivo":{"codigo":"de","nombre":"alemán"},"origen":{"codigo":"es","nombre":"español"},"nivel":{"inicio":"A1","meta":"B1"}}"#).unwrap();
        fs::write(curso.join("dias/01/dia.json"), "{}").unwrap();
        fs::write(curso.join("analitica/progreso.json"), "{}").unwrap();
        fs::write(curso.join("analitica/dominadas.json"), "[]").unwrap();
        fs::write(curso.join("programa/estado.json"), "{}").unwrap();
        fs::write(curso.join("programa/script.py"), "").unwrap();
        let out = base.join("outputs");
        let r = importar_curso(&curso, &out).unwrap();
        assert_eq!(r["id"], "es-de");
        let d = out.join("es-de");
        assert!(d.join("dias/01/dia.json").is_file());
        assert!(d.join("programa/estado.json").is_file());
        assert!(!d.join("programa/script.py").exists());
        assert!(!d.join("analitica/dominadas.json").exists());
        let a = leer(&d.join(ARCHIVO)).unwrap();
        assert_eq!(a["banderas"]["objetivo"], "de");
        assert_eq!(a["estado"], "lista");
        let l = listar(&out);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0]["id"], "es-de");
    }

    #[test]
    fn importa_el_turco_de_prueba_y_su_sqlite() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/academia");
        let base = tmp("turco");
        let out = base.join("outputs");
        let r = importar_curso(&raiz, &out).unwrap();
        assert_eq!(r["id"], "es-tr");
        let d = out.join("es-tr");
        let l = listar(&out);
        assert_eq!(l[0]["dias"], 3, "{}", l[0]["dias"]);
        assert!(repo::leer_correccion(&d, 1, None).is_some());
        assert!(d.join("programa/estado.json").is_file());
        // El SQLite de antes, en la carpeta de datos de su identificador.
        let datos = base.join("datos/com.rubeniriso.languageacademy");
        let viejo = base.join("datos/com.rubeniriso.turkishacademy");
        fs::create_dir_all(&viejo).unwrap();
        let db = crate::db::Db::abrir(&viejo.join("academy.db")).unwrap();
        db.fijar_dominada("ev", true).unwrap();
        drop(db);
        assert!(migrar_db(&datos, &d).unwrap().is_some());
        let nueva = crate::db::Db::abrir(&d.join(DB)).unwrap();
        assert_eq!(nueva.dominadas().unwrap(), vec!["ev".to_string()]);
        // Una vez migrado, no se vuelve a copiar.
        assert!(migrar_db(&datos, &d).unwrap().is_none());
    }

    fn academia_con_test(base: &Path) -> PathBuf {
        let d = base.join("es-ja");
        fs::create_dir_all(&d).unwrap();
        let mut qs = vec![];
        for n in ["A1", "A2", "B1", "B2", "C1"] {
            for _ in 0..4 {
                qs.push(json!({ "nivel": n, "texto": "…", "pregunta": "?", "opciones": ["a", "b", "c"], "correcta": 1 }));
            }
        }
        escribir(&d.join("test-nivel.json"), &json!({ "preguntas": qs })).unwrap();
        d
    }

    #[test]
    fn test_recomienda_el_primer_nivel_que_no_supera() {
        let d = academia_con_test(&tmp("test"));
        // A1 4/4, A2 3/4, B1 2/4, B2 1/4, C1 0/4.
        let mut r: Vec<Option<usize>> = vec![Some(1); 4];
        r.extend([Some(1), Some(1), Some(1), Some(0)]);
        r.extend([Some(1), Some(1), None, Some(0)]);
        r.extend([Some(1), None, None, None]);
        r.extend([None; 4]);
        let c = corregir_test(&d, &r).unwrap();
        assert_eq!(c["recomendado"], "B1");
        assert_eq!(c["niveles"][1]["aciertos"], 3);
        let todo = vec![Some(1); 20];
        assert_eq!(corregir_test(&d, &todo).unwrap()["recomendado"], "C2");
        let sin = test_sin_soluciones(&d).unwrap();
        assert!(sin["preguntas"][0]["correcta"].is_null());
    }

    #[test]
    fn nivel_vivo_desde_el_iceberg() {
        let d = academia_con_test(&tmp("nivel"));
        escribir(&d.join(ARCHIVO), &json!({ "id": "es-ja", "estado": "nivel", "nivel": { "inicio": "A1", "meta": "C2" } })).unwrap();
        escribir(
            &d.join("curriculo.json"),
            &json!({ "tipos_error": ["partícula"], "puntos": [
                { "id": "kana", "foco": "kana", "nivel": "A1" },
                { "id": "desu", "foco": "desu", "nivel": "A1" },
                { "id": "te", "foco": "forma te", "nivel": "A2" },
                { "id": "pasiva", "foco": "pasiva", "nivel": "B1" },
                { "id": "causativa", "foco": "causativa", "nivel": "B2" },
                { "id": "bungo", "foco": "bungo", "nivel": "C2" }
            ]}),
        )
        .unwrap();
        escribir(
            &d.join("iceberg.json"),
            &json!({ "niveles": [
                { "nivel": "A1", "puntos": [{ "id": "kana", "foco": "kana" }, { "id": "desu", "foco": "desu" }] },
                { "nivel": "A2", "puntos": [{ "id": "te", "foco": "forma te" }] }
            ]}),
        )
        .unwrap();
        let r = guardar_nivel(&d, &["kana".into(), "forma te".into()], "A2", None).unwrap();
        let p = leer(&d.join("analitica/progreso.json")).unwrap();
        assert_eq!(p["puntos"]["kana"], "medio");
        // Sin marcar en el iceberg, aunque sea de un nivel por debajo: desconocido y se repasa.
        assert_eq!(p["puntos"]["desu"], "desconocido");
        assert_eq!(p["puntos"]["forma te"], "medio");
        assert_eq!(p["puntos"]["pasiva"], "desconocido");
        let e = leer(&d.join("programa/estado.json")).unwrap();
        assert_eq!(e["focos_restantes"], json!(["desu", "pasiva", "causativa"]));
        assert_eq!(r["meta"], "B2");
        let a = leer(&d.join(ARCHIVO)).unwrap();
        assert_eq!(a["estado"], "lista");
        assert_eq!(a["nivel"]["inicio"], "A2");
    }

    #[test]
    fn una_academia_sin_banderas_las_toma_de_sus_idiomas() {
        let d = tmp("sin-banderas");
        fs::write(d.join(ARCHIVO), r#"{ "origen": { "codigo": "es" }, "objetivo": { "codigo": "en" }, "banderas": { "origen": "mx" } }"#).unwrap();
        let r = resumen(&d);
        assert_eq!(r["banderas"]["origen"], "mx");
        assert_eq!(r["banderas"]["objetivo"], "gb");
    }
}
