//! Banco local SQLite (WAL, synchronous=NORMAL): uma escrita em lote por minuto.

use rusqlite::{params, Connection};
use std::path::Path;

pub struct Banco {
    pub con: Connection,
}

/// Guarda TUDO (pedido do Rafael, 02/12/2026: "banco de dados offline sem limite"). Só se o banco passar do teto
/// (cerca de 12 anos no ritmo de 4,5 MB por dia) é que a série por minuto volta a valer só os últimos 90 dias.
pub const TETO_BYTES: i64 = 20 * 1024 * 1024 * 1024;
pub const DIAS_MINUTO: i64 = 90;

impl Banco {
    pub fn abrir(caminho: &Path) -> rusqlite::Result<Banco> {
        let con = Connection::open(caminho)?;
        con.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             PRAGMA busy_timeout=5000;
             CREATE TABLE IF NOT EXISTS minuto (
                 ts INTEGER NOT NULL, disp TEXT NOT NULL, chave TEXT NOT NULL,
                 n INTEGER NOT NULL, media REAL NOT NULL, minimo REAL NOT NULL, maximo REAL NOT NULL,
                 PRIMARY KEY (disp, chave, ts)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS hora (
                 ts INTEGER NOT NULL, disp TEXT NOT NULL, chave TEXT NOT NULL,
                 n INTEGER NOT NULL, media REAL NOT NULL, minimo REAL NOT NULL, maximo REAL NOT NULL,
                 PRIMARY KEY (disp, chave, ts)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS evento (
                 ts INTEGER NOT NULL, disp TEXT NOT NULL, tipo TEXT NOT NULL, detalhe TEXT NOT NULL);
             CREATE INDEX IF NOT EXISTS evento_ts ON evento (disp, ts);
             CREATE TABLE IF NOT EXISTS uso_app (
                 ts INTEGER NOT NULL, disp TEXT NOT NULL, app TEXT NOT NULL,
                 segundos REAL NOT NULL, toques INTEGER NOT NULL,
                 PRIMARY KEY (disp, app, ts)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS toque (
                 dia INTEGER NOT NULL, disp TEXT NOT NULL, app TEXT NOT NULL, celula INTEGER NOT NULL,
                 tipo TEXT NOT NULL, n INTEGER NOT NULL,
                 PRIMARY KEY (disp, app, dia, celula, tipo)) WITHOUT ROWID;",
        )?;
        Ok(Banco { con })
    }

    /// Junta as linhas de `minuto` da hora em `hora`; só apaga o antigo se o banco passou do teto.
    pub fn manutencao(&self, agora: i64) -> rusqlite::Result<()> {
        self.manutencao_com_teto(agora, TETO_BYTES)
    }

    fn manutencao_com_teto(&self, agora: i64, teto: i64) -> rusqlite::Result<()> {
        let hora_atual = agora - agora.rem_euclid(3600);
        self.con.execute(
            "INSERT OR REPLACE INTO hora (ts, disp, chave, n, media, minimo, maximo)
             SELECT ts - (ts % 3600), disp, chave, SUM(n), SUM(media * n) / SUM(n), MIN(minimo), MAX(maximo)
             FROM minuto WHERE ts >= ?1 - 7200 AND ts < ?1 GROUP BY ts - (ts % 3600), disp, chave",
            params![hora_atual],
        )?;
        let paginas: i64 = self.con.query_row("PRAGMA page_count", [], |r| r.get(0))?;
        let livres: i64 = self.con.query_row("PRAGMA freelist_count", [], |r| r.get(0))?;
        let tamanho: i64 = self.con.query_row("PRAGMA page_size", [], |r| r.get(0))?;
        if (paginas - livres) * tamanho < teto {
            return Ok(());
        }
        let limite = agora - DIAS_MINUTO * 86_400;
        self.con.execute("DELETE FROM minuto WHERE ts < ?1", params![limite])?;
        self.con.execute("DELETE FROM evento WHERE ts < ?1", params![limite])?;
        self.con.execute("DELETE FROM uso_app WHERE ts < ?1", params![limite])?;
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn guarda_tudo_ate_o_teto() {
        let b = Banco::abrir(Path::new(":memory:")).unwrap();
        b.con.execute("INSERT INTO minuto VALUES (60, 'a12', 'x', 1, 1, 1, 1)", []).unwrap();
        let conta = || b.con.query_row("SELECT COUNT(*) FROM minuto", [], |r| r.get::<_, i64>(0)).unwrap();
        b.manutencao(4_000_000_000).unwrap(); // mais de 100 anos depois: continua la
        assert_eq!(conta(), 1);
        b.manutencao_com_teto(4_000_000_000, 1).unwrap(); // acima do teto: so os ultimos 90 dias
        assert_eq!(conta(), 0);
    }
    #[test]
    fn abre_e_junta_por_hora() {
        let b = Banco::abrir(Path::new(":memory:")).unwrap();
        for (ts, v) in [(3600 * 10, 10.0), (3600 * 10 + 60, 30.0)] {
            b.con
                .execute(
                    "INSERT INTO minuto VALUES (?1, 'pc', 'cpu.total_pct', 6, ?2, ?2, ?2)",
                    params![ts, v],
                )
                .unwrap();
        }
        b.manutencao(3600 * 11 + 5).unwrap();
        let (n, media): (i64, f64) = b
            .con
            .query_row("SELECT n, media FROM hora WHERE chave='cpu.total_pct'", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
        assert_eq!(n, 12);
        assert!((media - 20.0).abs() < 1e-9);
    }
}
