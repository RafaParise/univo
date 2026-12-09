//! Fontes do PC Windows (docs/DESENHO.md, seção "PC"): Sistema, PrimeiroPlano, Processos e Pdh.
//!
//! Privacidade: só números e NOMES de executável (sempre por `privacidade::nome_app`). Nunca se lê título de janela
//! (`GetWindowText` não é chamado), linha de comando nem caminho de processo: do caminho que o Windows devolve para o
//! app em frente, só o trecho depois da última barra vira texto, e já passa por `nome_app`.
//!
//! Organização: a parte PURA (deltas, taxas, montagem dos registros a partir de números) fica em funções pequenas,
//! testadas com dados fictícios; a parte que conversa com o sistema (sysinfo, Win32, PDH) só junta os números.

use crate::coleta::{Fonte, Registro};
use crate::privacidade;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DISP: &str = "pc";
const MIB: f64 = 1024.0 * 1024.0;
/// Entrada (teclado/mouse) mais antiga que isto: o tempo conta como "(ocioso)".
const OCIOSO_MS: u32 = 120_000;
/// No máximo tantos eventos `processo_novo` por minuto (um laço que abre processo sem parar não enche o banco).
const NOVOS_POR_MINUTO: usize = 60;
/// Processos que costumam abrir janela de console (os que fazem "janela piscar").
const CONSOLES: [&str; 9] = ["conhost", "cmd", "powershell", "pwsh", "python", "pythonw", "wscript", "cscript", "bash"];

/// Todas as fontes do PC, prontas para o motor. Fonte que não consegue nascer é anotada no tel.log e fica de fora.
pub fn fontes() -> Vec<Box<dyn Fonte>> {
    let mut v: Vec<Box<dyn Fonte>> = Vec::new();
    let foto = Arc::new(Mutex::new(Foto::default()));
    match Sistema::novo(Arc::clone(&foto)) {
        Ok(s) => {
            v.push(Box::new(s));
            // Processos lê a foto que o Sistema tira (uma varredura de processos só, a cada 10 s)
            v.push(Box::new(Processos::novo(foto)));
        }
        Err(e) => crate::registrar(&format!("pc.sistema não iniciou: {e}")),
    }
    #[cfg(windows)]
    {
        v.push(Box::new(PrimeiroPlano::default()));
        v.push(Box::new(Pdh::default()));
    }
    #[cfg(not(windows))]
    {
        v.push(Box::new(SensoresLinux::default()));
        v.push(Box::new(ErrosLinux::default()));
        v.push(Box::new(FrenteLinux::default()));
        // 09/12/2026: Sunshine/Moonlight e KRDP (pareamento que não conclui, erros, portas); src/remoto.rs
        v.push(Box::new(crate::remoto::Remoto::default()));
    }
    // provedores de IA do OmniRoute que falham, com o codigo (08/12/2026); sem OmniRoute no PC a fonte so nao conta nada
    v.push(Box::new(crate::ia::IaOmniroute::default()));
    v
}

/// App em primeiro plano no Linux: o script `univo-frente` do KWin (parise-linux/kwin) escreve "UNIVOFRENTE <app>" no
/// registro a cada troca de janela. Só o nome do aplicativo, nunca o título. O KDE no Wayland não informa o tempo sem
/// teclado/mouse: o tempo parado conta no app aberto; só a tela bloqueada vira "(bloqueado)".
#[cfg(not(windows))]
#[derive(Default)]
struct FrenteLinux {
    anterior: Option<Instant>,
    app_anterior: Option<String>,
}

/// Da última linha "UNIVOFRENTE <app>" tira o nome do app.
#[cfg(not(windows))]
fn app_da_linha(saida: &str) -> Option<String> {
    let nome = saida.lines().rev().find_map(|l| l.split_once("UNIVOFRENTE ").map(|(_, n)| n.trim()))?;
    Some(if nome == "(nenhum)" { nome.to_string() } else { privacidade::nome_app(nome) })
}

#[cfg(not(windows))]
fn saida_de(programa: &str, args: &[&str]) -> Option<String> {
    let r = std::process::Command::new(programa).args(args).output().ok()?;
    Some(String::from_utf8_lossy(&r.stdout).into_owned())
}

#[cfg(not(windows))]
impl Fonte for FrenteLinux {
    fn nome(&self) -> &str {
        "pc.primeiro_plano"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(5)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let agora = Instant::now();
        let segundos = segundos_uso(self.anterior.map(|a| agora.duration_since(a)), self.intervalo());
        self.anterior = Some(agora);
        let bloqueado = saida_de("busctl", &["--user", "call", "org.freedesktop.ScreenSaver", "/ScreenSaver",
                                             "org.freedesktop.ScreenSaver", "GetActive"])
            .map(|s| s.trim().ends_with("true"))
            .unwrap_or(false);
        let app = if bloqueado {
            "(bloqueado)".to_string()
        } else {
            let linha = saida_de("journalctl", &["--user", "-b", "_COMM=kwin_wayland", "-o", "cat", "-n", "1",
                                                 "--grep", "UNIVOFRENTE ", "--no-pager"])
                .unwrap_or_default();
            match app_da_linha(&linha) {
                Some(a) => a,
                None => return Err("sem registro do script univo-frente do KWin".into()),
            }
        };
        saida.extend(registros_frente(&app, self.app_anterior.as_deref(), None, segundos));
        self.app_anterior = Some(app);
        Ok(())
    }
}

#[cfg(all(test, not(windows)))]
mod testes_frente {
    #[test]
    fn pega_o_ultimo_app_e_nunca_titulo_com_email() {
        assert_eq!(super::app_da_linha("UNIVOFRENTE org.kde.konsole\n").as_deref(), Some("org.kde.konsole"));
        assert_eq!(super::app_da_linha("UNIVOFRENTE (nenhum)").as_deref(), Some("(nenhum)"));
        assert_eq!(super::app_da_linha("UNIVOFRENTE fulano@x.com").as_deref(), Some("(oculto)"));
        assert_eq!(super::app_da_linha("outra coisa"), None);
    }
}

/// (índice, (bytes lidos, bytes escritos)) dos discos físicos em /proc/diskstats (setor = 512 bytes). Partições,
/// zram, loop e mapeamentos ficam fora, para não contar o mesmo byte duas vezes.
#[cfg(not(windows))]
fn ler_diskstats(texto: &str) -> HashMap<u32, (u64, u64)> {
    let mut m = HashMap::new();
    for linha in texto.lines() {
        let c: Vec<&str> = linha.split_whitespace().collect();
        if c.len() < 10 {
            continue;
        }
        let nome = c[2];
        let fisico = (nome.starts_with("sd") && nome.chars().all(|x| x.is_ascii_alphabetic()))
            || (nome.starts_with("nvme") && !nome.contains('p'));
        if !fisico {
            continue;
        }
        let (Ok(maior), Ok(menor), Ok(lidos), Ok(escritos)) =
            (c[0].parse::<u32>(), c[1].parse::<u32>(), c[5].parse::<u64>(), c[9].parse::<u64>())
        else {
            continue;
        };
        m.insert((maior << 16) | menor, (lidos.saturating_mul(512), escritos.saturating_mul(512)));
    }
    m
}

/// GPU (Vega 7), temperaturas, pressão (PSI) e potência no Linux, com as mesmas chaves de GPU do Windows.
/// Tudo vem de arquivos do /proc e do /sys (nenhum processo filho): custo de microssegundos a cada 10 s.
#[cfg(not(windows))]
#[derive(Default)]
struct SensoresLinux {
    /// Última leitura do contador de energia do pacote da CPU (zenergy Esocket0, microjoules) e quando foi lida.
    energia_ant: Option<(u64, Instant)>,
}

/// "some avg10=0.08 avg60=..." de /proc/pressure/X: devolve o avg10 da linha `some` ou `full`.
#[cfg(not(windows))]
fn psi_avg10(texto: &str, linha: &str) -> Option<f64> {
    texto
        .lines()
        .find(|l| l.starts_with(linha))?
        .split_whitespace()
        .find_map(|c| c.strip_prefix("avg10="))?
        .parse()
        .ok()
}

/// Potência média (W) entre duas leituras de um contador de energia em microjoules. Contador que voltou: nada.
#[cfg(not(windows))]
fn potencia_w(antes_uj: u64, agora_uj: u64, segundos: f64) -> Option<f64> {
    (segundos > 0.5 && agora_uj >= antes_uj).then(|| arred1((agora_uj - antes_uj) as f64 / 1e6 / segundos))
}

