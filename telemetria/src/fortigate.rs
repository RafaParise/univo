//! FortiGate 60D e a rede da bancada (pedido do Rafael, 29/11/2026: "DMZ no fortinet ... de ponta a ponta").
//!
//! Quem conversa com o FortiGate é o `scripts/telemetria.py` do univo-sync (API de monitoramento do FortiOS 5.4, senha
//! do admin só no `.env` de lá, tarefa Telemetria-Bancada a cada 5 min). Este coletor NÃO guarda senha nem abre
//! sessão no FortiGate: só lê as linhas novas de `univo-sync\data\telemetria\AAAA-MM-DD.jsonl` e as transforma em
//! métricas do dispositivo `fgt` (CPU, memória, sessões, cada porta: dmz, wan1, internal..., com link, velocidade,
//! tráfego e erros; endereços entregues pelo DHCP) e em `rede.ping.*` do PC (FortiGate, A12 na DMZ, roteador, DNS).
//!
//! O 60D não tem sensor de temperatura nem de energia na API [Certo, conferido em 29/11]; o consumo médio do
//! datasheet (11,7 W) fica no documento, não vira métrica inventada.

use crate::coleta::{Fonte, Registro, civil};
use serde_json::Value;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::Duration;

const DISP: &str = "fgt";
/// Só o fim do arquivo do dia é lido (o arquivo cresce ~1 MB por dia).
const FIM_LIDO: u64 = 256 * 1024;

fn pasta() -> PathBuf {
    std::env::var_os("UNIVO_SYNC_TEL")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            // 30/11/2026: o PC tambem roda Linux; la os projetos ficam em ~/Projetos
            if cfg!(windows) {
                PathBuf::from(r"C:\Projetos\univo-sync\data\telemetria")
            } else {
                std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join("Projetos/univo-sync/data/telemetria")
            }
        })
}

/// "2026-11-29T08:19:18" (hora de Brasília) -> segundos desde 1970 em UTC.
pub fn segundos(t: &str) -> Option<i64> {
    let (data, hora) = t.split_once('T')?;
    let mut d = data.split('-').map(|x| x.parse::<i64>().ok());
    let (a, m, dia) = (d.next()??, d.next()??, d.next()??);
    let mut h = hora.split(':').map(|x| x.get(..2).unwrap_or(x).parse::<i64>().ok());
    let (hh, mm, ss) = (h.next()??, h.next()??, h.next().flatten().unwrap_or(0));
    // dias desde 1970 (inverso de `civil`)
    let (y, mes) = if m <= 2 { (a - 1, m + 9) } else { (a, m - 3) };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * mes + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let dias = era * 146_097 + doe - 719_468;
    Some(dias * 86_400 + hh * 3600 + mm * 60 + ss + 3 * 3600)
}

fn arquivo_do_dia(ts_utc: i64) -> String {
    let (a, m, d) = civil((ts_utc - 3 * 3600).div_euclid(86_400));
    format!("{a:04}-{m:02}-{d:02}.jsonl")
}

fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

/// Nome de porta/alvo vira pedaço de chave `[a-z0-9_]` (até 20).
fn nome_chave(s: &str) -> Option<String> {
    nome_chave_n(s, 20)
}

/// Igual a `nome_chave`, com outro limite (o `action` do syslog chega a 23: "interface-stat-change").
fn nome_chave_n(s: &str, max: usize) -> Option<String> {
    let k: String = s
        .chars()
        .map(|c| c.to_ascii_lowercase())
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(max)
        .collect();
    (!k.is_empty() && k.chars().any(|c| c.is_ascii_alphanumeric())).then_some(k)
}

#[derive(Default)]
pub struct FortiGate {
    /// `t` da última linha já processada de cada fonte (segundos UTC; várias fontes saem com o mesmo `t`)
    ultimo: std::collections::HashMap<String, i64>,
    /// bytes e erros por porta da amostra anterior, para tráfego por segundo
    anterior: Option<(i64, std::collections::HashMap<String, (f64, f64, f64)>)>,
    /// link de cada porta, para o evento de mudança (ex.: DMZ caiu)
    links: std::collections::HashMap<String, bool>,
    /// leitura agregada do syslog (arquivo do `syslog_eventos.py`)
    syslog: Syslog,
}

impl FortiGate {
    fn v(saida: &mut Vec<Registro>, disp: &str, chave: String, valor: Option<f64>) {
        if let Some(x) = valor.filter(|x| x.is_finite()) {
            saida.push(Registro::Valor { disp: disp.into(), chave, valor: x });
        }
    }

