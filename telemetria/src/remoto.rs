//! Acesso remoto do PC (09/12/2026, pedido do Rafael: "a telemetria deve saber informar esse tipo de coisa"): o
//! Moonlight do celular pediu pareamento ao Sunshine, o PIN não foi digitado e ninguém soube dizer por quê.
//!
//! Fonte `pc.remoto` (Linux): lê só as linhas NOVAS do `~/.config/sunshine/sunshine.log` (com `min_log_level = debug`
//! o Sunshine anota cada pedido: `DESTINATION :: /pair`, `phrase -- getservercert`...), conta os aparelhos pareados em
//! `sunshine_state.json` e confere se o Sunshine (47989) e o KRDP (3389) estão ouvindo.
//!
//! Privacidade: nunca guarda IP, nome do aparelho, certificado nem texto do log. Erro vira só um rótulo de até 6
//! palavras em minúsculas, sem dígitos ("failed_to_open_capture"); o pareamento vira pedido/ok/falhou.

use crate::coleta::{Fonte, Registro};
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::Duration;

const DISP: &str = "pc";
/// Moonlight desiste do PIN em cerca de 1 a 2 min; passou disto sem aparelho novo, o pareamento falhou.
pub const PAREAMENTO_MAX_S: i64 = 180;
/// Mais que isto de log novo numa coleta: lê só o fim (um laço de erro não trava o coletor).
const LER_MAX: u64 = 2 * 1024 * 1024;
/// Erros que o Sunshine escreve toda vez que abre e que não atrapalham (ele mesmo diz para ignorar).
const BENIGNOS: [&str; 3] = ["failed_to_gain_cap_sys_admin", "testing_for_available_encoders", "ignore_any_errors_mentioned"];

/// O que um trecho novo do log contou.
#[derive(Debug, Default, PartialEq)]
pub struct Trecho {
    /// pedidos de pareamento que começaram (`phrase -- getservercert`)
    pub pareamento_pedido: u32,
    /// o PIN chegou pelo painel (`/api/pin`)
    pub pin_digitado: u32,
    /// sessões de vídeo que começaram e terminaram
    pub conectou: u32,
    pub desconectou: u32,
    /// pedidos por destino conhecido (`launch`, `resume`, `cancel`, `unpair`, `pair`)
    pub pedidos: Vec<(String, u32)>,
    /// erros e avisos (rótulo seguro, quantas vezes)
    pub erros: Vec<(String, u32)>,
}

fn somar(v: &mut Vec<(String, u32)>, k: &str) {
    match v.iter_mut().find(|(x, _)| x == k) {
        Some(e) => e.1 += 1,
        None => v.push((k.to_string(), 1)),
    }
}

/// Mensagem de erro do Sunshine vira rótulo seguro: só letras, minúsculas, até 6 palavras, ligadas por "_".
pub fn rotulo(msg: &str) -> String {
    let palavras: Vec<String> = msg
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|p| p.len() >= 2)
        .take(6)
        .map(|p| p.to_ascii_lowercase())
        .collect();
    palavras.join("_")
}

/// Lê linhas do sunshine.log (formato `[data hora]: Nivel: texto`).
pub fn ler_log(texto: &str) -> Trecho {
    let mut t = Trecho::default();
    for linha in texto.lines() {
        let Some((_, resto)) = linha.split_once("]: ") else { continue };
        let Some((nivel, msg)) = resto.split_once(": ") else { continue };
        let msg = msg.trim();
        match nivel {
            "Debug" => {
                if let Some(dest) = msg.strip_prefix("DESTINATION :: ") {
                    let dest = dest.trim().trim_start_matches('/');
                    if dest == "api/pin" {
                        t.pin_digitado += 1;
                    } else if matches!(dest, "pair" | "unpair" | "launch" | "resume" | "cancel") {
                        somar(&mut t.pedidos, dest);
                    }
                } else if msg == "phrase -- getservercert" {
                    t.pareamento_pedido += 1;
                }
            }
            "Info" => {
                if msg.starts_with("CLIENT CONNECTED") {
                    t.conectou += 1;
                } else if msg.starts_with("CLIENT DISCONNECTED") {
                    t.desconectou += 1;
                }
            }
            "Error" | "Fatal" | "Warning" => {
                let r = rotulo(msg);
                if !r.is_empty() && !BENIGNOS.iter().any(|b| r.starts_with(b)) {
                    somar(&mut t.erros, &format!("{}_{r}", if nivel == "Warning" { "aviso" } else { "erro" }));
                }
            }
            _ => {}
        }
    }
    t
}

/// Quantos aparelhos o Sunshine tem pareados (`root.named_devices` do sunshine_state.json).
pub fn pareados(json: &str) -> Option<usize> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let r = v.get("root").unwrap_or(&v);
    Some(r.get("named_devices").and_then(|d| d.as_array()).map(|a| a.len()).unwrap_or(0))
}