#[cfg(not(windows))]
impl Fonte for SensoresLinux {
    fn nome(&self) -> &str {
        "pc.sensores"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(10)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let numero = |p: std::path::PathBuf| std::fs::read_to_string(p).ok().and_then(|s| s.trim().parse::<f64>().ok());
        let antes = saida.len();
        for e in std::fs::read_dir("/sys/class/drm").map_err(|e| format!("/sys/class/drm: {e}"))?.flatten() {
            let nome = e.file_name().to_string_lossy().into_owned();
            let d = e.path().join("device");
            if !nome.starts_with("card") || nome.contains('-') {
                continue;
            }
            if let Some(v) = numero(d.join("gpu_busy_percent")) {
                saida.push(valor("gpu.uso_pct", v));
                if let Some(b) = numero(d.join("mem_info_vram_used")) {
                    saida.push(valor("gpu.mem_dedicada_mb", arred1(b / MIB)));
                }
                if let Some(b) = numero(d.join("mem_info_gtt_used")) {
                    saida.push(valor("gpu.mem_compartilhada_mb", arred1(b / MIB)));
                }
                break;
            }
        }
        for e in std::fs::read_dir("/sys/class/hwmon").map_err(|e| format!("/sys/class/hwmon: {e}"))?.flatten() {
            let p = e.path();
            let nome = std::fs::read_to_string(p.join("name")).unwrap_or_default();
            let nome = nome.trim();
            // a placa Wi-Fi (iwlwifi_1) e a de rede com fio (r8169_0_500:00) levam sufixo no nome
            let chave = match nome {
                "k10temp" => "temp.cpu_c", // temp1 = Tctl
                "amdgpu" => "temp.gpu_c",  // temp1 = edge
                "nvme" => "temp.nvme_c",   // temp1 = Composite
                n if n.starts_with("iwlwifi") => "temp.wifi_c",
                n if n.starts_with("r8169") => "temp.rede_c",
                "zenergy" => {
                    // energia do pacote inteiro da CPU: o label "Esocket0" fica no último energyN
                    let alvo = (1..=16).find(|i| {
                        std::fs::read_to_string(p.join(format!("energy{i}_label"))).map(|l| l.trim() == "Esocket0").unwrap_or(false)
                    });
                    if let Some(uj) = alvo.and_then(|i| numero(p.join(format!("energy{i}_input")))).map(|v| v as u64) {
                        let agora = Instant::now();
                        if let Some((a, t)) = self.energia_ant {
                            if let Some(w) = potencia_w(a, uj, agora.duration_since(t).as_secs_f64()) {
                                saida.push(valor("cpu.potencia_w", w));
                            }
                        }
                        self.energia_ant = Some((uj, agora));
                    }
                    continue;
                }
                _ => continue,
            };
            if let Some(mili) = numero(p.join("temp1_input")) {
                saida.push(valor(chave, arred1(mili / 1000.0)));
            }
            if nome == "amdgpu" {
                // na APU (Ryzen + Vega 7) o power1 do amdgpu tem rótulo "PPT": é o pacote inteiro (CPU + GPU)
                if let Some(uw) = numero(p.join("power1_input")) {
                    saida.push(valor("soc.ppt_w", arred1(uw / 1e6)));
                }
                if let Some(hz) = numero(p.join("freq1_input")) {
                    saida.push(valor("gpu.freq_mhz", (hz / 1e6).round()));
                }
            }
        }
        // PSI: % do tempo em que alguma tarefa esperou CPU, memória ou disco (media de 10 s do kernel)
        for (arq, linha, chave) in [
            ("cpu", "some", "pressao.cpu_pct"),
            ("memory", "some", "pressao.mem_pct"),
            ("memory", "full", "pressao.mem_full_pct"),
            ("io", "some", "pressao.io_pct"),
        ] {
            if let Some(v) = std::fs::read_to_string(format!("/proc/pressure/{arq}")).ok().and_then(|t| psi_avg10(&t, linha)) {
                saida.push(valor(chave, v));
            }
        }
        if saida.len() == antes {
            return Err("sem sensores de GPU nem temperatura".into());
        }
        Ok(())
    }
}

#[cfg(all(test, not(windows)))]
mod testes_sensores {
    #[test]
    fn psi_le_o_avg10_da_linha_certa() {
        let t = "some avg10=1.25 avg60=0.05 avg300=0.01 total=30558827\nfull avg10=0.40 avg60=0.00 avg300=0.00 total=0\n";
        assert_eq!(super::psi_avg10(t, "some"), Some(1.25));
        assert_eq!(super::psi_avg10(t, "full"), Some(0.4));
        assert_eq!(super::psi_avg10("lixo", "some"), None);
    }
    #[test]
    fn potencia_do_contador_de_energia() {
        assert_eq!(super::potencia_w(1_000_000, 151_000_000, 10.0), Some(15.0));
        assert_eq!(super::potencia_w(5, 1, 10.0), None); // contador voltou
        assert_eq!(super::potencia_w(1, 5, 0.0), None);
    }
}

#[cfg(all(test, not(windows)))]
mod testes_diskstats {
    #[test]
    fn so_discos_fisicos() {
        let t = " 259 0 nvme0n1 1 0 10 0 1 0 20 0 0 0 0\n 259 3 nvme0n1p3 1 0 10 0 1 0 20 0 0 0 0\n\
                  8 0 sda 1 0 2 0 1 0 4 0 0 0 0\n 8 1 sda1 1 0 2 0 1 0 4 0 0 0 0\n 252 0 zram0 1 0 9 0 1 0 9 0 0 0 0\n";
        let m = super::ler_diskstats(t);
        assert_eq!(m.len(), 2);
        assert_eq!(m.get(&(259 << 16)), Some(&(5120, 10240)));
    }
}

// =====================================================================================================================
// Erros e registros do Linux (01/12/2026): journal (só prioridade err ou pior), unidades com falha e crashes
// =====================================================================================================================
//
// Privacidade: do journal só se pedem os campos _SYSTEMD_UNIT, SYSLOG_IDENTIFIER e PRIORITY (`--output-fields`); a
// MESSAGE nunca chega ao coletor. Dos crashes, só o nome do executável (sem caminho) e o número do sinal.

/// No máximo tantas entradas do journal por coleta e escopo (uma enxurrada de erros não pesa na memória).
#[cfg(not(windows))]
const JOURNAL_MAX: &str = "2000";
/// No máximo tantos eventos `log_erro` (origens diferentes) por coleta e escopo.
#[cfg(not(windows))]
const ORIGENS_MAX: usize = 10;

/// Nome da origem de uma entrada do journal: o identificador do syslog; sem ele, a unidade sem ".service" e sem a
/// instância depois do "@" (que pode trazer número de usuário ou caminho).
#[cfg(not(windows))]
fn origem_journal(v: &serde_json::Value) -> String {
    let texto = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty());
    let bruto = texto("SYSLOG_IDENTIFIER").map(str::to_string).or_else(|| {
        texto("_SYSTEMD_UNIT").map(|u| {
            let u = u.split('@').next().unwrap_or(u);
            u.trim_end_matches(".service").trim_end_matches(".scope").to_string()
        })
    });
    bruto.map(|b| privacidade::nome_app(&b)).unwrap_or_else(|| "(sem_origem)".into())
}

/// Lê a saída `journalctl -o json`: (origem, prioridade) de cada entrada e o cursor da última (para continuar dali).
#[cfg(not(windows))]
fn ler_journal(texto: &str) -> (Vec<(String, u8)>, Option<String>) {
    let mut v = Vec::new();
    let mut cursor = None;
    for linha in texto.lines() {
        let Ok(j) = serde_json::from_str::<serde_json::Value>(linha) else { continue };
        if let Some(c) = j.get("__CURSOR").and_then(|c| c.as_str()) {
            cursor = Some(c.to_string());
        }
        let prio = j.get("PRIORITY").and_then(|p| p.as_str()).and_then(|p| p.parse::<u8>().ok()).unwrap_or(3);
        v.push((origem_journal(&j), prio));
    }
    (v, cursor)
}

/// Contagem por escopo (`sistema`/`usuario`): total, críticos (prioridade 0 a 2) e um `log_erro` por origem (as
/// ORIGENS_MAX mais frequentes), com quantas vezes e a pior prioridade.
#[cfg(not(windows))]
fn registros_journal(escopo: &str, entradas: &[(String, u8)]) -> Vec<Registro> {
    let mut r = vec![
        valor(&format!("erros.{escopo}_n"), entradas.len() as f64),
        valor(&format!("erros.{escopo}_criticos_n"), entradas.iter().filter(|(_, p)| *p <= 2).count() as f64),
    ];
    let mut por: HashMap<&str, (u32, u8)> = HashMap::new();
    for (o, p) in entradas {
        let e = por.entry(o.as_str()).or_insert((0, 7));
        e.0 += 1;
        e.1 = e.1.min(*p);
    }
    let mut lista: Vec<_> = por.into_iter().collect();
    lista.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(b.0)));
    for (o, (n, pior)) in lista.into_iter().take(ORIGENS_MAX) {
        r.push(evento("log_erro", serde_json::json!({"escopo": escopo, "origem": o, "n": n, "pior": pior})));
    }
    r
}