    /// Processa as linhas (JSON) em ordem; só as com `t` depois da última já vista.
    pub fn processar(&mut self, linhas: &[&str], saida: &mut Vec<Registro>) {
        for l in linhas {
            let Ok(d) = serde_json::from_str::<Value>(l) else { continue };
            let Some(t) = d.get("t").and_then(Value::as_str).and_then(segundos) else { continue };
            let fonte = d.get("fonte").and_then(Value::as_str).unwrap_or("").to_string();
            if self.ultimo.get(&fonte).is_some_and(|&u| t <= u) {
                continue;
            }
            match Some(fonte.as_str()) {
                Some("fortigate") => self.amostra_fortigate(&d, t, saida),
                Some("rede") => {
                    if let Some(p) = d.get("pings").and_then(Value::as_object) {
                        for (alvo, r) in p {
                            let Some(k) = nome_chave(alvo) else { continue };
                            Self::v(saida, "pc", format!("rede.ping.{k}.perda_pct"), r.get("perda_pct").and_then(num));
                            Self::v(saida, "pc", format!("rede.ping.{k}.ms"), r.get("media_ms").and_then(num));
                        }
                    }
                }
                Some("dmz_conserto") => {
                    let feito: String = d.get("feito").and_then(Value::as_str).unwrap_or("").chars().take(60).collect();
                    if !feito.contains('@') && !feito.contains("://") {
                        saida.push(Registro::Evento {
                            disp: DISP.into(),
                            tipo: "dmz_conserto".into(),
                            detalhe: serde_json::json!({ "feito": feito }),
                        });
                    }
                }
                _ => {}
            }
            self.ultimo.insert(fonte, t);
        }
    }

    fn amostra_fortigate(&mut self, d: &Value, t: i64, saida: &mut Vec<Registro>) {
        if d.get("erro").is_some() {
            Self::v(saida, DISP, "api.erro".into(), Some(1.0));
            return;
        }
        Self::v(saida, DISP, "api.erro".into(), Some(0.0));
        if let Some(r) = d.get("recursos") {
            Self::v(saida, DISP, "cpu.total_pct".into(), r.get("cpu.average").and_then(num));
            Self::v(saida, DISP, "ram.uso_pct".into(), r.get("mem.usage").and_then(num));
            Self::v(saida, DISP, "sessoes.total".into(), r.get("session.total").and_then(num));
            Self::v(saida, DISP, "sessoes.novas".into(), r.get("session.new").and_then(num));
        }
        let mut agora = std::collections::HashMap::new();
        if let Some(ifs) = d.get("interfaces").and_then(Value::as_object) {
            for (nome, i) in ifs {
                let Some(k) = nome_chave(nome) else { continue };
                let link = i.get("link").and_then(Value::as_bool).unwrap_or(false);
                Self::v(saida, DISP, format!("if.{k}.link"), Some(if link { 1.0 } else { 0.0 }));
                if link {
                    Self::v(saida, DISP, format!("if.{k}.mbps"), i.get("speed").and_then(num));
                }
                if let Some(&antes) = self.links.get(&k) {
                    if antes != link {
                        saida.push(Registro::Evento {
                            disp: DISP.into(),
                            tipo: "porta_mudou".into(),
                            detalhe: serde_json::json!({"porta": k, "link": link,
                                "mbps": i.get("speed").and_then(num)}),
                        });
                    }
                }
                self.links.insert(k.clone(), link);
                let rx = i.get("rx_bytes").and_then(num).unwrap_or(0.0);
                let tx = i.get("tx_bytes").and_then(num).unwrap_or(0.0);
                let er = i.get("rx_errors").and_then(num).unwrap_or(0.0) + i.get("tx_errors").and_then(num).unwrap_or(0.0);
                agora.insert(k, (rx, tx, er));
            }
        }
        if let Some((t0, antes)) = &self.anterior {
            let dt = (t - t0) as f64;
            // só entre amostras próximas (até 20 min); contador que voltou = FortiGate reiniciou, sem amostra
            if dt > 0.0 && dt <= 1200.0 {
                for (k, &(rx, tx, er)) in &agora {
                    let Some(&(rx0, tx0, er0)) = antes.get(k) else { continue };
                    if rx >= rx0 && tx >= tx0 && (rx > 0.0 || tx > 0.0) {
                        Self::v(saida, DISP, format!("if.{k}.rx_kbs"), Some((rx - rx0) / dt / 1024.0));
                        Self::v(saida, DISP, format!("if.{k}.tx_kbs"), Some((tx - tx0) / dt / 1024.0));
                    }
                    if er > er0 {
                        Self::v(saida, DISP, format!("if.{k}.erros"), Some(er - er0));
                    }
                }
            }
        }
        self.anterior = Some((t, agora));
        if let Some(dh) = d.pointer("/dhcp/enderecos_entregues").and_then(Value::as_object) {
            for (porta, n) in dh {
                if let Some(k) = nome_chave(porta) {
                    Self::v(saida, DISP, format!("dhcp.{k}.enderecos"), num(n));
                }
            }
        }
    }
}

