//! Junta os registros na memória e grava uma vez por minuto (o disco quase não acorda).

use crate::banco::Banco;
use crate::coleta::Registro;
use crate::privacidade;
use rusqlite::params;
use std::collections::HashMap;

#[derive(Default, Debug, Clone, Copy)]
pub struct Acumulado {
    pub n: u32,
    pub soma: f64,
    pub minimo: f64,
    pub maximo: f64,
}

impl Acumulado {
    fn somar(&mut self, v: f64) {
        if self.n == 0 {
            self.minimo = v;
            self.maximo = v;
        } else {
            self.minimo = self.minimo.min(v);
            self.maximo = self.maximo.max(v);
        }
        self.n += 1;
        self.soma += v;
    }
}

#[derive(Default)]
pub struct Agregador {
    valores: HashMap<(String, String), Acumulado>,
    eventos: Vec<(i64, String, String, String)>,
    uso: HashMap<(String, String), (f64, u32)>,
    toques: HashMap<(String, String, u16, String), u32>,
    pub descartados: u64,
}

impl Agregador {
    pub fn receber(&mut self, r: Registro, ts: i64) {
        match r {
            Registro::Valor { disp, chave, valor } => {
                if !valor.is_finite() || !privacidade::chave_valida(&chave) {
                    self.descartados += 1;
                    return;
                }
                self.valores.entry((disp, chave)).or_default().somar(valor);
            }
            Registro::Evento { disp, tipo, detalhe } => {
                if !privacidade::chave_valida(&tipo) || !privacidade::detalhe_seguro(&detalhe) || self.eventos.len() > 5000 {
                    self.descartados += 1;
                    return;
                }
                self.eventos.push((ts, disp, tipo, detalhe.to_string()));
            }
            Registro::UsoApp { disp, app, segundos, toques } => {
                let e = self.uso.entry((disp, privacidade::nome_app(&app))).or_default();
                e.0 += segundos.max(0.0);
                e.1 += toques;
            }
            Registro::Toque { disp, app, celula, tipo } => {
                if !privacidade::chave_valida(&tipo) {
                    self.descartados += 1;
                    return;
                }
                *self.toques.entry((disp, privacidade::nome_app(&app), celula, tipo)).or_default() += 1;
            }
        }
    }

    pub fn vazio(&self) -> bool {
        self.valores.is_empty() && self.eventos.is_empty() && self.uso.is_empty() && self.toques.is_empty()
    }

    /// Grava tudo no minuto `ts_min` (início do minuto) numa transação só e esvazia a memória.
    pub fn gravar(&mut self, banco: &mut Banco, ts_min: i64) -> rusqlite::Result<usize> {
        let tx = banco.con.transaction()?;
        let mut linhas = 0;
        for ((disp, chave), a) in self.valores.drain() {
            tx.execute(
                "INSERT INTO minuto (ts, disp, chave, n, media, minimo, maximo) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT (disp, chave, ts) DO UPDATE SET
                   media = (media * n + excluded.media * excluded.n) / (n + excluded.n),
                   n = n + excluded.n, minimo = MIN(minimo, excluded.minimo), maximo = MAX(maximo, excluded.maximo)",
                params![ts_min, disp, chave, a.n, a.soma / a.n as f64, a.minimo, a.maximo],
            )?;
            linhas += 1;
        }
        for (ts, disp, tipo, detalhe) in self.eventos.drain(..) {
            tx.execute("INSERT INTO evento (ts, disp, tipo, detalhe) VALUES (?1, ?2, ?3, ?4)", params![ts, disp, tipo, detalhe])?;
            linhas += 1;
        }
        for ((disp, app), (seg, toques)) in self.uso.drain() {
            tx.execute(
                "INSERT INTO uso_app (ts, disp, app, segundos, toques) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (disp, app, ts) DO UPDATE SET segundos = segundos + excluded.segundos,
                   toques = toques + excluded.toques",
                params![ts_min, disp, app, seg, toques],
            )?;
            linhas += 1;
        }
        let dia = ts_min.div_euclid(86_400);
        for ((disp, app, celula, tipo), n) in self.toques.drain() {
            tx.execute(
                "INSERT INTO toque (dia, disp, app, celula, tipo, n) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (disp, app, dia, celula, tipo) DO UPDATE SET n = n + excluded.n",
                params![dia, disp, app, celula, tipo, n],
            )?;
            linhas += 1;
        }
        tx.commit()?;
        Ok(linhas)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::path::Path;
    #[test]
    fn junta_e_grava() {
        let mut b = Banco::abrir(Path::new(":memory:")).unwrap();
        let mut a = Agregador::default();
        for v in [10.0, 20.0, 30.0] {
            a.receber(Registro::Valor { disp: "pc".into(), chave: "cpu.total_pct".into(), valor: v }, 0);
        }
        a.receber(Registro::Valor { disp: "pc".into(), chave: "Chave Errada".into(), valor: 1.0 }, 0);
        a.receber(Registro::Evento { disp: "pc".into(), tipo: "url".into(), detalhe: serde_json::json!({"u": "https://x"}) }, 0);
        a.receber(Registro::UsoApp { disp: "pc".into(), app: r"C:\x\obs64.exe".into(), segundos: 10.0, toques: 0 }, 0);
        assert_eq!(a.descartados, 2);
        assert_eq!(a.gravar(&mut b, 600).unwrap(), 2);
        let (n, media, mx): (i64, f64, f64) = b
            .con
            .query_row("SELECT n, media, maximo FROM minuto", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap();
        assert_eq!((n, media, mx), (3, 20.0, 30.0));
        let app: String = b.con.query_row("SELECT app FROM uso_app", [], |r| r.get(0)).unwrap();
        assert_eq!(app, "obs64.exe");
        assert!(a.vazio());
    }
}