/// Nomes das unidades em `systemctl --failed --plain --no-legend` (1ª coluna; o "●" some com `--plain`).
#[cfg(not(windows))]
fn ler_falhas(saida: &str) -> HashSet<String> {
    saida
        .lines()
        .filter_map(|l| l.split_whitespace().find(|c| c.contains('.')))
        .map(|u| privacidade::nome_app(u.split('@').next().unwrap_or(u).trim_end_matches(".service")))
        .collect()
}

/// `coredumpctl list --json=short`: (executável sem caminho, sinal) dos crashes depois de `desde_us`, e o maior tempo.
#[cfg(not(windows))]
fn ler_coredumps(texto: &str, desde_us: u64) -> (Vec<(String, i64)>, u64) {
    let mut maior = desde_us;
    let mut v = Vec::new();
    let Ok(serde_json::Value::Array(lista)) = serde_json::from_str::<serde_json::Value>(texto) else { return (v, maior) };
    for c in lista {
        let t = c.get("time").and_then(|t| t.as_u64()).unwrap_or(0);
        if t <= desde_us {
            continue;
        }
        maior = maior.max(t);
        let exe = c.get("exe").and_then(|e| e.as_str()).map(privacidade::nome_app).unwrap_or_else(|| "(oculto)".into());
        v.push((exe, c.get("sig").and_then(|s| s.as_i64()).unwrap_or(0)));
    }
    (v, maior)
}

#[cfg(not(windows))]
#[derive(Default)]
struct ErrosLinux {
    /// Cursor do journal do sistema e do usuário (continua exatamente de onde parou; nada é contado duas vezes).
    cursor: [Option<String>; 2],
    /// Segundos Unix da última coleta (usado no `--since` enquanto não há cursor).
    ultima_s: i64,
    falhas: [Option<HashSet<String>>; 2],
    /// Tempo (microssegundos Unix) do último crash já contado.
    crash_us: u64,
}

#[cfg(not(windows))]
impl Fonte for ErrosLinux {
    fn nome(&self) -> &str {
        "pc.erros"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(60)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let agora = crate::coleta::agora_s();
        if self.ultima_s == 0 {
            // 1ª coleta: conta só o último minuto, não o histórico do boot
            self.ultima_s = agora - 60;
            self.crash_us = (self.ultima_s.max(0) as u64) * 1_000_000;
        }
        let mut ok = false;
        for (i, (escopo, flag)) in [("sistema", "--system"), ("usuario", "--user")].into_iter().enumerate() {
            let desde = format!("--since=@{}", self.ultima_s);
            let apos = self.cursor[i].as_ref().map(|c| format!("--after-cursor={c}"));
            let mut args = vec![flag, "-p", "err", "-o", "json", "--output-fields=_SYSTEMD_UNIT,SYSLOG_IDENTIFIER,PRIORITY",
                                "-n", JOURNAL_MAX, "-q", "--no-pager"];
            args.push(apos.as_deref().unwrap_or(&desde));
            let Some(texto) = saida_de("journalctl", &args) else { continue };
            ok = true;
            let (entradas, cursor) = ler_journal(&texto);
            if cursor.is_some() {
                self.cursor[i] = cursor;
            }
            saida.extend(registros_journal(escopo, &entradas));

            // unidades com falha: total e um evento para cada uma que passou a falhar desde a coleta anterior
            let mut sc = vec!["--failed", "--plain", "--no-legend", "--no-pager"];
            if i == 1 {
                sc.insert(0, "--user");
            }
            if let Some(t) = saida_de("systemctl", &sc) {
                let agora_f = ler_falhas(&t);
                saida.push(valor(&format!("unidades.falhas_{escopo}"), agora_f.len() as f64));
                if let Some(antes) = &self.falhas[i] {
                    let mut novas: Vec<&String> = agora_f.difference(antes).collect();
                    novas.sort();
                    for u in novas.into_iter().take(ORIGENS_MAX) {
                        saida.push(evento("unidade_falhou", serde_json::json!({"escopo": escopo, "unidade": u})));
                    }
                }
                self.falhas[i] = Some(agora_f);
            }
        }
        // crashes (systemd-coredump): uma linha por crash, mesmo quando o journal registra duas
        let desde = format!("--since=@{}", self.crash_us / 1_000_000);
        if let Some(t) = saida_de("coredumpctl", &["list", &desde, "--json=short", "--no-pager", "-q"]) {
            let (crashes, maior) = ler_coredumps(&t, self.crash_us);
            self.crash_us = maior;
            saida.push(valor("crash.n", crashes.len() as f64));
            for (exe, sinal) in crashes.into_iter().take(ORIGENS_MAX) {
                saida.push(evento("crash", serde_json::json!({"exe": exe, "sinal": sinal})));
            }
        }
        self.ultima_s = agora;
        if ok { Ok(()) } else { Err("journalctl indisponível".into()) }
    }
}

#[cfg(all(test, not(windows)))]
mod testes_erros {
    use super::*;

    #[test]
    fn journal_vira_origem_e_prioridade_sem_mensagem() {
        let t = concat!(
            r#"{"__CURSOR":"s=a;i=1","PRIORITY":"3","SYSLOG_IDENTIFIER":"setroubleshoot","_SYSTEMD_UNIT":"setroubleshootd.service"}"#, "\n",
            r#"{"__CURSOR":"s=a;i=2","PRIORITY":"2","_SYSTEMD_UNIT":"user@1000.service"}"#, "\n",
            r#"{"__CURSOR":"s=a;i=3","PRIORITY":"3","SYSLOG_IDENTIFIER":"fulano@escola.sp.gov.br"}"#, "\n",
            "lixo que não é json\n",
            r#"{"__CURSOR":"s=a;i=4"}"#, "\n",
        );
        let (v, c) = ler_journal(t);
        assert_eq!(c.as_deref(), Some("s=a;i=4"));
        assert_eq!(v[0], ("setroubleshoot".to_string(), 3));
        assert_eq!(v[1], ("user".to_string(), 2));
        assert_eq!(v[2].0, "(oculto)");
        assert_eq!(v[3], ("(sem_origem)".to_string(), 3));
    }

    #[test]
    fn contagem_e_eventos_por_origem_seguros() {
        let e = vec![("kernel".to_string(), 3), ("kernel".to_string(), 2), ("kwin_wayland".to_string(), 3)];
        let r = registros_journal("sistema", &e);
        assert!(r.contains(&valor("erros.sistema_n", 3.0)));
        assert!(r.contains(&valor("erros.sistema_criticos_n", 1.0)));
        let ev: Vec<&serde_json::Value> = r
            .iter()
            .filter_map(|x| match x {
                Registro::Evento { detalhe, .. } => Some(detalhe),
                _ => None,
            })
            .collect();
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0]["origem"], "kernel");
        assert_eq!(ev[0]["n"], 2);
        assert_eq!(ev[0]["pior"], 2);
        for x in r {
            match x {
                Registro::Valor { chave, .. } => assert!(privacidade::chave_valida(&chave)),
                Registro::Evento { detalhe, .. } => assert!(privacidade::detalhe_seguro(&detalhe)),
                _ => {}
            }
        }
    }

    #[test]
    fn unidades_com_falha_so_nome() {
        let s = "ponte-pc.service loaded failed failed Ponte\nsystemd-coredump@3-123-0.service loaded failed failed X\n";
        let f = ler_falhas(s);
        assert!(f.contains("ponte-pc"));
        assert!(f.contains("systemd-coredump"));
        assert_eq!(ler_falhas("").len(), 0);
    }

    #[test]
    fn crashes_novos_so_com_nome_do_executavel() {
        let t = r#"[{"time":100,"pid":1,"sig":6,"exe":"/usr/bin/kdeconnectd"},{"time":200,"pid":2,"sig":11,"exe":"/app/bin/antimicrox"}]"#;
        let (v, maior) = ler_coredumps(t, 100);
        assert_eq!(v, vec![("antimicrox".to_string(), 11)]);
        assert_eq!(maior, 200);
        assert_eq!(ler_coredumps("No coredumps found.", 5), (vec![], 5));
    }
}

fn valor(chave: &str, v: f64) -> Registro {
    Registro::Valor { disp: DISP.into(), chave: chave.into(), valor: v }
}

fn evento(tipo: &str, detalhe: serde_json::Value) -> Registro {
    Registro::Evento { disp: DISP.into(), tipo: tipo.into(), detalhe }
}

fn arred1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

// =====================================================================================================================
// Parte pura (testada)
// =====================================================================================================================

