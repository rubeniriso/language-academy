//! Datos del alumno en SQLite: palabras dominadas, respuestas, ajustes, eventos y mazo de repaso.

use crate::srs::{self, Boton, Estado, Opciones, Plan};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub struct Db(Connection);

const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS ajustes (clave TEXT PRIMARY KEY, valor TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS dominadas (lema TEXT PRIMARY KEY, desde TEXT NOT NULL DEFAULT (datetime('now','localtime')));
CREATE TABLE IF NOT EXISTS respuestas (
  dia INTEGER NOT NULL, item TEXT NOT NULL, valor TEXT NOT NULL,
  actualizado TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  PRIMARY KEY (dia, item)
);
CREATE TABLE IF NOT EXISTS correcciones (
  dia INTEGER PRIMARY KEY, json TEXT NOT NULL,
  importada TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE TABLE IF NOT EXISTS eventos (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  ts TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%f','now','localtime')),
  tipo TEXT NOT NULL, dia INTEGER, datos TEXT
);
CREATE TABLE IF NOT EXISTS tarjetas (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  lema TEXT NOT NULL UNIQUE, es TEXT NOT NULL DEFAULT '',
  forma TEXT, forma_es TEXT, gram TEXT, frase TEXT, frase_es TEXT, dia INTEGER,
  estado TEXT NOT NULL DEFAULT 'nueva', paso INTEGER NOT NULL DEFAULT 0,
  intervalo INTEGER NOT NULL DEFAULT 0, facilidad INTEGER NOT NULL DEFAULT 0,
  vence INTEGER NOT NULL DEFAULT 0, vence_dia INTEGER NOT NULL DEFAULT 0,
  fallos INTEGER NOT NULL DEFAULT 0, repasos INTEGER NOT NULL DEFAULT 0,
  sanguijuela INTEGER NOT NULL DEFAULT 0,
  creada TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE TABLE IF NOT EXISTS revisiones (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  tarjeta INTEGER NOT NULL REFERENCES tarjetas(id) ON DELETE CASCADE,
  ts INTEGER NOT NULL, dia INTEGER NOT NULL, boton INTEGER NOT NULL, estado TEXT NOT NULL,
  intervalo_antes INTEGER NOT NULL, intervalo INTEGER NOT NULL, facilidad INTEGER NOT NULL,
  ms INTEGER NOT NULL, antes TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS revisiones_dia ON revisiones (dia);
";

/// Hora del repaso, calculada en la interfaz con la zona horaria local.
/// `ahora` en segundos Unix; `hoy` es el día de repaso (cambia a la hora de corte); `fin` es cuándo empieza mañana.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Reloj {
    pub ahora: i64,
    pub hoy: i64,
    pub fin: i64,
}

/// Lo que se manda al mazo desde una historia o desde el vocabulario.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct NuevaTarjeta {
    pub lema: String,
    #[serde(default)]
    pub es: String,
    pub forma: Option<String>,
    pub forma_es: Option<String>,
    pub gram: Option<String>,
    pub frase: Option<String>,
    pub frase_es: Option<String>,
    pub dia: Option<i64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Tarjeta {
    pub id: i64,
    #[serde(flatten)]
    pub datos: NuevaTarjeta,
    #[serde(flatten)]
    pub plan: Plan,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Cuenta {
    pub nuevas: i64,
    pub aprendiendo: i64,
    pub repaso: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Cola {
    pub cuenta: Cuenta,
    pub tarjeta: Option<Tarjeta>,
    /// Segundos de espera de cada botón (Again, Hard, Good) para la tarjeta de arriba.
    pub previsto: Option<[i64; 3]>,
    /// Cuándo vuelve la siguiente tarjeta en aprendizaje, si es hoy y no hay nada antes.
    pub proxima: Option<i64>,
    pub hay_deshacer: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct ParaDominar {
    pub lema: String,
    pub es: String,
    pub intervalo: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Resumen {
    pub total: i64,
    pub nuevas: i64,
    pub aprendiendo: i64,
    pub repaso: i64,
    pub maduras: i64,
    pub revisiones_7d: i64,
    pub aciertos_7d: i64,
    pub sanguijuelas: Vec<String>,
    pub para_dominar: Vec<ParaDominar>,
    pub pendientes: Cuenta,
}

const COLS: &str = "id, lema, es, forma, forma_es, gram, frase, frase_es, dia, estado, paso, intervalo, facilidad, vence, vence_dia, fallos, repasos, sanguijuela";
/// Las dominadas no se repasan: salen de la cola sin borrarse del mazo.
const ACTIVA: &str = "lema NOT IN (SELECT lema FROM dominadas)";

fn fila(r: &Row) -> rusqlite::Result<Tarjeta> {
    Ok(Tarjeta {
        id: r.get(0)?,
        datos: NuevaTarjeta {
            lema: r.get(1)?,
            es: r.get(2)?,
            forma: r.get(3)?,
            forma_es: r.get(4)?,
            gram: r.get(5)?,
            frase: r.get(6)?,
            frase_es: r.get(7)?,
            dia: r.get(8)?,
        },
        plan: Plan {
            estado: Estado::desde_str(&r.get::<_, String>(9)?),
            paso: r.get(10)?,
            intervalo: r.get(11)?,
            facilidad: r.get(12)?,
            vence: r.get(13)?,
            vence_dia: r.get(14)?,
            fallos: r.get(15)?,
            repasos: r.get(16)?,
            sanguijuela: r.get(17)?,
        },
    })
}

impl Db {
    pub fn abrir(ruta: &Path) -> rusqlite::Result<Self> {
        let c = Connection::open(ruta)?;
        c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        c.execute_batch(ESQUEMA)?;
        Ok(Db(c))
    }

    /// Base vacía en memoria: la que hay mientras no se abre ninguna academia.
    pub fn memoria() -> Self {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        c.execute_batch(ESQUEMA).unwrap();
        Db(c)
    }

    pub fn ajuste(&self, clave: &str) -> rusqlite::Result<Option<String>> {
        self.0
            .query_row("SELECT valor FROM ajustes WHERE clave = ?1", [clave], |r| r.get(0))
            .optional()
    }

    pub fn fijar_ajuste(&self, clave: &str, valor: &str) -> rusqlite::Result<()> {
        self.0.execute(
            "INSERT INTO ajustes (clave, valor) VALUES (?1, ?2)
             ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
            params![clave, valor],
        )?;
        Ok(())
    }

    pub fn dominadas(&self) -> rusqlite::Result<Vec<String>> {
        let mut st = self.0.prepare("SELECT lema FROM dominadas")?;
        let v = st.query_map([], |r| r.get(0))?.collect::<Result<Vec<String>, _>>()?;
        Ok(v)
    }

    pub fn fijar_dominada(&self, lema: &str, si: bool) -> rusqlite::Result<()> {
        if si {
            self.0.execute("INSERT OR IGNORE INTO dominadas (lema) VALUES (?1)", [lema])?;
        } else {
            self.0.execute("DELETE FROM dominadas WHERE lema = ?1", [lema])?;
        }
        self.evento("dominada_toggle", None, &format!(r#"{{"lema":{:?},"estado":{}}}"#, lema, si))
    }

    /// Une las dominadas de un archivo (p. ej. analitica/dominadas.json) con las de la base.
    pub fn importar_dominadas(&self, lemas: &[String]) -> rusqlite::Result<()> {
        for l in lemas {
            self.0.execute("INSERT OR IGNORE INTO dominadas (lema) VALUES (?1)", [l])?;
        }
        Ok(())
    }

    pub fn respuestas(&self, dia: i64) -> rusqlite::Result<BTreeMap<String, String>> {
        let mut st = self.0.prepare("SELECT item, valor FROM respuestas WHERE dia = ?1")?;
        let m = st
            .query_map([dia], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<BTreeMap<String, String>, _>>()?;
        Ok(m)
    }

    pub fn guardar_respuesta(&self, dia: i64, item: &str, valor: &str) -> rusqlite::Result<()> {
        self.0.execute(
            "INSERT INTO respuestas (dia, item, valor) VALUES (?1, ?2, ?3)
             ON CONFLICT(dia, item) DO UPDATE SET valor = excluded.valor, actualizado = datetime('now','localtime')",
            params![dia, item, valor],
        )?;
        Ok(())
    }

    /// Correcciones importadas a mano (pegadas o desde un archivo), por día.
    pub fn correccion(&self, dia: i64) -> rusqlite::Result<Option<String>> {
        self.0
            .query_row("SELECT json FROM correcciones WHERE dia = ?1", [dia], |r| r.get(0))
            .optional()
    }

    pub fn guardar_correccion(&self, dia: i64, json: &str) -> rusqlite::Result<()> {
        self.0.execute(
            "INSERT INTO correcciones (dia, json) VALUES (?1, ?2)
             ON CONFLICT(dia) DO UPDATE SET json = excluded.json, importada = datetime('now','localtime')",
            params![dia, json],
        )?;
        Ok(())
    }

    pub fn borrar_correccion(&self, dia: i64) -> rusqlite::Result<()> {
        self.0.execute("DELETE FROM correcciones WHERE dia = ?1", [dia])?;
        Ok(())
    }

    pub fn opciones_srs(&self) -> rusqlite::Result<Opciones> {
        Ok(self.ajuste("srs")?.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default())
    }

    pub fn fijar_opciones_srs(&self, o: &Opciones) -> rusqlite::Result<()> {
        self.fijar_ajuste("srs", &serde_json::to_string(o).unwrap_or_default())
    }

    /// Mete palabras en el mazo. Una palabra que ya está no se duplica. Devuelve cuántas entran.
    pub fn anadir_tarjetas(&self, v: &[NuevaTarjeta]) -> rusqlite::Result<usize> {
        let mut n = 0;
        for t in v {
            let lema = t.lema.trim();
            if lema.is_empty() {
                continue;
            }
            n += self.0.execute(
                "INSERT OR IGNORE INTO tarjetas (lema, es, forma, forma_es, gram, frase, frase_es, dia)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![lema, t.es, t.forma, t.forma_es, t.gram, t.frase, t.frase_es, t.dia],
            )?;
        }
        if n > 0 {
            let lemas: Vec<&str> = v.iter().map(|t| t.lema.as_str()).collect();
            self.evento("repaso_anadir", None, &serde_json::json!({ "lemas": lemas, "nuevas": n }).to_string())?;
        }
        Ok(n)
    }

    pub fn lemas_mazo(&self) -> rusqlite::Result<Vec<String>> {
        let mut st = self.0.prepare("SELECT lema FROM tarjetas")?;
        let v = st.query_map([], |r| r.get(0))?.collect::<Result<Vec<String>, _>>()?;
        Ok(v)
    }

    pub fn tarjeta(&self, id: i64) -> rusqlite::Result<Option<Tarjeta>> {
        self.0.query_row(&format!("SELECT {COLS} FROM tarjetas WHERE id = ?1"), [id], fila).optional()
    }

    fn una(&self, filtro: &str, orden: &str, p: impl rusqlite::Params) -> rusqlite::Result<Option<Tarjeta>> {
        self.0
            .query_row(&format!("SELECT {COLS} FROM tarjetas WHERE {ACTIVA} AND {filtro} ORDER BY {orden} LIMIT 1"), p, fila)
            .optional()
    }

    fn contar(&self, sql: &str, p: impl rusqlite::Params) -> rusqlite::Result<i64> {
        self.0.query_row(sql, p, |r| r.get(0))
    }

    pub fn cuenta(&self, r: &Reloj, o: &Opciones) -> rusqlite::Result<Cuenta> {
        let hechas = |estado: &str| self.contar("SELECT COUNT(*) FROM revisiones WHERE dia = ?1 AND estado = ?2", params![r.hoy, estado]);
        let nuevas = self.contar(&format!("SELECT COUNT(*) FROM tarjetas WHERE {ACTIVA} AND estado = 'nueva'"), [])?;
        let repaso = self.contar(&format!("SELECT COUNT(*) FROM tarjetas WHERE {ACTIVA} AND estado = 'repaso' AND vence_dia <= ?1"), [r.hoy])?;
        let aprendiendo = self.contar(
            &format!("SELECT COUNT(*) FROM tarjetas WHERE {ACTIVA} AND estado IN ('aprendiendo','reaprendiendo') AND vence < ?1"),
            [r.fin],
        )?;
        Ok(Cuenta {
            nuevas: nuevas.min((o.nuevas_dia as i64 - hechas("nueva")?).max(0)),
            aprendiendo,
            repaso: repaso.min((o.repasos_dia as i64 - hechas("repaso")?).max(0)),
        })
    }

    /// Cola de Anki: aprendizaje vencido, repasos del día, nuevas y, si no queda nada, aprendizaje adelantado.
    pub fn cola(&self, r: &Reloj, o: &Opciones) -> rusqlite::Result<Cola> {
        let cuenta = self.cuenta(r, o)?;
        let aprendizaje = "estado IN ('aprendiendo','reaprendiendo') AND vence <= ?1";
        let mut t = self.una(aprendizaje, "vence, id", [r.ahora])?;
        if t.is_none() && cuenta.repaso > 0 {
            // Anki: por fecha y luego al azar. El azar sale del id para que no cambie entre llamadas.
            t = self.una("estado = 'repaso' AND vence_dia <= ?1", "vence_dia, (id * 2654435761) % 4294967296", [r.hoy])?;
        }
        if t.is_none() && cuenta.nuevas > 0 {
            t = self.una("estado = 'nueva'", "id", [])?;
        }
        if t.is_none() {
            t = self.una(aprendizaje, "vence, id", [r.ahora + o.adelanto as i64])?;
        }
        let proxima = if t.is_none() {
            self.0.query_row(
                &format!("SELECT MIN(vence) FROM tarjetas WHERE {ACTIVA} AND estado IN ('aprendiendo','reaprendiendo') AND vence < ?1"),
                [r.fin],
                |x| x.get(0),
            )?
        } else {
            None
        };
        let previsto = t.as_ref().map(|t| srs::previsto(&t.plan, r.ahora, r.hoy, o, srs::semilla(t.id, t.plan.repasos)));
        let hay_deshacer = self.contar("SELECT COUNT(*) FROM revisiones WHERE dia = ?1", [r.hoy])? > 0;
        Ok(Cola { cuenta, tarjeta: t, previsto, proxima, hay_deshacer })
    }

    /// Aplica la respuesta y la apunta en `revisiones` con el estado de antes, para poder deshacer.
    pub fn responder(&self, id: i64, boton: u8, r: &Reloj, ms: i64, o: &Opciones) -> Result<Tarjeta, String> {
        let b = Boton::desde(boton).ok_or("El botón debe ser 1, 2 o 3.")?;
        let t = self.tarjeta(id).map_err(|e| e.to_string())?.ok_or("Esa tarjeta ya no está en el mazo.")?;
        let n = srs::responder(&t.plan, b, r.ahora, r.hoy, o, srs::semilla(t.id, t.plan.repasos));
        let antes = serde_json::to_string(&t.plan).map_err(|e| e.to_string())?;
        let ms = ms.clamp(0, 60_000);
        let tx = |e: rusqlite::Error| e.to_string();
        self.0
            .execute(
                "INSERT INTO revisiones (tarjeta, ts, dia, boton, estado, intervalo_antes, intervalo, facilidad, ms, antes)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![id, r.ahora, r.hoy, boton, t.plan.estado.como_str(), t.plan.intervalo, n.intervalo, n.facilidad, ms, antes],
            )
            .map_err(tx)?;
        self.guardar_plan(id, &n).map_err(tx)?;
        self.evento(
            "repaso",
            None,
            &serde_json::json!({ "lema": t.datos.lema, "boton": boton, "estado": t.plan.estado, "intervalo": n.intervalo, "ms": ms }).to_string(),
        )
        .map_err(tx)?;
        Ok(Tarjeta { plan: n, ..t })
    }

    fn guardar_plan(&self, id: i64, p: &Plan) -> rusqlite::Result<()> {
        self.0.execute(
            "UPDATE tarjetas SET estado = ?2, paso = ?3, intervalo = ?4, facilidad = ?5, vence = ?6, vence_dia = ?7,
             fallos = ?8, repasos = ?9, sanguijuela = ?10 WHERE id = ?1",
            params![id, p.estado.como_str(), p.paso, p.intervalo, p.facilidad, p.vence, p.vence_dia, p.fallos, p.repasos, p.sanguijuela],
        )?;
        Ok(())
    }

    /// Deshace la última respuesta. Devuelve la tarjeta tal como estaba, o None si no había nada que deshacer.
    pub fn deshacer(&self) -> rusqlite::Result<Option<Tarjeta>> {
        let ultima: Option<(i64, i64, String)> = self
            .0
            .query_row("SELECT id, tarjeta, antes FROM revisiones ORDER BY id DESC LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()?;
        let Some((rev, id, antes)) = ultima else { return Ok(None) };
        if let Ok(p) = serde_json::from_str::<Plan>(&antes) {
            self.guardar_plan(id, &p)?;
        }
        self.0.execute("DELETE FROM revisiones WHERE id = ?1", [rev])?;
        self.tarjeta(id)
    }

    /// La cola, pero con `t` delante: tras deshacer, Anki vuelve a enseñar esa misma tarjeta.
    pub fn cola_con(&self, t: Tarjeta, r: &Reloj, o: &Opciones) -> rusqlite::Result<Cola> {
        let mut c = self.cola(r, o)?;
        if !self.dominadas()?.contains(&t.datos.lema) {
            c.previsto = Some(srs::previsto(&t.plan, r.ahora, r.hoy, o, srs::semilla(t.id, t.plan.repasos)));
            c.tarjeta = Some(t);
            c.proxima = None;
        }
        Ok(c)
    }

    pub fn sanguijuelas(&self) -> rusqlite::Result<Vec<String>> {
        let mut st = self.0.prepare(&format!("SELECT lema FROM tarjetas WHERE sanguijuela = 1 AND {ACTIVA} ORDER BY lema"))?;
        let v = st.query_map([], |r| r.get(0))?.collect::<Result<Vec<String>, _>>()?;
        Ok(v)
    }

    pub fn resumen_repaso(&self, r: &Reloj, o: &Opciones) -> rusqlite::Result<Resumen> {
        let por = |estado: &str| self.contar(&format!("SELECT COUNT(*) FROM tarjetas WHERE {ACTIVA} AND estado = ?1"), [estado]);
        let mut st = self.0.prepare(&format!(
            "SELECT lema, es, intervalo FROM tarjetas WHERE {ACTIVA} AND estado = 'repaso' AND intervalo >= ?1 ORDER BY intervalo DESC, lema"
        ))?;
        let para_dominar = st
            .query_map([srs::MADURA], |x| Ok(ParaDominar { lema: x.get(0)?, es: x.get(1)?, intervalo: x.get(2)? }))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Resumen {
            total: self.contar(&format!("SELECT COUNT(*) FROM tarjetas WHERE {ACTIVA}"), [])?,
            nuevas: por("nueva")?,
            aprendiendo: por("aprendiendo")? + por("reaprendiendo")?,
            repaso: por("repaso")?,
            maduras: para_dominar.len() as i64,
            revisiones_7d: self.contar("SELECT COUNT(*) FROM revisiones WHERE dia > ?1 AND estado = 'repaso'", [r.hoy - 7])?,
            aciertos_7d: self.contar("SELECT COUNT(*) FROM revisiones WHERE dia > ?1 AND estado = 'repaso' AND boton > 1", [r.hoy - 7])?,
            sanguijuelas: self.sanguijuelas()?,
            para_dominar,
            pendientes: self.cuenta(r, o)?,
        })
    }

    pub fn evento(&self, tipo: &str, dia: Option<i64>, datos: &str) -> rusqlite::Result<()> {
        self.0.execute(
            "INSERT INTO eventos (tipo, dia, datos) VALUES (?1, ?2, ?3)",
            params![tipo, dia, datos],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dominadas_toggle() {
        let db = Db::memoria();
        db.fijar_dominada("ekmek", true).unwrap();
        db.fijar_dominada("çay", true).unwrap();
        db.fijar_dominada("ekmek", false).unwrap();
        assert_eq!(db.dominadas().unwrap(), vec!["çay".to_string()]);
    }

    #[test]
    fn correccion_importada() {
        let db = Db::memoria();
        assert!(db.correccion(1).unwrap().is_none());
        db.guardar_correccion(1, "{\"nota\":7}").unwrap();
        db.guardar_correccion(1, "{\"nota\":8}").unwrap();
        assert_eq!(db.correccion(1).unwrap().unwrap(), "{\"nota\":8}");
        db.borrar_correccion(1).unwrap();
        assert!(db.correccion(1).unwrap().is_none());
    }

    #[test]
    fn respuestas_se_sobrescriben() {
        let db = Db::memoria();
        db.guardar_respuesta(1, "loc_ev", "evda").unwrap();
        db.guardar_respuesta(1, "loc_ev", "evde").unwrap();
        assert_eq!(db.respuestas(1).unwrap().get("loc_ev").unwrap(), "evde");
        assert!(db.respuestas(2).unwrap().is_empty());
    }

    const R: Reloj = Reloj { ahora: 1_800_000_000, hoy: 20_000, fin: 1_800_050_000 };

    fn palabra(lema: &str) -> NuevaTarjeta {
        NuevaTarjeta { lema: lema.into(), es: "x".into(), ..Default::default() }
    }

    #[test]
    fn el_mazo_no_duplica() {
        let db = Db::memoria();
        assert_eq!(db.anadir_tarjetas(&[palabra("ekmek"), palabra("çay")]).unwrap(), 2);
        assert_eq!(db.anadir_tarjetas(&[palabra("ekmek")]).unwrap(), 0);
        assert_eq!(db.lemas_mazo().unwrap().len(), 2);
    }

    #[test]
    fn cola_de_nuevas_con_limite_y_deshacer() {
        let db = Db::memoria();
        let mut o = Opciones::default();
        o.nuevas_dia = 2;
        db.anadir_tarjetas(&[palabra("a"), palabra("b"), palabra("c")]).unwrap();
        let c = db.cola(&R, &o).unwrap();
        assert_eq!(c.cuenta, Cuenta { nuevas: 2, aprendiendo: 0, repaso: 0 });
        assert_eq!(c.previsto, Some([60, 330, 600]));
        let t = c.tarjeta.unwrap();
        assert_eq!(t.datos.lema, "a");
        db.responder(t.id, 3, &R, 2000, &o).unwrap();
        let c = db.cola(&R, &o).unwrap();
        assert_eq!(c.cuenta, Cuenta { nuevas: 1, aprendiendo: 1, repaso: 0 });
        assert_eq!(c.tarjeta.as_ref().unwrap().datos.lema, "b");
        db.responder(c.tarjeta.unwrap().id, 3, &R, 2000, &o).unwrap();
        // Límite de 2 nuevas alcanzado: sale la primera en aprendizaje, adelantada (vence en 10 min, dentro de los 20 de adelanto).
        let c = db.cola(&R, &o).unwrap();
        assert_eq!(c.cuenta.nuevas, 0);
        assert_eq!(c.tarjeta.unwrap().datos.lema, "a");
        let t = db.deshacer().unwrap().unwrap();
        assert_eq!((t.datos.lema.as_str(), t.plan.estado), ("b", Estado::Nueva));
        assert_eq!(db.cola_con(t, &R, &o).unwrap().tarjeta.unwrap().datos.lema, "b");
        assert_eq!(db.cola(&R, &o).unwrap().cuenta.nuevas, 1);
    }

    #[test]
    fn las_dominadas_salen_de_la_cola() {
        let db = Db::memoria();
        let o = Opciones::default();
        db.anadir_tarjetas(&[palabra("ev")]).unwrap();
        db.fijar_dominada("ev", true).unwrap();
        let c = db.cola(&R, &o).unwrap();
        assert!(c.tarjeta.is_none());
        assert_eq!(c.cuenta.nuevas, 0);
        db.fijar_dominada("ev", false).unwrap();
        assert!(db.cola(&R, &o).unwrap().tarjeta.is_some());
    }

    #[test]
    fn repaso_vencido_y_proxima() {
        let db = Db::memoria();
        let o = Opciones::default();
        db.anadir_tarjetas(&[palabra("göz")]).unwrap();
        let id = db.cola(&R, &o).unwrap().tarjeta.unwrap().id;
        db.responder(id, 3, &R, 0, &o).unwrap();
        let mas_tarde = Reloj { ahora: R.ahora + 600, ..R };
        db.responder(id, 3, &mas_tarde, 0, &o).unwrap();
        // Graduada a 1 día: hoy no queda nada; mañana vence.
        let c = db.cola(&mas_tarde, &o).unwrap();
        assert!(c.tarjeta.is_none() && c.proxima.is_none());
        let manana = Reloj { ahora: R.fin + 10, hoy: R.hoy + 1, fin: R.fin + 86_400 };
        let c = db.cola(&manana, &o).unwrap();
        assert_eq!(c.cuenta.repaso, 1);
        assert_eq!(c.previsto.unwrap()[2] / 86_400, 3);
        let r = db.resumen_repaso(&manana, &o).unwrap();
        assert_eq!((r.total, r.repaso, r.revisiones_7d), (1, 1, 0));
    }
}
