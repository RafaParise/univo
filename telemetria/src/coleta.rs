//! O contrato entre as fontes de dados e o agregador.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Um dado coletado. `disp` é o aparelho ("pc", "a12"...); `chave` usa pontos ("cpu.total_pct", "bateria.temp_c").
#[derive(Debug, Clone, PartialEq)]
pub enum Registro {
    /// Número amostrado (vira n/média/mín/máx por minuto).
    Valor { disp: String, chave: String, valor: f64 },
    /// Algo que aconteceu (processo novo, app em primeiro plano, giro de tela...). `detalhe` é JSON pequeno, SEM texto livre.
    Evento { disp: String, tipo: String, detalhe: serde_json::Value },
    /// Tempo de uso de um app/processo em primeiro plano e toques nele (somados por minuto).
    UsoApp { disp: String, app: String, segundos: f64, toques: u32 },
    /// Toque agregado numa célula do mapa de calor (grade fixa) de um app.
    Toque { disp: String, app: String, celula: u16, tipo: String },
}

/// Uma fonte de telemetria. `coletar` deve ser rápido (< 1 s) e nunca entrar em pânico; erro vira texto no tel.log.
pub trait Fonte: Send {
    fn nome(&self) -> &str;
    /// De quanto em quanto tempo o agendador chama `coletar`.
    fn intervalo(&self) -> Duration;
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String>;
}

pub fn agora_s() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Data e hora local aproximada (UTC-3, Brasília) para o log; o banco guarda segundos Unix.
pub fn agora_iso() -> String {
    hora_local(agora_s())
}

pub fn hora_local(ts: i64) -> String {
    let t = ts - 3 * 3600;
    let dias = t.div_euclid(86_400);
    let seg = t.rem_euclid(86_400);
    let (a, m, d) = civil(dias);
    format!("{a:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", seg / 3600, (seg % 3600) / 60, seg % 60)
}

/// Dias desde 1970-01-01 -> (ano, mês, dia) (algoritmo de Howard Hinnant).
pub fn civil(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn data_civil() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_786), (2026, 11, 29));
        // 2026-11-29 10:00:00 UTC = 07:00 em Brasília
        assert_eq!(hora_local(1_795_946_400), "2026-11-29 07:00:00");
    }
}