/// Soma, por chave presente nas DUAS leituras, quanto cada contador (lidos, escritos) cresceu. Chave nova (processo ou
/// interface que apareceu agora) não conta: o total acumulado dela viraria um pico falso. Contador que voltou
/// (reinício) também não conta.
pub(crate) fn soma_deltas<K: Eq + Hash>(antes: &HashMap<K, (u64, u64)>, agora: &HashMap<K, (u64, u64)>) -> (u64, u64) {
    let mut soma = (0u64, 0u64);
    for (k, (a, b)) in agora {
        if let Some((a0, b0)) = antes.get(k) {
            soma.0 = soma.0.saturating_add(a.saturating_sub(*a0));
            soma.1 = soma.1.saturating_add(b.saturating_sub(*b0));
        }
    }
    soma
}

/// Bytes em `segundos` -> KB/s. Sem tempo decorrido válido, não há taxa.
pub(crate) fn taxa_kbs(bytes: u64, segundos: f64) -> Option<f64> {
    (segundos.is_finite() && segundos > 0.05).then(|| bytes as f64 / 1024.0 / segundos)
}

pub(crate) fn eh_loopback(interface: &str) -> bool {
    let n = interface.to_ascii_lowercase();
    n.contains("loopback") || n == "lo"
}

/// O processo costuma abrir console? (compara sem ".exe" e sem caixa)
pub(crate) fn eh_console(nome: &str) -> bool {
    let n = nome.to_ascii_lowercase();
    let n = n.strip_suffix(".exe").unwrap_or(&n);
    CONSOLES.contains(&n)
}

/// Números crus de uma leitura do Sistema. `None` = ainda sem leitura anterior para comparar (1ª coleta).
#[derive(Debug, Default, Clone)]
pub(crate) struct NumerosSistema {
    pub cpu_total_pct: Option<f64>,
    pub nucleo_max_pct: Option<f64>,
    pub ram_usada_b: u64,
    pub ram_disponivel_b: u64,
    pub swap_usada_b: u64,
    /// (bytes recebidos, bytes enviados, segundos) desde a leitura anterior, sem loopback.
    pub rede: Option<(u64, u64, f64)>,
    /// (bytes lidos, bytes escritos, segundos) somados dos processos.
    pub disco: Option<(u64, u64, f64)>,
    pub processos: usize,
    pub ligado_s: Option<u64>,
    /// CPU do próprio coletor em % da máquina inteira (já dividida pelo número de núcleos).
    pub tel_cpu_pct: Option<f64>,
    pub tel_ram_b: Option<u64>,
}

pub(crate) fn registros_sistema(n: &NumerosSistema) -> Vec<Registro> {
    let mut r = Vec::with_capacity(13);
    if let Some(v) = n.cpu_total_pct {
        r.push(valor("cpu.total_pct", v.clamp(0.0, 100.0)));
    }
    if let Some(v) = n.nucleo_max_pct {
        r.push(valor("cpu.nucleo_max_pct", v.clamp(0.0, 100.0)));
    }
    r.push(valor("ram.usada_mb", n.ram_usada_b as f64 / MIB));
    r.push(valor("ram.disponivel_mb", n.ram_disponivel_b as f64 / MIB));
    r.push(valor("swap.usada_mb", n.swap_usada_b as f64 / MIB));
    if let Some((rx, tx, s)) = n.rede {
        if let (Some(a), Some(b)) = (taxa_kbs(rx, s), taxa_kbs(tx, s)) {
            r.push(valor("rede.rx_kbs", a));
            r.push(valor("rede.tx_kbs", b));
        }
    }
    if let Some((lidos, escritos, s)) = n.disco {
        if let (Some(a), Some(b)) = (taxa_kbs(lidos, s), taxa_kbs(escritos, s)) {
            r.push(valor("disco.leitura_kbs", a));
            r.push(valor("disco.escrita_kbs", b));
        }
    }
    r.push(valor("proc.total", n.processos as f64));
    if let Some(s) = n.ligado_s {
        r.push(valor("sistema.ligado_h", s as f64 / 3600.0));
    }
    if let Some(v) = n.tel_cpu_pct {
        r.push(valor("tel.cpu_pct", v.max(0.0)));
    }
    if let Some(b) = n.tel_ram_b {
        r.push(valor("tel.ram_mb", b as f64 / MIB));
    }
    r
}

/// Um processo na foto: só pid, pai, NOME do executável (já por `nome_app`) e CPU em % da máquina.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct InfoProc {
    pub pid: u32,
    pub pai: Option<u32>,
    pub nome: String,
    pub cpu_pct: f64,
    /// Só de interpretador (cmd, PowerShell, Python...): (nome do arquivo do script, origem). Nunca os argumentos.
    pub script: Option<(String, &'static str)>,
    /// Só de interpretador: RAM (bytes) e CPU acumulada (ms)
    pub ram_b: u64,
    pub cpu_ms: u64,
}

/// Interpretadores que rodam scripts (só destes a linha de comando é lida, e só para achar o nome do script).
const INTERPRETADORES: [&str; 10] = ["cmd", "powershell", "pwsh", "python", "pythonw", "py", "wscript", "cscript", "bash", "sh"];
const EXT_SCRIPT: [&str; 8] = [".ps1", ".bat", ".cmd", ".py", ".pyw", ".sh", ".vbs", ".js"];

pub(crate) fn eh_interpretador(nome: &str) -> bool {
    let n = nome.to_ascii_lowercase();
    let n = n.strip_suffix(".exe").unwrap_or(&n);
    INTERPRETADORES.contains(&n) || (n.starts_with("python3") && n.len() <= 10)
}

/// Da linha de comando de um interpretador tira SÓ o nome do arquivo do script e de onde ele é (área de trabalho,
/// projetos, ou outro). Argumentos, caminho e o resto nunca saem daqui.
pub(crate) fn script_da_linha(args: &[String]) -> Option<(String, &'static str)> {
    for a in args.iter().skip(1) {
        // `cmd /c "C:\x\y.bat" arg`: o caminho pode vir com aspas, ou grudado no /c
        let a = a.trim_matches('"').trim();
        let a = a.strip_prefix("/c ").or_else(|| a.strip_prefix("/C ")).unwrap_or(a).trim_matches('"');
        let baixo = a.to_ascii_lowercase();
        if let Some(ext) = EXT_SCRIPT.iter().find(|e| baixo.ends_with(*e)) {
            let _ = ext;
            let origem = if baixo.contains("\\desktop\\") || baixo.contains("/desktop/") || baixo.contains("área de trabalho") {
                "area_de_trabalho"
            } else if baixo.contains("\\projetos\\") || baixo.contains("/projetos/") {
                "projetos"
            } else if baixo.contains("\\.local\\bin\\") || baixo.contains("\\ferramentas\\") {
                "ferramentas"
            } else {
                "outro"
            };
            let nome = privacidade::nome_app(a);
            return (nome != "(oculto)").then_some((nome, origem));
        }
    }
    None
}

/// Foto dos processos que o `Sistema` tira e o `Processos` compara. `geracao` sobe a cada foto nova.
#[derive(Debug, Default)]
pub(crate) struct Foto {
    pub geracao: u64,
    pub procs: Vec<InfoProc>,
}

/// Processos que não estavam na foto anterior (pid + nome, para pegar pid reaproveitado), limitados a `limite`.
pub(crate) fn eventos_processos_novos(vistos: &HashSet<(u32, String)>, procs: &[InfoProc], limite: usize) -> Vec<Registro> {
    let nomes: HashMap<u32, &str> = procs.iter().map(|p| (p.pid, p.nome.as_str())).collect();
    procs
        .iter()
        .filter(|p| p.pid != 0 && !vistos.contains(&(p.pid, p.nome.clone())))
        .take(limite)
        .map(|p| {
            let pai = match p.pai {
                None | Some(0) => "(nenhum)",
                Some(pp) => nomes.get(&pp).copied().unwrap_or("(encerrado)"),
            };
            evento(
                "processo_novo",
                serde_json::json!({"processo": p.nome, "pai": pai, "pid": p.pid, "console": eh_console(&p.nome)}),
            )
        })
        .collect()
}

/// Os 3 processos que mais usaram CPU (pid 0, o "ocioso" do Windows, fica de fora). Sem processo, sem evento.
pub(crate) fn evento_top_cpu(procs: &[InfoProc]) -> Option<Registro> {
    let mut ordem: Vec<&InfoProc> = procs.iter().filter(|p| p.pid != 0 && p.cpu_pct.is_finite()).collect();
    if ordem.is_empty() {
        return None;
    }
    ordem.sort_by(|a, b| b.cpu_pct.total_cmp(&a.cpu_pct));
    let mut m = serde_json::Map::new();
    for (i, p) in ordem.iter().take(3).enumerate() {
        m.insert(format!("p{}", i + 1), serde_json::json!(p.nome));
        m.insert(format!("c{}", i + 1), serde_json::json!(arred1(p.cpu_pct)));
    }
    Some(evento("top_cpu", serde_json::Value::Object(m)))
}