impl Fonte for FortiGate {
    fn nome(&self) -> &str {
        "fortigate"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(60)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        // syslog primeiro: independe do JSONL da API (que pode ainda não existir hoje)
        let hoje = arquivo_do_dia(crate::coleta::agora_s());
        self.syslog.ler(&pasta(), &format!("fortigate-eventos-{hoje}"), saida);
        let caminho = pasta().join(&hoje);
        let Ok(mut f) = std::fs::File::open(&caminho) else {
            return Ok(()); // a tarefa do univo-sync ainda não escreveu hoje: nada a fazer
        };
        let tam = f.metadata().map(|m| m.len()).unwrap_or(0);
        let ini = tam.saturating_sub(FIM_LIDO);
        f.seek(SeekFrom::Start(ini)).map_err(|e| e.to_string())?;
        let mut txt = String::new();
        f.take(FIM_LIDO).read_to_string(&mut txt).map_err(|e| e.to_string())?;
        let mut linhas: Vec<&str> = txt.lines().collect();
        if ini > 0 && !linhas.is_empty() {
            linhas.remove(0); // a primeira pode estar cortada no meio
        }
        // 1ª leitura (coletor recém-ligado): só os 2 últimos ciclos (~10 linhas), senão o histórico do dia entraria
        // gravado no minuto de agora
        if self.ultimo.is_empty() && linhas.len() > 10 {
            linhas.drain(..linhas.len() - 10);
        }
        self.processar(&linhas, saida);
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Syslog do FortiGate, lido AGREGADO (pedido do Rafael, 01/12/2026: telemetria de ponta a ponta).
//
// Quem recebe o syslog (UDP 514 -> 5514 no Linux) é o `scripts/syslog_eventos.py` do univo-sync (serviço systemd
// --user syslog-fortigate); ele grava `data/telemetria/fortigate-eventos-AAAA-MM-DD.jsonl`, um objeto por linha com
// os campos do FortiOS (type, subtype, level, action, status, logid, logdesc, msg...). Este leitor guarda a posição
// lida no arquivo, lê só as linhas novas (no máximo `SYSLOG_MAX` por ciclo) e transforma cada minuto em:
//   - contagens (`Valor`, valor = quantas no ciclo de 60 s): syslog.total.n, syslog.<type>.<subtype>.n,
//     syslog.<type>.<subtype>.<action>.n, syslog.nivel.<level>.n;
//   - perf-stats do próprio FortiGate (a cada ~2 min, mais fino que a API de 5 min): perf.cpu_pct, perf.ram_pct,
//     perf.sessoes, perf.sessoes_novas_s;
//   - top 5 de `service` e de `app` (nome de protocolo/aplicação; só existem no log de tráfego/UTM);
//   - eventos: syslog_porta (link subiu/caiu), syslog_vpn (túnel subiu/caiu), syslog_login_falho (só a via:
//     https/ssh/console), syslog_reinicio.
// PRIVACIDADE: NUNCA sai daqui ip, mac, hostname, url, user, ui inteiro, msg, srcip/dstip, devname nem devid. Do texto
// livre (`msg`) só se tiram NÚMEROS (perf-stats) e o nome da porta (já passado por `nome_chave`).
// Uma linha pode trazer `"n": <contagem>` (formato pronto para um receptor que agregue o tráfego na memória e grave
// uma linha por combinação e minuto, sem a linha crua: docs/FORTIGATE-E-SERVIDOR.md, item 3b).
// ---------------------------------------------------------------------------------------------------------------

/// Máximo lido do syslog por ciclo (60 s). Atrasado além disso, pula para o fim e conta o que pulou.
const SYSLOG_MAX: u64 = 512 * 1024;
/// Teto de chaves de contagem por ciclo (o texto vem de fora: não deixa explodir o banco).
const SYSLOG_CHAVES: usize = 60;

#[derive(Default)]
pub struct Syslog {
    /// (nome do arquivo, bytes já lidos). None = ainda não começou (começa do FIM: histórico não entra no minuto atual)
    pos: Option<(String, u64)>,
    /// contagens do ciclo (chave -> quantas), servicos e apps para o top 5
    contagem: std::collections::HashMap<String, f64>,
    servicos: std::collections::HashMap<String, f64>,
    apps: std::collections::HashMap<String, f64>,
}

fn campo<'a>(d: &'a Value, k: &str) -> &'a str {
    d.get(k).and_then(Value::as_str).unwrap_or("")
}