/// Portas em LISTEN numa tabela /proc/net/tcp ou tcp6.
pub fn portas_ouvindo(tabela: &str) -> Vec<u16> {
    tabela
        .lines()
        .skip(1)
        .filter_map(|l| {
            let c: Vec<&str> = l.split_whitespace().collect();
            if c.len() > 3 && c[3] == "0A" {
                u16::from_str_radix(c[1].rsplit(':').next()?, 16).ok()
            } else {
                None
            }
        })
        .collect()
}

/// Situação do pareamento entre uma coleta e outra (a parte que decide; testada sem arquivo).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Pareamento {
    pub desde: Option<i64>,
    pub pin_digitado: bool,
}

/// Junta o trecho novo e a contagem de pareados e diz o resultado: Some("ok") ou Some("falhou"), com o motivo.
pub fn decidir(p: &mut Pareamento, t: &Trecho, antes: Option<usize>, agora_n: Option<usize>, agora: i64)
    -> Option<(&'static str, &'static str)> {
    if t.pareamento_pedido > 0 && p.desde.is_none() {
        p.desde = Some(agora);
        p.pin_digitado = false;
    }
    if t.pin_digitado > 0 {
        p.pin_digitado = true;
    }
    let desde = p.desde?;
    if let (Some(a), Some(n)) = (antes, agora_n) {
        if n > a {
            *p = Pareamento::default();
            return Some(("ok", "aparelho_novo_pareado"));
        }
    }
    if agora - desde > PAREAMENTO_MAX_S {
        let motivo = if p.pin_digitado { "pin_errado_ou_moonlight_desistiu" } else { "pin_nao_digitado_no_pc" };
        *p = Pareamento::default();
        return Some(("falhou", motivo));
    }
    None
}

pub struct Remoto {
    pasta: PathBuf,
    pos: Option<u64>,
    pareados: Option<usize>,
    par: Pareamento,
}

impl Default for Remoto {
    fn default() -> Self {
        let casa = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        Remoto { pasta: casa.join(".config/sunshine"), pos: None, pareados: None, par: Pareamento::default() }
    }
}

impl Remoto {
    /// Lê o que o log ganhou desde a última vez. Na 1ª vez só marca o fim (não conta o passado).
    fn novo_do_log(&mut self) -> String {
        let Ok(mut f) = std::fs::File::open(self.pasta.join("sunshine.log")) else { return String::new() };
        let tam = f.metadata().map(|m| m.len()).unwrap_or(0);
        let Some(pos) = self.pos else {
            self.pos = Some(tam);
            return String::new();
        };
        // o Sunshine começa um log novo a cada vez que abre (o velho vira sunshine.log.1)
        let ini = if tam < pos { 0 } else { pos };
        let ini = ini.max(tam.saturating_sub(LER_MAX));
        let mut buf = Vec::new();
        if f.seek(SeekFrom::Start(ini)).is_ok() {
            let _ = f.take(tam - ini).read_to_end(&mut buf);
        }
        self.pos = Some(tam);
        String::from_utf8_lossy(&buf).into_owned()
    }
}

fn valor(chave: &str, v: f64) -> Registro {
    Registro::Valor { disp: DISP.into(), chave: chave.into(), valor: v }
}

fn evento(acao: &str, extra: serde_json::Value) -> Registro {
    let mut d = serde_json::json!({ "acao": acao });
    if let (Some(m), serde_json::Value::Object(e)) = (d.as_object_mut(), extra) {
        m.extend(e);
    }
    Registro::Evento { disp: DISP.into(), tipo: "remoto".into(), detalhe: d }
}