/// Quantos segundos de uso atribuir ao app em frente: o tempo real desde a coleta anterior, sem passar de 2
/// intervalos (o PC pode ter dormido: horas de suspensão não viram horas de uso). 1ª coleta: 1 intervalo.
pub(crate) fn segundos_uso(desde_anterior: Option<Duration>, intervalo: Duration) -> f64 {
    let i = intervalo.as_secs_f64();
    match desde_anterior {
        None => i,
        Some(d) => d.as_secs_f64().clamp(0.0, 2.0 * i),
    }
}

/// Registros do app em frente. `ocioso_ms` = tempo desde a última entrada (None se o Windows não respondeu: conta
/// como ativo). O evento `app_frente` sai só quando o app muda (não na 1ª coleta).
pub(crate) fn registros_frente(app: &str, anterior: Option<&str>, ocioso_ms: Option<u32>, segundos: f64) -> Vec<Registro> {
    let mut r = Vec::with_capacity(3);
    if let Some(ms) = ocioso_ms {
        r.push(valor("entrada.ocioso_s", ms as f64 / 1000.0));
    }
    let ativo = ocioso_ms.map(|ms| ms < OCIOSO_MS).unwrap_or(true);
    r.push(Registro::UsoApp {
        disp: DISP.into(),
        app: if ativo { app.to_string() } else { "(ocioso)".to_string() },
        segundos,
        toques: 0,
    });
    if let Some(a) = anterior {
        if a != app {
            r.push(evento("app_frente", serde_json::json!({"app": app, "anterior": a})));
        }
    }
    r
}

/// Tipo de engine no nome da instância do contador da GPU ("pid_10_luid_0x0_0x1_phys_0_eng_0_engtype_3D" -> "3D").
pub(crate) fn tipo_engine(instancia: &str) -> Option<&str> {
    instancia.rsplit_once("engtype_").map(|(_, t)| t).filter(|t| !t.is_empty())
}

/// Uso da GPU como o Gerenciador de Tarefas mostra: soma por tipo de engine e fica o maior tipo (0 a 100).
pub(crate) fn gpu_uso_pct(itens: &[(String, f64)]) -> Option<f64> {
    let mut por_tipo: HashMap<&str, f64> = HashMap::new();
    for (inst, v) in itens {
        if let Some(t) = tipo_engine(inst) {
            if v.is_finite() {
                *por_tipo.entry(t).or_default() += v.max(0.0);
            }
        }
    }
    por_tipo.values().copied().reduce(f64::max).map(|v| v.clamp(0.0, 100.0))
}

/// Soma de contadores em bytes -> MB (None sem nenhuma instância).
pub(crate) fn soma_mb(itens: &[(String, f64)]) -> Option<f64> {
    let validos: Vec<f64> = itens.iter().map(|(_, v)| *v).filter(|v| v.is_finite() && *v >= 0.0).collect();
    (!validos.is_empty()).then(|| validos.iter().sum::<f64>() / MIB)
}

/// Maior temperatura das zonas térmicas: o contador vem em Kelvin. Zero ou valor absurdo (VM, sensor falso) sai.
pub(crate) fn temp_max_c(itens: &[(String, f64)]) -> Option<f64> {
    itens
        .iter()
        .map(|(_, k)| k - 273.15)
        .filter(|c| c.is_finite() && (-30.0..=150.0).contains(c))
        .reduce(f64::max)
}

pub(crate) fn registros_pdh(gpu: &[(String, f64)], dedicada: &[(String, f64)], compartilhada: &[(String, f64)], temp: &[(String, f64)]) -> Vec<Registro> {
    let mut r = Vec::with_capacity(4);
    if let Some(v) = gpu_uso_pct(gpu) {
        r.push(valor("gpu.uso_pct", v));
    }
    if let Some(v) = soma_mb(dedicada) {
        r.push(valor("gpu.mem_dedicada_mb", v));
    }
    if let Some(v) = soma_mb(compartilhada) {
        r.push(valor("gpu.mem_compartilhada_mb", v));
    }
    if let Some(v) = temp_max_c(temp) {
        r.push(valor("temp.zona_max_c", arred1(v)));
    }
    r
}

// =====================================================================================================================
// Sistema (sysinfo): CPU, RAM, swap, rede, disco, total de processos, tempo ligado e o custo do próprio coletor
// =====================================================================================================================

pub struct Sistema {
    sys: sysinfo::System,
    redes: sysinfo::Networks,
    eu: sysinfo::Pid,
    ncpu: f64,
    anterior: Option<Instant>,
    rede_ant: HashMap<String, (u64, u64)>,
    disco_ant: HashMap<u32, (u64, u64)>,
    foto: Arc<Mutex<Foto>>,
}

impl Sistema {
    fn novo(foto: Arc<Mutex<Foto>>) -> Result<Self, String> {
        let mut sys = sysinfo::System::new().map_err(|e| format!("System::new: {e:?}"))?;
        sys.refresh_cpu_usage();
        let ncpu = sys.cpus().len().max(1) as f64;
        let redes = sysinfo::Networks::new_with_refreshed_list().map_err(|e| format!("Networks: {e:?}"))?;
        let eu = sysinfo::get_current_pid().map_err(|e| format!("pid atual: {e:?}"))?;
        Ok(Self { sys, redes, eu, ncpu, anterior: None, rede_ant: HashMap::new(), disco_ant: HashMap::new(), foto })
    }
}

impl Fonte for Sistema {
    fn nome(&self) -> &str {
        "pc.sistema"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(10)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        use sysinfo::{MemoryRefreshKind, ProcessRefreshKind, ProcessesToUpdate};
        let agora = Instant::now();
        let segundos = self.anterior.map(|a| agora.duration_since(a).as_secs_f64());
        self.anterior = Some(agora);

        // só o necessário: uso de CPU, memória, e dos processos só CPU + disco (sem caminho nem linha de comando)
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram().with_swap());
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cpu().with_disk_usage(),
        );
        // memória só do próprio coletor
        self.sys.refresh_processes_specifics(ProcessesToUpdate::Some(&[self.eu]), false, ProcessRefreshKind::nothing().with_memory());
        // interpretadores (scripts): memória e a linha de comando, esta lida UMA vez por processo (OnlyIfNotSet)
        let interp: Vec<sysinfo::Pid> = self
            .sys
            .processes()
            .iter()
            .filter(|(_, p)| p.thread_kind().is_none())
            .filter(|(_, p)| eh_interpretador(&p.name().to_string_lossy()))
            .map(|(pid, _)| *pid)
            .collect();
        if !interp.is_empty() {
            self.sys.refresh_processes_specifics(
                ProcessesToUpdate::Some(&interp),
                false,
                ProcessRefreshKind::nothing().with_memory().with_cmd(sysinfo::UpdateKind::OnlyIfNotSet),
            );
        }
        self.redes.refresh(true);

        let rede_atual: HashMap<String, (u64, u64)> = self
            .redes
            .iter()
            .filter(|(nome, _)| !eh_loopback(&nome.to_string_lossy()))
            .map(|(nome, d)| (nome.to_string_lossy().into_owned(), (d.total_received(), d.total_transmitted())))
            .collect();
        #[cfg(windows)]
        let disco_atual: HashMap<u32, (u64, u64)> = self
            .sys
            .processes()
            .iter()
            .map(|(pid, p)| {
                let u = p.disk_usage();
                (pid.as_u32(), (u.total_read_bytes, u.total_written_bytes))
            })
            .collect();
        // Linux: os contadores dos discos fisicos (somar por processo contava cada thread e dava 150 GB/s)
        #[cfg(not(windows))]
        let disco_atual: HashMap<u32, (u64, u64)> =
            std::fs::read_to_string("/proc/diskstats").map(|t| ler_diskstats(&t)).unwrap_or_default();

        let primeira = segundos.is_none();
        let n = NumerosSistema {
            cpu_total_pct: (!primeira).then(|| self.sys.global_cpu_usage() as f64),
            nucleo_max_pct: (!primeira).then(|| self.sys.cpus().iter().map(|c| c.usage() as f64).fold(0.0, f64::max)),
            ram_usada_b: self.sys.used_memory(),
            ram_disponivel_b: self.sys.available_memory(),
            swap_usada_b: self.sys.used_swap(),
            rede: segundos.map(|s| {
                let (rx, tx) = soma_deltas(&self.rede_ant, &rede_atual);
                (rx, tx, s)
            }),
            disco: segundos.map(|s| {
                let (l, e) = soma_deltas(&self.disco_ant, &disco_atual);
                (l, e, s)
            }),
            processos: self.sys.processes().values().filter(|p| p.thread_kind().is_none()).count(),
            ligado_s: sysinfo::System::uptime().ok(),
            tel_cpu_pct: if primeira { None } else { self.sys.process(self.eu).map(|p| p.cpu_usage() as f64 / self.ncpu) },
            tel_ram_b: self.sys.process(self.eu).map(|p| p.memory()),
        };
        saida.extend(registros_sistema(&n));
        self.rede_ant = rede_atual;
        self.disco_ant = disco_atual;

        // foto para a fonte Processos (nome do executável só; nunca exe() nem cmd())
        let procs: Vec<InfoProc> = self
            .sys
            .processes()
            .iter()
            .filter(|(_, p)| p.thread_kind().is_none())
            .map(|(pid, p)| {
                let nome = privacidade::nome_app(&p.name().to_string_lossy());
                let interp = eh_interpretador(&nome);
                let script = interp
                    .then(|| script_da_linha(&p.cmd().iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>()))
                    .flatten();
                InfoProc {
                    pid: pid.as_u32(),
                    pai: p.parent().map(|x| x.as_u32()),
                    cpu_pct: if primeira { 0.0 } else { p.cpu_usage() as f64 / self.ncpu },
                    ram_b: if interp { p.memory() } else { 0 },
                    cpu_ms: if interp { p.accumulated_cpu_time() } else { 0 },
                    script,
                    nome,
                }
            })
            .collect();
        let mut f = self.foto.lock().unwrap_or_else(|e| e.into_inner());
        f.geracao += 1;
        f.procs = procs;
        Ok(())
    }
}