/// Nome de serviço/aplicação (HTTPS, DNS, Facebook, YouTube_Video.Play...) aceitável: só [A-Za-z0-9._+-], até 32,
/// com pelo menos uma letra e sem cara de endereço (IP, MAC, IPv6 e "udp/53" ficam de fora).
pub fn nome_servico(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() || s.len() > 32 || s.contains('@') || s.contains(':') || s.contains('/') {
        return None;
    }
    if !s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+')) {
        return None;
    }
    if !s.chars().any(|c| c.is_ascii_alphabetic()) || s.chars().filter(|c| c.is_ascii_digit()).count() >= 6 {
        return None;
    }
    // nome de domínio (tem ponto e termina num sufixo só de letras de 2+ como ".com", ".br") não é aplicação
    if let Some((_, fim)) = s.rsplit_once('.') {
        let f = fim.to_ascii_lowercase();
        if matches!(f.as_str(), "com" | "br" | "net" | "org" | "io" | "gov" | "edu" | "local" | "lan") {
            return None;
        }
    }
    Some(s.to_string())
}

/// O número logo depois de `rotulo` em `msg` ("average CPU: 0, memory:  16" -> rotulo "memory:" -> 16).
fn numero_depois(msg: &str, rotulo: &str) -> Option<f64> {
    let i = msg.find(rotulo)? + rotulo.len();
    let n: String = msg[i..].trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    n.parse().ok()
}

impl Syslog {
    fn somar(&mut self, chave: String, n: f64) {
        if self.contagem.contains_key(&chave) || self.contagem.len() < SYSLOG_CHAVES {
            *self.contagem.entry(chave).or_default() += n;
        } else {
            *self.contagem.entry("syslog.outros.n".into()).or_default() += n;
        }
    }