impl Fonte for Remoto {
    fn nome(&self) -> &str {
        "pc.remoto"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(30)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let agora = crate::coleta::agora_s();
        let texto = self.novo_do_log();
        let t = ler_log(&texto);
        let n = std::fs::read_to_string(self.pasta.join("sunshine_state.json")).ok().and_then(|j| pareados(&j));
        if let Some(n) = n {
            saida.push(valor("remoto.sunshine_pareados", n as f64));
        }
        let mut portas = Vec::new();
        for arq in ["/proc/net/tcp", "/proc/net/tcp6"] {
            if let Ok(tab) = std::fs::read_to_string(arq) {
                portas.extend(portas_ouvindo(&tab));
            }
        }
        saida.push(valor("remoto.sunshine_ouvindo", if portas.contains(&47989) { 1.0 } else { 0.0 }));
        saida.push(valor("remoto.krdp_ouvindo", if portas.contains(&3389) { 1.0 } else { 0.0 }));
        if t.pareamento_pedido > 0 {
            saida.push(evento("pareamento_pedido", serde_json::json!({})));
        }
        if let Some((res, motivo)) = decidir(&mut self.par, &t, self.pareados, n, agora) {
            saida.push(evento("pareamento", serde_json::json!({ "resultado": res, "motivo": motivo })));
        }
        if n.is_some() {
            self.pareados = n;
        }
        for _ in 0..t.conectou.min(20) {
            saida.push(evento("conectou", serde_json::json!({})));
        }
        for (dest, q) in &t.pedidos {
            saida.push(valor(&format!("remoto.pedido_{dest}"), *q as f64));
        }
        for (r, q) in t.erros.iter().take(10) {
            let motivo: String = r.chars().take(70).collect();
            saida.push(evento("erro", serde_json::json!({ "motivo": motivo, "n": q })));
        }
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const LOG: &str = "[2026-12-09 08:16:44.331]: Error: Failed to gain CAP_SYS_ADMIN\n\
[2026-12-09 08:16:55.712]: Debug: TUNNEL :: NONE\n\
[2026-12-09 08:16:55.712]: Debug: DESTINATION :: /serverinfo\n\
[2026-12-09 08:17:01.000]: Debug: DESTINATION :: /pair\n\
[2026-12-09 08:17:01.000]: Debug: devicename -- Galaxy do Fulano\n\
[2026-12-09 08:17:01.000]: Debug: phrase -- getservercert\n\
[2026-12-09 08:17:30.000]: Warning: Couldn't open 10.0.0.5:47998 [port 47998]\n\
[2026-12-09 08:17:31.000]: Error: Failed to open capture 3\n\
[2026-12-09 08:17:32.000]: Error: Failed to open capture 4\n\
[2026-12-09 08:18:00.000]: Info: CLIENT CONNECTED\n\
[2026-12-09 08:19:00.000]: Info: CLIENT DISCONNECTED\n\
linha quebrada sem formato\n";

    #[test]
    fn log_conta_pedidos_erros_e_sessoes_sem_ip_nem_nome() {
        let t = ler_log(LOG);
        assert_eq!(t.pareamento_pedido, 1);
        assert_eq!(t.pedidos, vec![("pair".to_string(), 1)]);
        assert_eq!((t.conectou, t.desconectou), (1, 1));
        assert_eq!(t.erros, vec![("aviso_couldn_open_port".to_string(), 1), ("erro_failed_to_open_capture".to_string(), 2)]);
        let tudo = format!("{t:?}");
        assert!(!tudo.contains("10.0") && !tudo.contains("Fulano") && !tudo.contains("cap_sys_admin"));
    }

    #[test]
    fn pin_pelo_painel_e_contado() {
        let t = ler_log("[x]: Debug: DESTINATION :: /api/pin\n");
        assert_eq!(t.pin_digitado, 1);
    }

    #[test]
    fn pareamento_sem_pin_falha_depois_do_prazo_e_com_aparelho_novo_da_ok() {
        let pedido = Trecho { pareamento_pedido: 1, ..Default::default() };
        let nada = Trecho::default();
        let mut p = Pareamento::default();
        assert_eq!(decidir(&mut p, &pedido, Some(1), Some(1), 1000), None);
        assert_eq!(decidir(&mut p, &nada, Some(1), Some(1), 1100), None);
        assert_eq!(decidir(&mut p, &nada, Some(1), Some(1), 1000 + PAREAMENTO_MAX_S + 1), Some(("falhou", "pin_nao_digitado_no_pc")));
        assert_eq!(p, Pareamento::default());
        // de novo, agora com o PIN digitado e o aparelho novo aparecendo
        assert_eq!(decidir(&mut p, &pedido, Some(1), Some(1), 2000), None);
        let pin = Trecho { pin_digitado: 1, ..Default::default() };
        assert_eq!(decidir(&mut p, &pin, Some(1), Some(2), 2030), Some(("ok", "aparelho_novo_pareado")));
        // PIN digitado mas sem aparelho novo: PIN errado (ou o Moonlight desistiu)
        decidir(&mut p, &pedido, Some(2), Some(2), 3000);
        decidir(&mut p, &pin, Some(2), Some(2), 3010);
        assert_eq!(decidir(&mut p, &nada, Some(2), Some(2), 3000 + PAREAMENTO_MAX_S + 1),
                   Some(("falhou", "pin_errado_ou_moonlight_desistiu")));
    }

    #[test]
    fn pareados_e_portas() {
        assert_eq!(pareados(r#"{"root":{"uniqueid":"x","named_devices":[{"name":"a"},{"name":"b"}]}}"#), Some(2));
        assert_eq!(pareados(r#"{"root":{"uniqueid":"x"}}"#), Some(0));
        assert_eq!(pareados("lixo"), None);
        let tab = "  sl  local_address rem_address   st\n   0: 00000000:BB75 00000000:0000 0A 0\n   1: 0100007F:0D3D 0100007F:1234 01 0\n";
        assert_eq!(portas_ouvindo(tab), vec![47989]);
    }

    #[test]
    fn eventos_passam_pela_trava_de_privacidade() {
        let e = evento("pareamento", serde_json::json!({"resultado": "falhou", "motivo": "pin_nao_digitado_no_pc"}));
        if let Registro::Evento { detalhe, .. } = e {
            assert!(crate::privacidade::detalhe_seguro(&detalhe));
            assert_eq!(detalhe["acao"], "pareamento");
        } else {
            panic!("não virou evento");
        }
    }
}