// =====================================================================================================================
// Processos: quem nasceu (e se é console) e, 1 vez por minuto, o top 3 de CPU
// =====================================================================================================================

/// Script em execução: nome, origem, quando foi visto, RAM máxima e CPU acumulada (ms).
struct ScriptVivo {
    nome: String,
    origem: &'static str,
    inicio: Instant,
    ram_max_b: u64,
    cpu_ms: u64,
}

/// Evento do fim de um script: quanto durou e gastou (a soma dos filhos não entra; só o interpretador).
fn evento_script_fim(s: &ScriptVivo, agora: Instant) -> Registro {
    evento(
        "script_fim",
        serde_json::json!({
            "script": s.nome,
            "origem": s.origem,
            "segundos": arred1(agora.saturating_duration_since(s.inicio).as_secs_f64()),
            "cpu_s": arred1(s.cpu_ms as f64 / 1000.0),
            "ram_max_mb": arred1(s.ram_max_b as f64 / MIB),
        }),
    )
}

pub struct Processos {
    scripts: HashMap<u32, ScriptVivo>,
    foto: Arc<Mutex<Foto>>,
    geracao_vista: u64,
    vistos: Option<HashSet<(u32, String)>>,
    minuto: i64,
    novos_no_minuto: usize,
    minuto_top: i64,
}

impl Processos {
    fn novo(foto: Arc<Mutex<Foto>>) -> Self {
        Self { scripts: HashMap::new(), foto, geracao_vista: 0, vistos: None, minuto: 0, novos_no_minuto: 0, minuto_top: 0 }
    }
}

impl Fonte for Processos {
    fn nome(&self) -> &str {
        "pc.processos"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(10)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let f = self.foto.lock().unwrap_or_else(|e| e.into_inner());
        if f.geracao == 0 || f.geracao == self.geracao_vista {
            return Ok(()); // sem foto nova
        }
        self.geracao_vista = f.geracao;
        let atuais: HashSet<(u32, String)> = f.procs.iter().map(|p| (p.pid, p.nome.clone())).collect();
        let minuto = crate::coleta::agora_s() / 60;
        if minuto != self.minuto {
            self.minuto = minuto;
            self.novos_no_minuto = 0;
        }
        // 1ª foto só vira base: tudo o que já rodava não é "novo"
        if let Some(vistos) = &self.vistos {
            let resta = NOVOS_POR_MINUTO.saturating_sub(self.novos_no_minuto);
            let novos = eventos_processos_novos(vistos, &f.procs, resta);
            self.novos_no_minuto += novos.len();
            saida.extend(novos);
        }
        // a CPU por processo só vale da 2ª foto em diante (a 1ª não tem com o que comparar)
        if f.geracao >= 2 && minuto != self.minuto_top {
            self.minuto_top = minuto;
            saida.extend(evento_top_cpu(&f.procs));
        }
        self.vistos = Some(atuais);
        // scripts: começo (1ª vez visto), RAM máxima, CPU, e o fim quando o processo some
        let agora = Instant::now();
        let mut vivos: HashSet<u32> = HashSet::new();
        for p in f.procs.iter().filter(|p| p.script.is_some()) {
            vivos.insert(p.pid);
            let Some((nome, origem)) = &p.script else { continue };
            let s = self.scripts.entry(p.pid).or_insert_with(|| ScriptVivo {
                nome: nome.clone(),
                origem,
                inicio: agora,
                ram_max_b: 0,
                cpu_ms: 0,
            });
            s.ram_max_b = s.ram_max_b.max(p.ram_b);
            s.cpu_ms = s.cpu_ms.max(p.cpu_ms);
        }
        let fim: Vec<u32> = self.scripts.keys().filter(|pid| !vivos.contains(pid)).copied().collect();
        for pid in fim {
            if let Some(s) = self.scripts.remove(&pid) {
                saida.push(evento_script_fim(&s, agora));
            }
        }
        saida.push(valor("scripts.rodando", self.scripts.len() as f64));
        Ok(())
    }
}

// =====================================================================================================================
// PrimeiroPlano (Win32): app em frente, tempo de uso e tempo sem entrada. NUNCA lê o título da janela.
// =====================================================================================================================

#[cfg(windows)]
mod win {
    use crate::privacidade;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    use windows::core::PWSTR;

    /// PID do dono da janela em frente (None: área de trabalho segura, troca de usuário, nenhuma janela).
    pub fn pid_em_frente() -> Option<u32> {
        // SEGURANÇA: chamadas sem ponteiro ou com ponteiro para variável local válida durante a chamada.
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid as *mut u32)) };
        (pid != 0).then_some(pid)
    }

    /// Só o NOME do executável do processo `pid`. O Windows devolve o caminho; aqui só o trecho depois da última
    /// barra vira texto (o resto do caminho nunca sai do buffer local) e ainda passa por `nome_app`.
    pub fn nome_do_processo(pid: u32) -> Option<String> {
        // SEGURANÇA: o handle é fechado logo depois; o buffer é local e o tamanho vai junto.
        let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
        let mut buf = [0u16; 1024];
        let mut tam = buf.len() as u32;
        let r = unsafe { QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut tam) };
        let _ = unsafe { CloseHandle(h) };
        r.ok()?;
        let usado = &buf[..(tam as usize).min(buf.len())];
        let inicio = usado.iter().rposition(|&c| c == u16::from(b'\\') || c == u16::from(b'/')).map(|i| i + 1).unwrap_or(0);
        let nome = String::from_utf16_lossy(&usado[inicio..]);
        Some(privacidade::nome_app(&nome))
    }

    /// Milissegundos desde a última entrada de teclado/mouse da sessão (só o tempo; nunca a tecla).
    pub fn ocioso_ms() -> Option<u32> {
        let mut lii = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        // SEGURANÇA: estrutura local com cbSize correto.
        if !unsafe { GetLastInputInfo(&mut lii) }.as_bool() {
            return None;
        }
        Some(unsafe { GetTickCount() }.wrapping_sub(lii.dwTime))
    }
}

#[cfg(windows)]
#[derive(Default)]
pub struct PrimeiroPlano {
    anterior: Option<Instant>,
    app_anterior: Option<String>,
    /// último (pid, nome): não reabre o processo a cada 2 s se o app em frente é o mesmo
    cache: Option<(u32, String)>,
}

#[cfg(windows)]
impl Fonte for PrimeiroPlano {
    fn nome(&self) -> &str {
        "pc.primeiro_plano"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(2)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let agora = Instant::now();
        let segundos = segundos_uso(self.anterior.map(|a| agora.duration_since(a)), self.intervalo());
        self.anterior = Some(agora);
        let app = match win::pid_em_frente() {
            None => "(nenhum)".to_string(),
            Some(pid) => match &self.cache {
                Some((p, nome)) if *p == pid => nome.clone(),
                _ => {
                    // processo elevado/protegido pode recusar até a consulta limitada
                    let nome = win::nome_do_processo(pid).unwrap_or_else(|| "(protegido)".to_string());
                    self.cache = Some((pid, nome.clone()));
                    nome
                }
            },
        };
        saida.extend(registros_frente(&app, self.app_anterior.as_deref(), win::ocioso_ms(), segundos));
        self.app_anterior = Some(app);
        Ok(())
    }
}