    /// Uma linha (JSON) do arquivo de eventos; eventos especiais saem já em `saida`, contagens ficam até `fechar`.
    pub fn linha(&mut self, l: &str, saida: &mut Vec<Registro>) {
        let Ok(d) = serde_json::from_str::<Value>(l) else { return };
        if !d.is_object() {
            return;
        }
        let n = d.get("n").and_then(Value::as_f64).filter(|x| x.is_finite() && *x >= 1.0 && *x <= 1e7).unwrap_or(1.0);
        let tipo = nome_chave(campo(&d, "type")).unwrap_or_else(|| "sem_tipo".into());
        let sub = nome_chave(campo(&d, "subtype")).unwrap_or_else(|| "sem_subtipo".into());
        let acao_bruta = campo(&d, "action");
        *self.contagem.entry("syslog.total.n".into()).or_default() += n;
        self.somar(format!("syslog.{tipo}.{sub}.n"), n);
        if let Some(a) = nome_chave_n(acao_bruta, 28) {
            self.somar(format!("syslog.{tipo}.{sub}.{a}.n"), n);
        }
        if let Some(nv) = nome_chave(campo(&d, "level")) {
            self.somar(format!("syslog.nivel.{nv}.n"), n);
        }
        for (k, mapa) in [("service", &mut self.servicos), ("app", &mut self.apps)] {
            if let Some(s) = nome_servico(campo(&d, k)) {
                if mapa.contains_key(&s) || mapa.len() < 200 {
                    *mapa.entry(s).or_default() += n;
                }
            }
        }

        let status = campo(&d, "status").to_ascii_lowercase();
        let desc = campo(&d, "logdesc").to_ascii_lowercase();
        let msg = campo(&d, "msg");
        let acao = acao_bruta.to_ascii_lowercase();
        let ev = |tipo: &str, detalhe: Value| Registro::Evento { disp: DISP.into(), tipo: tipo.into(), detalhe };

        // perf-stats: "Performance statistics: average CPU: 0, memory:  16, concurrent sessions:  56, setup-rate: 0"
        if acao == "perf-stats" {
            for (rotulo, chave) in [("CPU:", "perf.cpu_pct"), ("memory:", "perf.ram_pct"),
                                    ("sessions:", "perf.sessoes"), ("setup-rate:", "perf.sessoes_novas_s")] {
                FortiGate::v(saida, DISP, chave.into(), numero_depois(msg, rotulo));
            }
        }
        // porta: "Link monitor: Interface dmz was turned up" (status UP/DOWN) [Certo: visto no arquivo de 01/12]
        if acao == "interface-stat-change" || desc == "interface status changed" {
            let link = match status.as_str() {
                "up" => Some(true),
                "down" => Some(false),
                _ if msg.contains("turned up") => Some(true),
                _ if msg.contains("turned down") => Some(false),
                _ => None,
            };
            let porta = msg
                .split_once("Interface ")
                .and_then(|(_, r)| r.split_whitespace().next())
                .or(Some(campo(&d, "interface")))
                .and_then(nome_chave);
            if let Some(link) = link {
                saida.push(ev("syslog_porta", serde_json::json!({"porta": porta, "link": link})));
            }
        }
        // VPN: action tunnel-up/tunnel-down/phase2-up/phase2-down [Provável: nomes do FortiOS 5.4; sem túnel hoje]
        if sub == "vpn" && (acao.ends_with("-up") || acao.ends_with("-down")) {
            if let Some(a) = nome_chave(&acao) {
                saida.push(ev("syslog_vpn", serde_json::json!({"acao": a, "subiu": acao.ends_with("-up")})));
            }
        }
        // falha de login de administrador (logdesc "Admin login failed", logid 0100032002) [Provável]
        if acao == "login" && (status == "failed" || desc.contains("login failed")) {
            // "ui" = "https(10.0.20.100)": só a palavra antes do parêntese, nunca o endereço
            let via: String = campo(&d, "ui")
                .split('(')
                .next()
                .unwrap_or("")
                .chars()
                .filter(|c| c.is_ascii_alphabetic())
                .take(10)
                .collect::<String>()
                .to_ascii_lowercase();
            let via = if via.is_empty() { "desconhecida".to_string() } else { via };
            saida.push(ev("syslog_login_falho", serde_json::json!({"via": via})));
        }
        // reinício/desligamento do FortiGate [Palpite quanto ao texto exato: "Device rebooted", "System restart"...]
        if sub == "system" && ["reboot", "restart", "shutdown", "power off"].iter().any(|p| desc.contains(p)) {
            let texto: String = desc.chars().filter(|c| c.is_ascii_lowercase() || *c == ' ').take(40).collect();
            saida.push(ev("syslog_reinicio", serde_json::json!({"desc": texto.trim()})));
        }
    }

    /// Fecha o ciclo: contagens viram `Valor`, top 5 viram eventos, e a memória esvazia.
    pub fn fechar(&mut self, saida: &mut Vec<Registro>) {
        self.contagem.entry("syslog.total.n".into()).or_default();
        for (chave, n) in self.contagem.drain() {
            FortiGate::v(saida, DISP, chave, Some(n));
        }
        for (tipo, mapa) in [("syslog_top_servico", &mut self.servicos), ("syslog_top_app", &mut self.apps)] {
            if mapa.is_empty() {
                continue;
            }
            let mut v: Vec<(String, f64)> = mapa.drain().collect();
            v.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            let mut det = serde_json::Map::new();
            for (i, (nome, n)) in v.into_iter().take(5).enumerate() {
                det.insert(format!("nome{}", i + 1), Value::from(nome));
                det.insert(format!("n{}", i + 1), Value::from(n));
            }
            saida.push(Registro::Evento { disp: DISP.into(), tipo: tipo.into(), detalhe: Value::Object(det) });
        }
    }

    /// Lê as linhas novas de `pasta/<nome>.jsonl` (e o resto do arquivo do dia anterior, na virada) e fecha o ciclo.
    /// Nunca escreve nem apaga nada; erro de leitura = ciclo sem dado.
    pub fn ler(&mut self, pasta: &std::path::Path, nome: &str, saida: &mut Vec<Registro>) {
        let arquivo = format!("{nome}.jsonl");
        let caminho = pasta.join(&arquivo);
        let Some((atual, desl)) = self.pos.clone() else {
            // 1ª vez: começa do fim (o histórico do dia não pode entrar gravado no minuto de agora)
            let tam = std::fs::metadata(&caminho).map(|m| m.len()).unwrap_or(0);
            self.pos = Some((arquivo, tam));
            return;
        };
        let mut pulados = 0u64;
        let mut desl = desl;
        if atual != arquivo {
            // virada do dia: termina o arquivo de ontem e começa o de hoje do zero
            let (_, p) = self.ler_de(&pasta.join(&atual), desl, saida);
            pulados += p;
            desl = 0;
        }
        let (novo, p) = self.ler_de(&caminho, desl, saida);
        pulados += p;
        self.pos = Some((arquivo, novo));
        if pulados > 0 {
            FortiGate::v(saida, DISP, "syslog.pulados_kb".into(), Some(pulados as f64 / 1024.0));
        }
        self.fechar(saida);
    }