// =====================================================================================================================
// Pdh (contadores de desempenho do Windows): GPU e zonas térmicas. Contador que não existe nesta máquina fica de fora.
// =====================================================================================================================

#[cfg(windows)]
mod pdh {
    use windows::Win32::System::Performance::{
        PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER,
        PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData,
        PdhGetFormattedCounterArrayW, PdhOpenQueryW,
    };
    use windows::core::{HSTRING, PCWSTR};

    pub const GPU: &str = r"\GPU Engine(*)\Utilization Percentage";
    pub const DEDICADA: &str = r"\GPU Adapter Memory(*)\Dedicated Usage";
    pub const COMPARTILHADA: &str = r"\GPU Adapter Memory(*)\Shared Usage";
    pub const TEMP: &str = r"\Thermal Zone Information(*)\Temperature";
    /// PDH_NO_DATA: nenhum contador da consulta tem dado agora (não é erro).
    const PDH_NO_DATA: u32 = 0x8000_07D5;

    pub struct Consulta {
        q: PDH_HQUERY,
        pub contadores: [Option<PDH_HCOUNTER>; 4],
    }

    // SEGURANÇA: os handles do PDH não são presos a thread; a consulta só é usada por quem a possui (o motor
    // chama `coletar` de uma thread por vez, via &mut).
    unsafe impl Send for Consulta {}

    impl Consulta {
        pub fn abrir() -> Result<Self, String> {
            let mut q = PDH_HQUERY::default();
            // SEGURANÇA: ponteiro para variável local; fonte de dados nula = contadores ao vivo.
            let st = unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut q) };
            if st != 0 {
                return Err(format!("PdhOpenQueryW 0x{st:08X}"));
            }
            let mut c = Consulta { q, contadores: [None; 4] };
            for (i, caminho) in [GPU, DEDICADA, COMPARTILHADA, TEMP].iter().enumerate() {
                let mut h = PDH_HCOUNTER::default();
                let texto = HSTRING::from(*caminho);
                // SEGURANÇA: `texto` vive até o fim da chamada; `h` é local.
                let st = unsafe { PdhAddEnglishCounterW(c.q, &texto, 0, &mut h) };
                if st == 0 {
                    c.contadores[i] = Some(h);
                }
            }
            if c.contadores.iter().all(Option::is_none) {
                return Err("nenhum contador PDH disponível".into());
            }
            Ok(c)
        }

        /// Tira uma amostra (contadores de taxa precisam de duas para ter valor).
        pub fn amostrar(&self) -> Result<bool, String> {
            // SEGURANÇA: handle válido enquanto `self` existe.
            match unsafe { PdhCollectQueryData(self.q) } {
                0 => Ok(true),
                PDH_NO_DATA => Ok(false),
                st => Err(format!("PdhCollectQueryData 0x{st:08X}")),
            }
        }

        /// Todas as instâncias de um contador curinga: (nome da instância, valor). Erro ou sem dado = lista vazia.
        pub fn ler(&self, i: usize) -> Vec<(String, f64)> {
            let Some(Some(c)) = self.contadores.get(i).copied() else { return Vec::new() };
            let mut tam = 0u32;
            let mut n = 0u32;
            // SEGURANÇA: 1ª chamada só pergunta o tamanho (buffer nulo).
            let st = unsafe { PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut tam, &mut n, None) };
            if st != PDH_MORE_DATA || tam == 0 {
                return Vec::new();
            }
            let tam_item = std::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let cap = (tam as usize).div_ceil(tam_item) + 1;
            let mut buf = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); cap];
            let mut tam = (cap * tam_item) as u32;
            // SEGURANÇA: buffer alinhado para os itens, com o tamanho em bytes informado; os nomes apontam para dentro
            // dele e são copiados antes de `buf` sair de escopo.
            let st = unsafe { PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut tam, &mut n, Some(buf.as_mut_ptr())) };
            if st != 0 {
                return Vec::new();
            }
            buf.iter()
                .take((n as usize).min(cap))
                .filter(|it| matches!(it.FmtValue.CStatus, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA))
                .filter_map(|it| {
                    let nome = if it.szName.is_null() { String::new() } else { unsafe { it.szName.to_string() }.ok()? };
                    if nome == "_Total" {
                        return None;
                    }
                    let v = unsafe { it.FmtValue.Anonymous.doubleValue };
                    Some((nome, v))
                })
                .collect()
        }
    }

    impl Drop for Consulta {
        fn drop(&mut self) {
            // SEGURANÇA: fecha a consulta (e os contadores dela) uma vez só.
            let _ = unsafe { PdhCloseQuery(self.q) };
        }
    }
}

#[cfg(windows)]
#[derive(Default)]
pub struct Pdh {
    consulta: Option<pdh::Consulta>,
}

#[cfg(windows)]
impl Fonte for Pdh {
    fn nome(&self) -> &str {
        "pc.pdh"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(10)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let Some(c) = &self.consulta else {
            // abre na 1ª coleta (e de novo se falhou antes); a 1ª amostra só prepara os contadores de taxa
            let c = pdh::Consulta::abrir()?;
            c.amostrar()?;
            self.consulta = Some(c);
            return Ok(());
        };
        if !c.amostrar()? {
            return Ok(());
        }
        saida.extend(registros_pdh(&c.ler(0), &c.ler(1), &c.ler(2), &c.ler(3)));
        Ok(())
    }
}

// =====================================================================================================================
// Testes (dados fictícios escritos à mão)
// =====================================================================================================================

#[cfg(test)]
mod testes {
    use super::*;