    /// Lê de `desl` até a última quebra de linha (até SYSLOG_MAX); devolve (novo deslocamento, bytes pulados).
    fn ler_de(&mut self, caminho: &std::path::Path, desl: u64, saida: &mut Vec<Registro>) -> (u64, u64) {
        let Ok(mut f) = std::fs::File::open(caminho) else { return (desl, 0) };
        let tam = f.metadata().map(|m| m.len()).unwrap_or(0);
        // arquivo menor que a posição = foi trocado: recomeça do início
        let mut ini = if tam < desl { 0 } else { desl };
        let mut pulados = 0;
        let mut cortar_primeira = false;
        if tam - ini > SYSLOG_MAX {
            pulados = tam - SYSLOG_MAX - ini;
            ini = tam - SYSLOG_MAX;
            cortar_primeira = true;
        }
        if f.seek(SeekFrom::Start(ini)).is_err() {
            return (desl, 0);
        }
        let mut buf = Vec::new();
        if f.take(SYSLOG_MAX).read_to_end(&mut buf).is_err() {
            return (desl, 0);
        }
        // só linhas completas; a última, sem "\n", fica para o próximo ciclo
        let Some(fim) = buf.iter().rposition(|&b| b == b'\n') else { return (ini, pulados) };
        let txt = String::from_utf8_lossy(&buf[..fim]);
        let mut linhas = txt.split('\n');
        if cortar_primeira {
            linhas.next();
        }
        for l in linhas {
            self.linha(l, saida);
        }
        (ini + fim as u64 + 1, pulados)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn hora_de_brasilia_para_utc() {
        // 1970-01-01T00:00:00 em Brasília = 03:00 UTC
        assert_eq!(segundos("1970-01-01T00:00:00"), Some(3 * 3600));
        let s = segundos("2026-11-29T08:19:18").unwrap();
        assert_eq!(arquivo_do_dia(s), "2026-11-29.jsonl");
        assert_eq!(segundos("lixo"), None);
    }

    const A1: &str = r#"{"t":"2026-11-29T08:00:00","fonte":"fortigate","recursos":{"cpu.average":2,"mem.usage":16,"session.total":176,"session.new":1},"interfaces":{"dmz":{"link":true,"speed":100.0,"rx_bytes":1000,"tx_bytes":2000,"rx_errors":0,"tx_errors":0}},"dhcp":{"enderecos_entregues":{"dmz":1}}}"#;
    const A2: &str = r#"{"t":"2026-11-29T08:05:00","fonte":"fortigate","recursos":{"cpu.average":3,"mem.usage":16,"session.total":180,"session.new":2},"interfaces":{"dmz":{"link":false,"speed":0.0,"rx_bytes":308200,"tx_bytes":2000,"rx_errors":0,"tx_errors":1}},"dhcp":{"enderecos_entregues":{"dmz":0}}}"#;

    fn valor_de(out: &[Registro], k: &str) -> Option<f64> {
        out.iter().rev().find_map(|r| match r {
            Registro::Valor { chave, valor, .. } if chave == k => Some(*valor),
            _ => None,
        })
    }

    #[test]
    fn duas_amostras_dao_trafego_e_evento_da_dmz() {
        let mut f = FortiGate::default();
        let mut out = Vec::new();
        f.processar(&[A1, A2], &mut out);
        assert_eq!(valor_de(&out, "cpu.total_pct"), Some(3.0));
        assert_eq!(valor_de(&out, "if.dmz.rx_kbs"), Some(1.0)); // 307200 bytes / 300 s / 1024
        assert_eq!(valor_de(&out, "if.dmz.erros"), Some(1.0));
        assert!(out.iter().any(|r| matches!(r, Registro::Evento { tipo, .. } if tipo == "porta_mudou")));
        // repetir as mesmas linhas não duplica nada
        out.clear();
        f.processar(&[A1, A2], &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn pings_e_conserto() {
        let mut f = FortiGate::default();
        let mut out = Vec::new();
        let l1 = r#"{"t":"2026-11-29T08:00:00","fonte":"rede","pings":{"a12_dmz":{"perda_pct":100,"media_ms":null}}}"#;
        let l2 = r#"{"t":"2026-11-29T08:00:07","fonte":"dmz_conserto","feito":"religar_dmz: codigo 1"}"#;
        f.processar(&[l1, l2], &mut out);
        assert_eq!(valor_de(&out, "rede.ping.a12_dmz.perda_pct"), Some(100.0));
        assert!(out.iter().any(|r| matches!(r, Registro::Evento { tipo, .. } if tipo == "dmz_conserto")));
    }
}

#[cfg(test)]
mod testes_syslog {
    use super::*;
    use crate::privacidade::{chave_valida, detalhe_seguro};

    // linhas no formato real do fortigate-eventos-*.jsonl (endereços trocados por exemplos de documentação)
    const PERF: &str = r#"{"type":"event","subtype":"system","level":"notice","logid":"0100040704","logdesc":"System performance statistics","action":"perf-stats","msg":"Performance statistics: average CPU: 3, memory:  16, concurrent sessions:  56, setup-rate: 2"}"#;
    const LOGIN_OK: &str = r#"{"type":"event","subtype":"system","level":"information","action":"login","status":"success","ui":"https(192.0.2.10)","user":"admin","msg":"Administrator admin logged in successfully from https(192.0.2.10)"}"#;
    const LOGIN_FALHO: &str = r#"{"type":"event","subtype":"system","level":"alert","logdesc":"Admin login failed","action":"login","status":"failed","ui":"ssh(192.0.2.99)","user":"root","msg":"Administrator root login failed from ssh(192.0.2.99)"}"#;
    const DMZ_UP: &str = r#"{"type":"event","subtype":"system","level":"warning","logdesc":"Interface status changed","action":"interface-stat-change","status":"UP","msg":"Link monitor: Interface dmz was turned up"}"#;
    const VPN_CAIU: &str = r#"{"type":"event","subtype":"vpn","level":"notice","action":"tunnel-down","remip":"198.51.100.7","user":"x","vpntunnel":"casa"}"#;
    const TRAFEGO: &str = r#"{"type":"traffic","subtype":"forward","level":"notice","action":"deny","service":"HTTPS","app":"YouTube","srcip":"10.0.30.5","dstip":"203.0.113.1","hostname":"www.exemplo.com.br","n":7}"#;

    fn tudo(linhas: &[&str]) -> Vec<Registro> {
        let mut s = Syslog::default();
        let mut out = Vec::new();
        for l in linhas {
            s.linha(l, &mut out);
        }
        s.fechar(&mut out);
        out
    }

    fn valor(out: &[Registro], k: &str) -> Option<f64> {
        out.iter().find_map(|r| match r {
            Registro::Valor { chave, valor, .. } if chave == k => Some(*valor),
            _ => None,
        })
    }

    fn evento<'a>(out: &'a [Registro], t: &str) -> Option<&'a Value> {
        out.iter().find_map(|r| match r {
            Registro::Evento { tipo, detalhe, .. } if tipo == t => Some(detalhe),
            _ => None,
        })
    }

    #[test]
    fn contagens_por_tipo_subtipo_nivel_acao() {
        let out = tudo(&[PERF, LOGIN_OK, LOGIN_FALHO, TRAFEGO, "lixo", "[1,2]"]);
        assert_eq!(valor(&out, "syslog.total.n"), Some(10.0)); // 3 eventos + tráfego com n=7
        assert_eq!(valor(&out, "syslog.event.system.n"), Some(3.0));
        assert_eq!(valor(&out, "syslog.event.system.login.n"), Some(2.0));
        let out2 = tudo(&[DMZ_UP]);
        assert_eq!(valor(&out2, "syslog.event.system.interface_stat_change.n"), Some(1.0));
        assert_eq!(valor(&out, "syslog.traffic.forward.deny.n"), Some(7.0));
        assert_eq!(valor(&out, "syslog.nivel.alert.n"), Some(1.0));
        assert_eq!(valor(&out, "perf.cpu_pct"), Some(3.0));
        assert_eq!(valor(&out, "perf.ram_pct"), Some(16.0));
        assert_eq!(valor(&out, "perf.sessoes"), Some(56.0));
        assert_eq!(valor(&out, "perf.sessoes_novas_s"), Some(2.0));
        let top = evento(&out, "syslog_top_servico").unwrap();
        assert_eq!(top["nome1"], "HTTPS");
        assert_eq!(top["n1"], 7.0);
        assert_eq!(evento(&out, "syslog_top_app").unwrap()["nome1"], "YouTube");
    }

    #[test]
    fn eventos_especiais_sem_ip_nem_usuario() {
        let out = tudo(&[LOGIN_FALHO, DMZ_UP, VPN_CAIU, LOGIN_OK]);
        assert_eq!(evento(&out, "syslog_login_falho").unwrap(), &serde_json::json!({"via": "ssh"}));
        assert_eq!(evento(&out, "syslog_porta").unwrap(), &serde_json::json!({"porta": "dmz", "link": true}));
        assert_eq!(evento(&out, "syslog_vpn").unwrap(), &serde_json::json!({"acao": "tunnel_down", "subiu": false}));
        assert_eq!(out.iter().filter(|r| matches!(r, Registro::Evento { tipo, .. } if tipo == "syslog_login_falho")).count(), 1);
    }

    #[test]
    fn privacidade_nada_de_ip_usuario_host() {
        let out = tudo(&[PERF, LOGIN_OK, LOGIN_FALHO, DMZ_UP, VPN_CAIU, TRAFEGO]);
        let texto = format!("{out:?}");
        for proibido in ["192.0.2", "198.51", "203.0", "10.0.30", "admin", "root", "exemplo", "casa", "Administrator"] {
            assert!(!texto.contains(proibido), "vazou {proibido}: {texto}");
        }
        for r in &out {
            match r {
                Registro::Valor { chave, .. } => assert!(chave_valida(chave), "{chave}"),
                Registro::Evento { tipo, detalhe, .. } => assert!(chave_valida(tipo) && detalhe_seguro(detalhe)),
                _ => {}
            }
        }
    }

    #[test]
    fn nome_de_servico_recusa_endereco() {
        assert_eq!(nome_servico("HTTPS").as_deref(), Some("HTTPS"));
        assert_eq!(nome_servico("YouTube_Video.Play").as_deref(), Some("YouTube_Video.Play"));
        for ruim in ["10.0.30.5", "udp/53", "aa:bb:cc:dd:ee:ff", "fe80::1", "www.exemplo.com.br", "x@y", "", "12345678"] {
            assert_eq!(nome_servico(ruim), None, "{ruim}");
        }
    }

    #[test]
    fn chaves_limitadas() {
        let mut s = Syslog::default();
        let mut out = Vec::new();
        for i in 0..500 {
            s.linha(&format!(r#"{{"type":"event","subtype":"s{i}","action":"a{i}"}}"#), &mut out);
        }
        s.fechar(&mut out);
        let n = out.iter().filter(|r| matches!(r, Registro::Valor { .. })).count();
        assert!(n <= SYSLOG_CHAVES + 2, "{n}");
        assert_eq!(valor(&out, "syslog.total.n"), Some(500.0));
        assert!(valor(&out, "syslog.outros.n").unwrap() > 0.0);
    }

    #[test]
    fn arquivo_le_so_linhas_novas_e_vira_o_dia() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("univo-tel-syslog-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let a1 = dir.join("fortigate-eventos-2026-12-01.jsonl");
        std::fs::write(&a1, format!("{PERF}\n{LOGIN_OK}\n")).unwrap();
        let mut s = Syslog::default();
        let mut out = Vec::new();
        // 1ª leitura: começa do fim, não conta o histórico
        s.ler(&dir, "fortigate-eventos-2026-12-01", &mut out);
        assert!(out.is_empty());
        // linha nova completa + meia linha (sem \n): só a completa conta
        let mut f = std::fs::OpenOptions::new().append(true).open(&a1).unwrap();
        write!(f, "{LOGIN_FALHO}\n{{\"type\":\"ev").unwrap();
        s.ler(&dir, "fortigate-eventos-2026-12-01", &mut out);
        assert_eq!(valor(&out, "syslog.total.n"), Some(1.0));
        assert!(evento(&out, "syslog_login_falho").is_some());
        // termina a meia linha e vira o dia: lê o resto de ontem e o arquivo novo inteiro
        write!(f, "ent\",\"subtype\":\"system\"}}\n").unwrap();
        std::fs::write(dir.join("fortigate-eventos-2026-12-02.jsonl"), format!("{DMZ_UP}\n")).unwrap();
        out.clear();
        s.ler(&dir, "fortigate-eventos-2026-12-02", &mut out);
        assert_eq!(valor(&out, "syslog.total.n"), Some(2.0));
        assert!(evento(&out, "syslog_porta").is_some());
        // nada novo: só o zero do total
        out.clear();
        s.ler(&dir, "fortigate-eventos-2026-12-02", &mut out);
        assert_eq!(valor(&out, "syslog.total.n"), Some(0.0));
        assert_eq!(out.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