    fn chaves(r: &[Registro]) -> Vec<String> {
        r.iter()
            .filter_map(|x| match x {
                Registro::Valor { chave, .. } => Some(chave.clone()),
                _ => None,
            })
            .collect()
    }
    fn valor_de(r: &[Registro], c: &str) -> f64 {
        r.iter()
            .find_map(|x| match x {
                Registro::Valor { chave, valor, .. } if chave == c => Some(*valor),
                _ => None,
            })
            .unwrap()
    }
    #[test]
    fn script_so_o_nome() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            script_da_linha(&a(&["cmd.exe", "/c", r#""C:\Users\x\Desktop\android_launcher.bat" segredo"#])),
            None // aspas com argumento grudado: não adivinha
        );
        assert_eq!(
            script_da_linha(&a(&["cmd.exe", "/c", r"C:\Users\x\Desktop\android_launcher.bat", "--senha", "abc"])),
            Some(("android_launcher.bat".into(), "area_de_trabalho"))
        );
        assert_eq!(
            script_da_linha(&a(&["pythonw.exe", r"C:\Projetos\univo-sync\scripts\telemetria.py", "coletar"])),
            Some(("telemetria.py".into(), "projetos"))
        );
        assert_eq!(script_da_linha(&a(&["powershell.exe", "-NoProfile", "-Command", "Get-Date"])), None);
        assert_eq!(script_da_linha(&a(&["python.exe", r"C:\x\maria@escola.py"])), None);
        assert!(eh_interpretador("pythonw.exe") && eh_interpretador("python3.14.exe") && !eh_interpretador("msedge.exe"));
    }

    fn p(pid: u32, pai: Option<u32>, nome: &str, cpu: f64) -> InfoProc {
        InfoProc { pid, pai, nome: nome.into(), cpu_pct: cpu, script: None, ram_b: 0, cpu_ms: 0 }
    }

    #[test]
    fn deltas_ignoram_chave_nova_e_contador_que_voltou() {
        let antes = HashMap::from([("eth".to_string(), (1000, 500)), ("wifi".to_string(), (5000, 100))]);
        let agora = HashMap::from([
            ("eth".to_string(), (3048, 1524)),  // +2048, +1024
            ("wifi".to_string(), (10, 100)),    // voltou: 0
            ("nova".to_string(), (9_999_999, 9)), // apareceu agora: não conta
        ]);
        assert_eq!(soma_deltas(&antes, &agora), (2048, 1024));
        assert_eq!(taxa_kbs(20_480, 10.0), Some(2.0));
        assert_eq!(taxa_kbs(100, 0.0), None);
        assert!(eh_loopback("Loopback Pseudo-Interface 1"));
        assert!(!eh_loopback("Ethernet"));
    }

    #[test]
    fn sistema_primeira_e_segunda_leitura() {
        let mut n = NumerosSistema {
            ram_usada_b: 8 * 1024 * 1024 * 1024,
            ram_disponivel_b: 4 * 1024 * 1024 * 1024,
            swap_usada_b: 512 * 1024 * 1024,
            processos: 250,
            ligado_s: Some(7200),
            tel_ram_b: Some(12 * 1024 * 1024),
            ..Default::default()
        };
        let r = registros_sistema(&n);
        // 1ª leitura: sem CPU, rede nem disco (nada para comparar)
        assert_eq!(
            chaves(&r),
            ["ram.usada_mb", "ram.disponivel_mb", "swap.usada_mb", "proc.total", "sistema.ligado_h", "tel.ram_mb"]
        );
        assert_eq!(valor_de(&r, "ram.usada_mb"), 8192.0);
        assert_eq!(valor_de(&r, "sistema.ligado_h"), 2.0);
        n.cpu_total_pct = Some(23.5);
        n.nucleo_max_pct = Some(140.0); // valor estranho é limitado a 100
        n.rede = Some((102_400, 10_240, 10.0));
        n.disco = Some((0, 51_200, 10.0));
        n.tel_cpu_pct = Some(0.12);
        let r = registros_sistema(&n);
        assert_eq!(r.len(), 13);
        assert_eq!(valor_de(&r, "cpu.nucleo_max_pct"), 100.0);
        assert_eq!(valor_de(&r, "rede.rx_kbs"), 10.0);
        assert_eq!(valor_de(&r, "rede.tx_kbs"), 1.0);
        assert_eq!(valor_de(&r, "disco.escrita_kbs"), 5.0);
        assert_eq!(valor_de(&r, "tel.cpu_pct"), 0.12);
        for c in chaves(&r) {
            assert!(privacidade::chave_valida(&c), "{c}");
        }
    }

    #[test]
    fn processos_novos_com_pai_console_e_limite() {
        let vistos: HashSet<(u32, String)> =
            [(4, "explorer.exe".to_string()), (8, "svchost.exe".to_string()), (9, "chrome.exe".to_string())].into();
        let procs = vec![
            p(0, None, "System Idle Process", 0.0),
            p(4, None, "explorer.exe", 1.0),
            p(8, Some(1), "svchost.exe", 0.0),
            p(9, Some(4), "notepad.exe", 0.0), // pid reaproveitado com outro nome: é novo
            p(20, Some(4), "cmd.exe", 0.0),
            p(21, Some(20), "conhost.exe", 0.0),
            p(22, Some(999), "PYTHON.EXE", 0.0),
        ];
        let r = eventos_processos_novos(&vistos, &procs, 60);
        assert_eq!(r.len(), 4);
        let detalhes: Vec<serde_json::Value> = r
            .iter()
            .map(|x| match x {
                Registro::Evento { tipo, detalhe, .. } => {
                    assert_eq!(tipo, "processo_novo");
                    assert!(privacidade::detalhe_seguro(detalhe));
                    detalhe.clone()
                }
                _ => panic!("esperava evento"),
            })
            .collect();
        assert_eq!(detalhes[0], serde_json::json!({"processo": "notepad.exe", "pai": "explorer.exe", "pid": 9, "console": false}));
        assert_eq!(detalhes[1]["console"], true);
        assert_eq!(detalhes[2]["pai"], "cmd.exe");
        assert_eq!(detalhes[3], serde_json::json!({"processo": "PYTHON.EXE", "pai": "(encerrado)", "pid": 22, "console": true}));
        assert_eq!(eventos_processos_novos(&vistos, &procs, 2).len(), 2);
        assert!(eventos_processos_novos(&vistos, &procs, 0).is_empty());
    }

    #[test]
    fn top_cpu_tres_maiores_sem_o_ocioso() {
        let procs =
            vec![p(0, None, "Idle", 90.0), p(1, None, "a.exe", 2.04), p(2, None, "b.exe", 30.0), p(3, None, "c.exe", 5.0), p(4, None, "d.exe", 1.0)];
        let Some(Registro::Evento { tipo, detalhe, .. }) = evento_top_cpu(&procs) else { panic!("sem evento") };
        assert_eq!(tipo, "top_cpu");
        assert_eq!(detalhe, serde_json::json!({"p1": "b.exe", "c1": 30.0, "p2": "c.exe", "c2": 5.0, "p3": "a.exe", "c3": 2.0}));
        assert!(privacidade::detalhe_seguro(&detalhe));
        assert!(evento_top_cpu(&[p(0, None, "Idle", 1.0)]).is_none());
        let um = evento_top_cpu(&[p(7, None, "x.exe", 1.0)]);
        assert!(matches!(um, Some(Registro::Evento { detalhe, .. }) if detalhe.as_object().map(|m| m.len()) == Some(2)));
    }

    #[test]
    fn frente_ativo_ocioso_e_troca() {
        let dois = Duration::from_secs(2);
        assert_eq!(segundos_uso(None, dois), 2.0);
        assert_eq!(segundos_uso(Some(Duration::from_millis(2200)), dois), 2.2);
        assert_eq!(segundos_uso(Some(Duration::from_secs(3600)), dois), 4.0); // PC dormiu: não conta 1 h
        // ativo, primeira coleta: sem evento
        let r = registros_frente("firefox.exe", None, Some(1500), 2.0);
        assert_eq!(valor_de(&r, "entrada.ocioso_s"), 1.5);
        assert!(r.iter().any(|x| matches!(x, Registro::UsoApp { app, segundos, .. } if app == "firefox.exe" && *segundos == 2.0)));
        assert_eq!(r.len(), 2);
        // trocou de app: evento com o anterior
        let r = registros_frente("Code.exe", Some("firefox.exe"), Some(0), 2.0);
        assert!(r.iter().any(|x| matches!(x, Registro::Evento { tipo, detalhe, .. }
            if tipo == "app_frente" && *detalhe == serde_json::json!({"app": "Code.exe", "anterior": "firefox.exe"}))));
        // 3 min sem entrada: o tempo vai para "(ocioso)"; mesmo app, sem evento
        let r = registros_frente("Code.exe", Some("Code.exe"), Some(180_000), 2.0);
        assert!(r.iter().any(|x| matches!(x, Registro::UsoApp { app, .. } if app == "(ocioso)")));
        assert!(!r.iter().any(|x| matches!(x, Registro::Evento { .. })));
        // Windows não respondeu o tempo ocioso: conta como ativo e não grava o valor
        let r = registros_frente("obs64.exe", None, None, 2.0);
        assert_eq!(r.len(), 1);
    }

    #[test]
    fn pdh_gpu_memoria_e_temperatura() {
        let gpu = vec![
            ("pid_100_luid_0x00000000_0x0000D1B2_phys_0_eng_0_engtype_3D".to_string(), 20.0),
            ("pid_200_luid_0x00000000_0x0000D1B2_phys_0_eng_0_engtype_3D".to_string(), 15.5),
            ("pid_100_luid_0x00000000_0x0000D1B2_phys_0_eng_3_engtype_VideoDecode".to_string(), 30.0),
            ("pid_300_luid_0x00000000_0x0000D1B2_phys_0_eng_1_engtype_Copy".to_string(), 1.0),
            ("instancia_sem_tipo".to_string(), 99.0),
        ];
        assert_eq!(tipo_engine("x_engtype_Copy"), Some("Copy"));
        assert_eq!(tipo_engine("x_engtype_"), None);
        assert_eq!(gpu_uso_pct(&gpu), Some(35.5));
        assert_eq!(gpu_uso_pct(&[("a_engtype_3D".into(), 80.0), ("b_engtype_3D".into(), 70.0)]), Some(100.0));
        assert_eq!(gpu_uso_pct(&[]), None);
        let ded = vec![("luid_0x0_0x1_phys_0".to_string(), 1_073_741_824.0), ("luid_0x0_0x2_phys_0".to_string(), 524_288.0)];
        assert_eq!(soma_mb(&ded), Some(1024.5));
        let temp = vec![("\\_TZ.TZ00".to_string(), 0.0), ("\\_TZ.TZ01".to_string(), 318.15), ("\\_TZ.TZ02".to_string(), 333.15)];
        assert_eq!(temp_max_c(&temp).map(arred1), Some(60.0));
        assert_eq!(temp_max_c(&[("z".into(), 0.0)]), None); // VM sem sensor: nada, sem erro
        let r = registros_pdh(&gpu, &ded, &[], &temp);
        assert_eq!(chaves(&r), ["gpu.uso_pct", "gpu.mem_dedicada_mb", "temp.zona_max_c"]);
        assert!(registros_pdh(&[], &[], &[], &[]).is_empty());
    }

    #[test]
    fn console_por_nome() {
        assert!(eh_console("powershell.exe"));
        assert!(eh_console("Pwsh.EXE"));
        assert!(eh_console("bash"));
        assert!(!eh_console("chrome.exe"));
        assert!(!eh_console("cmdagent.exe"));
    }
}
