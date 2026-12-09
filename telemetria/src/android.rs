//! Fontes do celular pelo adb do PC (ver docs/DESENHO.md, seção "Celular").
//!
//! Regras desta parte (pedido do Rafael, 29/11/2026):
//! - todo `adb` sai com `-s serial`, sem janela (`CREATE_NO_WINDOW`), com tempo limite de 10 s (o processo é morto)
//!   e saída limitada; o texto de cada `adb shell` passa por `so_leitura` antes de rodar (nada de am, input, pm,
//!   settings, svc, reboot, rm, redirecionamento `>` ou crase);
//! - só números e nomes de pacote saem daqui: o SSID/MAC do Wi-Fi é cortado no próprio aparelho (`grep -o RSSI`),
//!   título de janela vira "(sistema)" quando não parece pacote;
//! - toque: a coordenada crua fica só dentro do `Rastreador` e vira célula da grade 6x12; com teclado aberto,
//!   bloqueio, tela apagada ou estado com mais de 6 s, o toque é descartado (só soma `toques.descartados`).

use crate::coleta::{Fonte, Registro};
use crate::privacidade;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const LIMITE_ADB: Duration = Duration::from_secs(10);
const LIMITE_SAIDA: u64 = 1 << 20;
const LIMITE_SAIDA_SENSORES: u64 = 4 << 20;
/// Estado da tela mais velho que isso não autoriza gravar toque.
const ESTADO_MAX: Duration = Duration::from_secs(6);
/// Cada `getevent` dura no máximo isso no aparelho (se o PC cair, o adb órfão some sozinho).
const JANELA_GETEVENT_S: u64 = 60;
const COLUNAS: u32 = 6;
const LINHAS: u32 = 12;

// ---------------------------------------------------------------------------------------------------------------
// adb: só leitura, sem janela, com tempo limite
// ---------------------------------------------------------------------------------------------------------------

/// Primeiras palavras aceitas em cada pedaço de um `adb shell` (o resto é recusado antes de rodar).
// getprop (29/11/2026): só LÊ propriedades (quem grava é o setprop, que segue fora); serve para conferir o ro.serialno
// de quem responde na 5555 pela rede local ou pelo gateway antes de tratá-lo como o A12
// 06/12/2026: + df (so le o espaco livre). awk NAO: o `system()` dele rodaria comando de dentro das aspas, que a trava ignora.
const PERMITIDOS: &[&str] = &["dumpsys", "cat", "head", "tail", "grep", "echo", "wc", "cut", "getevent", "timeout", "[", "true", "ls", "getprop", "df"];

/// O texto do `adb shell` só tem comandos de leitura? Separa por `;`, `|`, `&&`, `||`, `$(` e confere a 1ª palavra
/// de cada pedaço (atribuição `n=...` também vale). Recusa `>` (escrita em arquivo) e crase.
pub fn so_leitura(script: &str) -> bool {
    if script.contains('>') || script.contains('`') {
        return false;
    }
    // o que está entre aspas simples é texto puro no shell (padrão do grep): sai da conferência; aspas sem par = recusa
    let mut fora_aspas = String::with_capacity(script.len());
    let mut dentro = false;
    for c in script.chars() {
        if c == '\'' {
            dentro = !dentro;
            fora_aspas.push_str(if dentro { "'" } else { "x'" });
        } else if !dentro {
            fora_aspas.push(c);
        }
    }
    if dentro {
        return false;
    }
    let script = fora_aspas.as_str();
    let trocado = script.replace("&&", ";").replace("||", ";").replace("$(", ";").replace(['|', '\n', '(', ')'], ";");
    trocado.split(';').all(|pedaco| {
        let mut palavras = pedaco.split_whitespace();
        let Some(primeira) = palavras.next() else { return true };
        let atribuicao = primeira
            .split_once('=')
            .map(|(nome, _)| !nome.is_empty() && nome.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
            .unwrap_or(false);
        let ok = atribuicao || PERMITIDOS.contains(&primeira);
        if primeira == "logcat" {
            return logcat_seguro(palavras);
        }
        // 09/12/2026: única escrita aceita = matar o `getevent` órfão que sobra quando a sessão do adb morre (o `timeout`
        // morre, o filho fica até o próximo toque). Nome exato (-x), nada além disso.
        if primeira == "pkill" {
            return palavras.collect::<Vec<_>>() == ["-x", "getevent"];
        }
        // `timeout N cmd`: o comando de dentro também precisa ser permitido
        if primeira == "timeout" {
            let _n = palavras.next();
            return match palavras.next() {
                Some("logcat") => logcat_seguro(palavras),
                Some(c) => PERMITIDOS.contains(&c) && c != "timeout",
                None => false,
            };
        }
        ok
    })
}

/// `logcat` só de LEITURA (01/12/2026): exige `-d` (despeja e sai) e aceita só uma lista fechada de opções; `-c`
/// (apaga o log), `-G`/`-P` (mudam o buffer), `-f` (grava arquivo) e texto entre aspas (que esconderia um `-c`) recusados.
pub fn logcat_seguro<'a>(args: impl Iterator<Item = &'a str>) -> bool {
    const OPCOES: &[&str] = &["-d", "-v", "epoch", "-b", "-t"];
    const BUFFERS: &[&str] = &["crash", "main", "system", "events"];
    let mut tem_d = false;
    for a in args {
        tem_d |= a == "-d";
        let numero = !a.is_empty() && a.chars().all(|c| c.is_ascii_digit() || c == '.');
        let buffers = a.split(',').all(|b| BUFFERS.contains(&b));
        if !(OPCOES.contains(&a) || numero || buffers) {
            return false;
        }
    }
    tem_d
}

fn comando_adb(serial: &str) -> Command {
    let mut c = Command::new("adb");
    if !serial.is_empty() {
        c.arg("-s").arg(serial);
    }
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: nenhuma janela pisca
    }
    c
}

fn encerrar(filho: &mut Child) {
    if let Ok(None) = filho.try_wait() {
        let _ = filho.kill();
    }
    let _ = filho.wait();
}

/// Roda `adb -s serial <args>` com tempo limite de 10 s e saída limitada a `limite` bytes. Privada: quem chama de
/// fora usa `adb_shell` (que passa por `so_leitura`) ou `aparelho_presente`.
fn adb(serial: &str, args: &[&str], limite: u64) -> Result<String, String> {
    adb_bruto(serial, args, limite).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// Igual ao `adb`, mas devolve os bytes crus (o spool conta deslocamento em bytes: a troca por U+FFFD desalinharia).
fn adb_bruto(serial: &str, args: &[&str], limite: u64) -> Result<Vec<u8>, String> {
    let mut filho = comando_adb(serial).args(args).spawn().map_err(|e| format!("adb não iniciou: {e}"))?;
    let Some(saida) = filho.stdout.take() else {
        encerrar(&mut filho);
        return Err("adb sem saída".into());
    };
    let (tx, rx) = mpsc::channel();
    let leitor = std::thread::Builder::new().name("adb-leitura".into()).spawn(move || {
        let mut buf = Vec::new();
        let r = saida.take(limite).read_to_end(&mut buf);
        let _ = tx.send(r.map(|_| buf));
    });
    if leitor.is_err() {
        encerrar(&mut filho);
        return Err("não criou a thread de leitura".into());
    }
    let resultado = rx.recv_timeout(LIMITE_ADB);
    // terminou de ler: dá até 2 s para o adb sair; senão (ou se estourou o tempo), mata
    let prazo = Instant::now() + Duration::from_secs(2);
    while resultado.is_ok() && Instant::now() < prazo {
        match filho.try_wait() {
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            _ => break,
        }
    }
    encerrar(&mut filho);
    match resultado {
        Ok(Ok(buf)) => Ok(buf),
        Ok(Err(e)) => Err(format!("leitura do adb: {e}")),
        Err(_) => Err("adb passou de 10 s (processo morto)".into()),
    }
}

/// `adb shell` só de leitura; o texto termina com `echo @@fim` e a saída precisa trazê-lo (senão: aparelho fora).
fn adb_shell(serial: &str, script: &str, limite: u64) -> Result<String, String> {
    if !so_leitura(script) {
        return Err("comando recusado: não é só leitura".into());
    }
    let txt = adb(serial, &["shell", script], limite)?;
    if !txt.contains("@@fim") {
        return Err("saída incompleta (celular fora do cabo ou da depuração?)".into());
    }
    Ok(txt)
}

// =====================================================================================================================
// Ligação com o celular: cabo > DMZ > Tailscale (29/11/2026, pedido do Rafael: "pode conectar no adb via depuração DMZ
// e Wi-Fi"). É a MESMA escolha do `adb-remoto.py garantir` da casa-mãe (C:\Android Embeeded\scripts): assim nunca ficam
// dois aparelhos no adb (os scripts de lá chamam `adb` sem -s). Com o cabo, a conexão de rede do mesmo celular é solta.
// Pela rede só com o celular em Wi-Fi ou Ethernet (o getevent contínuo não gasta a franquia de dados móveis).
// =====================================================================================================================

const PORTA_REDE: u16 = 5555;
/// A12 no hub da porta DMZ do FortiGate (a regra 2 libera a 5555 só para o PC).
const IP_DMZ: &str = "IP_DO_CELULAR";
/// IP do A12 na tailnet em 05/11 (vale o que a Tailscale disser agora).
const IP_TAILNET_RESERVA: &str = "100.64.0.2";
const SCRIPT_REDE_LOCAL: &str = "dumpsys connectivity | grep -o -E 'ni[{](WIFI|ETHERNET) CONNECTED' | head -n 1; echo @@fim";

/// Linhas do `adb devices` -> (serial, estado).
pub fn parse_devices(txt: &str) -> Vec<(String, String)> {
    txt.lines()
        .skip(1)
        .filter_map(|l| l.split_once('\t'))
        .map(|(s, e)| (s.trim().to_string(), e.trim().to_string()))
        .filter(|(s, _)| !s.is_empty())
        .collect()
}

/// IP do A12 na tailnet pelo `tailscale status --json` (HostName/DNSName com "samsung-a12").
pub fn ip_da_tailnet(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    v.get("Peer")?.as_object()?.values().find_map(|par| {
        let nome = format!(
            "{}{}",
            par.get("HostName").and_then(Value::as_str).unwrap_or(""),
            par.get("DNSName").and_then(Value::as_str).unwrap_or("")
        )
        .to_ascii_lowercase();
        // 09/12/2026: depois do root o aparelho voltou à tailnet como "galaxy-a12" e o coletor perdia o celular fora de
        // casa (procurava só "samsung-a12"); o "a12-cofre" é outro nó (Vaultwarden) e não serve ao adb
        if !(nome.contains("samsung-a12") || nome.contains("galaxy-a12")) || nome.contains("cofre") {
            return None;
        }
        par.get("TailscaleIPs")?.as_array()?.iter().filter_map(Value::as_str).find(|i| i.starts_with("100.")).map(str::to_string)
    })
}

fn porta_aberta(ip: &str) -> bool {
    let Ok(end) = format!("{ip}:{PORTA_REDE}").parse::<std::net::SocketAddr>() else { return false };
    std::net::TcpStream::connect_timeout(&end, Duration::from_millis(400)).is_ok()
}

/// 30/11/2026 (Linux): com a Tailscale SEM root (parise-linux/scripts/tailscale-usuario.sh) o PC não tem a tailscale0;
/// o serviço repasse-tailnet leva 127.0.100.1:5555 ao A12 pela tailnet (o mesmo do adb-remoto.py).
const IP_REPASSE: &str = "127.0.100.1";

fn tailscale_sem_root() -> bool {
    if cfg!(windows) || std::path::Path::new("/run/tailscale/tailscaled.sock").exists() {
        return false;
    }
    let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_default();
    !dir.is_empty() && std::path::Path::new(&dir).join("tailscale-usuario/tailscaled.sock").exists()
}

fn tailnet_agora() -> String {
    if tailscale_sem_root() {
        return IP_REPASSE.into();
    }
    let mut c = Command::new("tailscale");
    c.args(["status", "--json"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let Ok(mut filho) = c.spawn() else { return IP_TAILNET_RESERVA.into() };
    let mut txt = String::new();
    if let Some(mut o) = filho.stdout.take() {
        let _ = (&mut o).take(4 << 20).read_to_string(&mut txt);
    }
    encerrar(&mut filho);
    ip_da_tailnet(&txt).unwrap_or_else(|| IP_TAILNET_RESERVA.into())
}

/// Nome da via para os eventos e o resumo (o número vai em `adb.via`).
pub fn nome_via(v: u8) -> &'static str {
    match v {
        0 => "cabo",
        1 => "dmz",
        2 => "tailscale",
        3 => "rede-local",
        4 => "gateway",
        _ => "?",
    }
}

/// IPs locais do celular (Wi-Fi, hotspot, PAN) que o `adb-remoto.py` aprende quando ele está ligado (ficam só no PC,
/// nunca vão para a telemetria): o mesmo arquivo para os dois escolherem a mesma via.
fn enderecos_aprendidos() -> Vec<String> {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_default();
    std::fs::read_to_string(std::path::Path::new(&base).join("univo-telemetria").join("a12-enderecos.txt"))
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && l.split('.').count() == 4 && l.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .take(4)
        .map(str::to_string)
        .collect()
}

/// Gateways padrão do PC (`route print -4`): no hotspot, no Bluetooth/PAN ou na ancoragem do celular, o gateway é o
/// próprio celular. Pura (testada).
pub fn gateways_do_pc(txt: &str) -> Vec<String> {
    let mut gws: Vec<String> = Vec::new();
    for l in txt.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        if p.len() >= 4 && p[0] == "0.0.0.0" && p[1] == "0.0.0.0" && p[2].split('.').count() == 4
            && p[2].chars().all(|c| c.is_ascii_digit() || c == '.') && !gws.iter().any(|g| g == p[2])
        {
            gws.push(p[2].to_string());
        }
    }
    gws
}

/// Gateways padrão no Linux (`ip -4 route show default`: "default via X dev Y ..."). Pura (testada). 30/11/2026.
pub fn gateways_do_pc_linux(txt: &str) -> Vec<String> {
    let mut gws: Vec<String> = Vec::new();
    for l in txt.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        if p.len() >= 3 && p[0] == "default" && p[1] == "via" && p[2].split('.').count() == 4
            && p[2].chars().all(|c| c.is_ascii_digit() || c == '.') && !gws.iter().any(|g| g == p[2])
        {
            gws.push(p[2].to_string());
        }
    }
    gws
}

fn gateways() -> Vec<String> {
    let linux = cfg!(not(windows));
    let mut c = Command::new(if linux { "ip" } else { "route" });
    if linux {
        c.args(["-4", "route", "show", "default"]);
    } else {
        c.args(["print", "-4"]);
    }
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let Ok(mut filho) = c.spawn() else { return Vec::new() };
    let mut txt = String::new();
    if let Some(mut o) = filho.stdout.take() {
        let _ = (&mut o).take(256 << 10).read_to_string(&mut txt);
    }
    encerrar(&mut filho);
    if linux { gateways_do_pc_linux(&txt) } else { gateways_do_pc(&txt) }
}

/// Por QUALQUER via, o PC alcança o SSH (8022) e o servidor do celular (20129) em 127.0.0.1 do PC (adb forward, só o PC
/// enxerga); a volta para a ponte do PC (20140, adb reverse: escuta em todas as interfaces do celular) só pelo cabo e
/// pela DMZ. Refeito quando a via muda e de 10 em 10 min (o forward some quando o servidor do adb reinicia).
fn manter_pontes(comp: &Compartilhado, alvo: &str, via: u8) {
    {
        let g = comp.pontes_em.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((a, t)) = &*g {
            if a == alvo && t.elapsed() < Duration::from_secs(600) {
                return;
            }
        }
    }
    for p in ["tcp:8022", "tcp:20129"] {
        let _ = adb(alvo, &["forward", p, p], 4096);
    }
    // 29/11/2026 (revisão do ordoc-1a): a volta para a ponte do PC é a 20140, a ÚNICA porta que responde ao
    // /saude?desafio. A 20130 também está publicada na tailnet (tailscale serve), então um app no celular podia repassar
    // o desafio ao PC pela Tailscale e devolver a prova certa. Os reverses antigos (20130, e a 20132, que é do OmniRoute e não
    // da ponte: levava o celular ao OmniRoute) saem sempre.
    for velha in ["tcp:20130", "tcp:20132"] {
        let _ = adb(alvo, &["reverse", "--remove", velha], 4096);
    }
    if via <= 1 {
        let _ = adb(alvo, &["reverse", "tcp:20140", "tcp:20140"], 4096);
    } else {
        let _ = adb(alvo, &["reverse", "--remove", "tcp:20140"], 4096);
    }
    *comp.pontes_em.lock().unwrap_or_else(|e| e.into_inner()) = Some((alvo.to_string(), Instant::now()));
}

/// Onde o celular está agora e por qual via: cabo (0) > DMZ (1) > rede local (3) > gateway (4) > Tailscale (2), a MESMA
/// ordem do `adb-remoto.py garantir`; as 4 primeiras funcionam sem internet. Err = fora (com o motivo).
fn escolher_ligacao(comp: &Compartilhado) -> Result<(), String> {
    let lista = parse_devices(&adb("", &["devices"], 64 * 1024)?);
    let tem = |s: &str| lista.iter().any(|(x, e)| x == s && e == "device");
    let mut cands: Vec<(String, u8)> = vec![(IP_DMZ.to_string(), 1)];
    cands.extend(enderecos_aprendidos().into_iter().filter(|i| i != IP_DMZ).map(|i| (i, 3)));
    // gateways que já foram a via deste celular: só entram em `cands` na rodada em que são escolhidos, então sem esta
    // lista a conexão velha por eles não era solta na troca e ficavam 2 aparelhos no adb
    let vistos: Vec<String> = comp.gw_vistos.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let do_celular = |s: &str, cands: &[(String, u8)]| {
        s.strip_suffix(":5555").is_some_and(|ip| {
            ip.starts_with("100.") || ip == IP_REPASSE || cands.iter().any(|(c, _)| c == ip) || vistos.iter().any(|v| v == ip)
        })
    };
    if tem(&comp.serial_usb) {
        // cabo: solta as conexões de rede deste celular, como o garantir da casa-mãe
        for (x, _) in &lista {
            if do_celular(x, &cands) {
                let _ = adb("", &["disconnect", x], 4096);
            }
        }
        comp.trocar_alvo(&comp.serial_usb, 0);
        manter_pontes(comp, &comp.serial_usb, 0);
        comp.voltou();
        return Ok(());
    }
    let mut escolha = cands.iter().find(|(ip, _)| porta_aberta(ip)).cloned();
    if escolha.is_none() {
        // hotspot / Bluetooth / ancoragem: só se nada acima respondeu (o `route print` custa um processo)
        for g in gateways() {
            if !cands.iter().any(|(c, _)| *c == g) && porta_aberta(&g) {
                cands.push((g.clone(), 4));
                {
                    let mut v = comp.gw_vistos.lock().unwrap_or_else(|e| e.into_inner());
                    if !v.contains(&g) {
                        if v.len() >= 8 {
                            v.remove(0);
                        }
                        v.push(g.clone());
                    }
                }
                escolha = Some((g, 4));
                break;
            }
        }
    }
    let (ip, via) = match escolha {
        Some(x) => x,
        None => {
            let ip = {
                let mut g = comp.tailnet.lock().unwrap_or_else(|e| e.into_inner());
                if g.1.is_none_or(|t: Instant| t.elapsed() > Duration::from_secs(600)) {
                    *g = (tailnet_agora(), Some(Instant::now()));
                }
                g.0.clone()
            };
            if !porta_aberta(&ip) {
                comp.caiu("fora");
                return Err("celular fora (sem cabo; a 5555 não responde pela DMZ, rede local, hotspot/Bluetooth nem Tailscale)".into());
            }
            (ip, 2)
        }
    };
    let alvo = format!("{ip}:{PORTA_REDE}");
    // nunca dois aparelhos no adb: solta as outras conexões de rede deste celular
    for (x, _) in &lista {
        if x != &alvo && do_celular(x, &cands) {
            let _ = adb("", &["disconnect", x], 4096);
        }
    }
    let novo = !tem(&alvo);
    if novo {
        let _ = adb("", &["connect", &alvo], 4096);
        // conexão nova = transporte novo: o adb apagou os forward/reverse da anterior, mesmo se o alvo é o mesmo
        *comp.pontes_em.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    // rede local e gateway aceitam qualquer um com a 5555 aberta: antes de trocar, confere que é ESTE celular
    // (ro.serialno = o serial do cabo; conferido no A12 em 29/11), senão a telemetria e o SSH iriam para outro aparelho
    if (via == 3 || via == 4) && (novo || comp.alvo() != alvo) {
        let e_ele = adb_shell(&alvo, "getprop ro.serialno; echo @@fim", 4096)
            .map(|t| t.lines().any(|l| l.trim() == comp.serial_usb))
            .unwrap_or(false);
        if !e_ele {
            if novo {
                let _ = adb("", &["disconnect", &alvo], 4096);
            }
            comp.caiu("outro_aparelho");
            // sem o IP na mensagem: os endereços locais do celular ficam só no PC, nunca vão para a telemetria
            return Err(format!("a 5555 da via {} responde, mas não é o celular (ro.serialno diferente): ignorado", nome_via(via)));
        }
    }
    // DMZ, rede local e gateway: rede de casa ou do próprio celular, sem franquia. Tailscale: só se o celular estiver em
    // Wi-Fi ou Ethernet (nos dados móveis a telemetria pausa; a ligação sob demanda do adb-remoto.py continua valendo).
    let conferir = if via != 2 { Ok("CONNECTED @@fim".to_string()) } else { adb_shell(&alvo, SCRIPT_REDE_LOCAL, 4096) };
    match conferir {
        Ok(t) if t.contains("CONNECTED") => {
            comp.trocar_alvo(&alvo, via);
            manter_pontes(comp, &alvo, via);
            comp.voltou();
            Ok(())
        }
        Ok(_) => {
            if novo {
                let _ = adb("", &["disconnect", &alvo], 4096);
            }
            comp.caiu("dados_moveis");
            Err("celular só nos dados móveis: telemetria pela rede pausada (não gasta a franquia)".into())
        }
        Err(e) => {
            if novo {
                let _ = adb("", &["disconnect", &alvo], 4096);
            }
            comp.caiu("fora");
            Err(format!("celular fora ({e})"))
        }
    }
}

/// Checagem barata: `adb get-state` responde "device"?
fn aparelho_presente(serial: &str) -> bool {
    adb(serial, &["get-state"], 256).map(|s| s.trim() == "device").unwrap_or(false)
}

// ---------------------------------------------------------------------------------------------------------------
// Parsers puros (testados com saídas fictícias)
// ---------------------------------------------------------------------------------------------------------------

/// Nome saneado para chave: minúsculas, dígitos e `_`, no máximo `max` caracteres.
pub fn saneado(nome: &str, max: usize) -> String {
    let mut s = String::new();
    let mut ult_sub = true;
    for c in nome.chars() {
        if s.len() >= max {
            break;
        }
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
            ult_sub = false;
        } else if !ult_sub {
            s.push('_');
            ult_sub = true;
        }
    }
    s.trim_matches('_').to_string()
}

/// Trecho de `txt` entre `@@nome` e o próximo `@@`.
pub fn secao<'a>(txt: &'a str, nome: &str) -> &'a str {
    let marca = format!("@@{nome}\n");
    let marca_crlf = format!("@@{nome}\r\n");
    let inicio = txt.find(&marca).map(|i| i + marca.len()).or_else(|| txt.find(&marca_crlf).map(|i| i + marca_crlf.len()));
    let Some(i) = inicio else { return "" };
    let resto = &txt[i..];
    let fim = resto.find("\n@@").map(|f| f + 1).unwrap_or(resto.len());
    &resto[..fim]
}

/// Valor depois de `chave` até vírgula, `}` ou espaço (ex.: `mValue=27.8`).
fn campo<'a>(txt: &'a str, chave: &str) -> Option<&'a str> {
    let i = txt.find(chave)? + chave.len();
    let resto = &txt[i..];
    let fim = resto.find(|c: char| c == ',' || c == '}' || c.is_whitespace()).unwrap_or(resto.len());
    Some(&resto[..fim])
}

#[derive(Debug, Default, PartialEq)]
pub struct Bateria {
    pub nivel_pct: Option<f64>,
    pub temp_c: Option<f64>,
    pub tensao_v: Option<f64>,
    /// ligado na energia (AC/USB/sem fio) ou status 2 (carregando)
    pub carregando: Option<bool>,
}

/// `dumpsys battery`: vale a 1ª ocorrência de cada campo (o Samsung repete alguns mais abaixo).
pub fn parse_bateria(txt: &str) -> Bateria {
    let mut campos: Vec<(String, String)> = Vec::new();
    for l in txt.lines() {
        if let Some((k, v)) = l.trim().split_once(':') {
            let k = k.trim();
            if !campos.iter().any(|(c, _)| c == k) {
                campos.push((k.to_string(), v.trim().to_string()));
            }
        }
    }
    let texto = |k: &str| campos.iter().find(|(c, _)| c == k).map(|(_, v)| v.as_str());
    let num = |k: &str| texto(k).and_then(|v| v.parse::<f64>().ok());
    let escala = num("scale").filter(|s| *s > 0.0).unwrap_or(100.0);
    let fontes = ["AC powered", "USB powered", "Wireless powered"];
    let algum = fontes.iter().any(|f| texto(f).is_some()) || texto("status").is_some();
    let ligado = fontes.iter().any(|f| texto(f) == Some("true"));
    Bateria {
        nivel_pct: num("level").map(|l| l * 100.0 / escala),
        temp_c: num("temperature").map(|t| t / 10.0),
        tensao_v: num("voltage").map(|v| if v > 100.0 { v / 1000.0 } else { v }),
        carregando: if algum { Some(ligado || num("status") == Some(2.0)) } else { None },
    }
}

/// `dumpsys thermalservice`: linhas `Temperature{mValue=27.8, mType=0, mName=AP, ...}` -> (nome saneado, °C).
/// Zero ou absurdo (sensor ausente, ex.: SUBBAT/USB = 0.0) fica de fora.
pub fn parse_termicas(txt: &str) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    for l in txt.lines() {
        let Some(i) = l.find("Temperature{") else { continue };
        let corpo = &l[i..];
        let valor = campo(corpo, "mValue=").and_then(|v| v.parse::<f64>().ok());
        let nome = campo(corpo, "mName=").map(|n| saneado(n, 40));
        if let (Some(v), Some(n)) = (valor, nome) {
            if v > 0.0 && v < 150.0 && !n.is_empty() {
                match out.iter_mut().find(|e| e.0 == n) {
                    Some(e) => e.1 = v,
                    None => out.push((n, v)),
                }
            }
        }
    }
    out
}

/// 1ª linha de `/proc/stat` -> (total, ocioso = idle + iowait), em jiffies.
pub fn parse_stat_cpu(txt: &str) -> Option<(u64, u64)> {
    let l = txt.lines().find(|l| l.starts_with("cpu "))?;
    let nums: Vec<u64> = l.split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
    if nums.len() < 4 {
        return None;
    }
    let total = nums.iter().fold(0u64, |a, b| a.saturating_add(*b));
    Some((total, nums[3].saturating_add(nums.get(4).copied().unwrap_or(0))))
}

/// % de CPU ocupada entre duas leituras do /proc/stat.
pub fn cpu_pct(antes: (u64, u64), agora: (u64, u64)) -> Option<f64> {
    let dt = agora.0.checked_sub(antes.0)?;
    let di = agora.1.checked_sub(antes.1)?;
    if dt == 0 {
        return None;
    }
    Some((dt - di.min(dt)) as f64 * 100.0 / dt as f64)
}

/// `/proc/net/dev` -> (bytes recebidos, enviados), somando as interfaces reais (sem lo, túnel da VPN nem dummy,
/// que contariam o mesmo tráfego duas vezes).
pub fn parse_net_dev(txt: &str) -> Option<(u64, u64)> {
    let (mut rx, mut tx, mut achou) = (0u64, 0u64, false);
    for l in txt.lines() {
        let Some((nome, resto)) = l.split_once(':') else { continue };
        let nome = nome.trim();
        if nome.is_empty() || nome.contains(' ') || nome.contains('|') {
            continue;
        }
        let c: Vec<u64> = resto.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if c.len() < 9 {
            continue;
        }
        achou = true;
        let virtual_ = nome == "lo" || ["tun", "dummy", "ip6tnl", "sit", "ip_vti", "ip6_vti", "tunl"].iter().any(|p| nome.starts_with(p));
        if !virtual_ {
            rx = rx.saturating_add(c[0]);
            tx = tx.saturating_add(c[8]);
        }
    }
    achou.then_some((rx, tx))
}

/// `MemAvailable:` de /proc/meminfo, em MB.
pub fn parse_meminfo_disponivel_mb(txt: &str) -> Option<f64> {
    let l = txt.lines().find(|l| l.starts_with("MemAvailable:"))?;
    let kb: f64 = l.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb / 1024.0)
}

/// 1º número de /proc/loadavg.
pub fn parse_loadavg(txt: &str) -> Option<f64> {
    txt.split_whitespace().next()?.parse().ok()
}

/// `dumpsys power | grep mWakefulness=` -> tela ligada ("Awake")?
pub fn parse_tela_ligada(txt: &str) -> Option<bool> {
    campo(txt, "mWakefulness=").map(|v| v == "Awake")
}

/// RSSI do Wi-Fi conectado; -127 (desconectado) vira None.
pub fn parse_rssi(txt: &str) -> Option<f64> {
    let i = txt.find("RSSI:")? + 5;
    let v: f64 = txt[i..].split_whitespace().next()?.trim_end_matches(',').parse().ok()?;
    (v > -127.0 && v < 0.0).then_some(v)
}

/// `dumpsys input_method`: teclado na tela? (`mInputShown` ou `mIsInputViewShown`; qualquer um true = aberto)
pub fn parse_teclado(txt: &str) -> Option<bool> {
    let a = campo(txt, "mInputShown=").map(|v| v == "true");
    let b = campo(txt, "mIsInputViewShown=").map(|v| v == "true");
    match (a, b) {
        (None, None) => None,
        _ => Some(a == Some(true) || b == Some(true)),
    }
}

#[derive(Debug, Default, PartialEq, Clone)]
pub struct Janela {
    /// pacote em frente; janela de sistema sem cara de pacote vira "(sistema)"
    pub app: Option<String>,
    /// em graus: 0, 90, 180, 270
    pub rotacao: Option<u32>,
    pub bloqueio: Option<bool>,
}

/// `Window{8bf9f0 u0 com.pacote/com.pacote.Atividade}` -> pacote. Nunca devolve título de janela.
fn app_da_janela(r: &str) -> Option<String> {
    let dentro = r.trim().strip_prefix("Window{")?.split('}').next()?;
    let alvo = dentro.splitn(3, ' ').nth(2)?.trim();
    let pacote = alvo.split('/').next()?.trim();
    let parece_pacote = !pacote.is_empty()
        && pacote.contains('.')
        && pacote.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_');
    Some(if parece_pacote { privacidade::nome_app(pacote) } else { "(sistema)".to_string() })
}

/// `dumpsys window | grep -e mCurrentFocus -e mCurrentRotation -e isKeyguardShowing -e mDreamingLockscreen`.
pub fn parse_janela(txt: &str) -> Janela {
    let mut j = Janela::default();
    let mut foco_visto = false;
    for l in txt.lines() {
        let t = l.trim();
        if !foco_visto {
            if let Some(r) = t.strip_prefix("mCurrentFocus=") {
                foco_visto = true;
                j.app = app_da_janela(r);
            }
        }
        if j.rotacao.is_none() {
            if let Some(v) = campo(t, "mCurrentRotation=") {
                let n: Option<u32> = v.trim_start_matches("ROTATION_").parse().ok();
                j.rotacao = n.and_then(|n| match n {
                    0..=3 => Some(n * 90),
                    90 | 180 | 270 => Some(n),
                    _ => None,
                });
            }
        }
        for chave in ["isKeyguardShowing=", "mDreamingLockscreen="] {
            if let Some(v) = campo(t, chave) {
                j.bloqueio = Some(j.bloqueio.unwrap_or(false) || v == "true");
            }
        }
    }
    j
}

/// `dumpsys sensorservice`, parte "Recent Sensor events": último valor de cada sensor -> (chave, valor).
/// Acelerômetro vira o módulo (m/s²); luz, lux; o 1º de proximidade, cm; o resto, `sensor.<nome>` (1º valor).
pub fn parse_sensores(txt: &str) -> Vec<(String, f64)> {
    let Some(i) = txt.find("Recent Sensor events:") else { return Vec::new() };
    let mut atual: Option<String> = None;
    let mut ultimos: Vec<(String, Vec<f64>)> = Vec::new();
    for l in txt[i..].lines().skip(1) {
        if !l.starts_with(|c: char| c.is_whitespace()) {
            atual = l.find(": last ").map(|p| l[..p].trim().to_string());
            continue;
        }
        let Some(nome) = &atual else { continue };
        let Some(ts) = l.find("(ts=") else { continue };
        let Some(f) = l[ts..].find(')') else { continue };
        let resto = &l[ts + f + 1..];
        if resto.contains("masked") {
            continue;
        }
        let vals: Vec<f64> = resto.split(',').filter_map(|x| x.trim().parse::<f64>().ok()).filter(|v| v.is_finite()).collect();
        if vals.is_empty() {
            continue;
        }
        match ultimos.iter_mut().find(|e| &e.0 == nome) {
            Some(e) => e.1 = vals,
            None => ultimos.push((nome.clone(), vals)),
        }
    }
    let mut out: Vec<(String, f64)> = Vec::new();
    for (nome, vals) in ultimos {
        let baixo = nome.to_lowercase();
        let (chave, valor) = if baixo.contains("accelerometer") && vals.len() >= 3 {
            ("sensor.acel_ms2".to_string(), (vals[0] * vals[0] + vals[1] * vals[1] + vals[2] * vals[2]).sqrt())
        } else if baixo.contains("light") {
            ("sensor.luz_lux".to_string(), vals[0])
        } else if baixo.contains("proximity") && !out.iter().any(|(k, _)| k == "sensor.proximidade_cm") {
            ("sensor.proximidade_cm".to_string(), vals[0])
        } else {
            let s = saneado(&nome, 56);
            if s.is_empty() {
                continue;
            }
            (format!("sensor.{s}"), vals[0])
        };
        if !out.iter().any(|(k, _)| *k == chave) && privacidade::chave_valida(&chave) {
            out.push((chave, valor));
        }
    }
    out
}

/// Texto curto e inofensivo (status, data ISO); qualquer outra coisa fica de fora.
fn texto_curto(s: &str) -> Option<String> {
    (s.len() <= 40 && !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "._:+-".contains(c))).then(|| s.to_string())
}

/// Uma linha do `episodios.jsonl` do a12m -> detalhe raso (até 12 campos): números, booleanos e textos curtos;
/// objeto de 1 nível vira `pai.filho`; lista de `{nome: ...}` vira `lista.1` com o 1º nome (por `nome_app`).
pub fn parse_episodio(linha: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(linha.trim()).ok()?;
    let obj = v.as_object()?;
    let mut out = Map::new();
    for (k, x) in obj {
        if out.len() >= 12 {
            break;
        }
        let k = saneado(k, 30);
        if k.is_empty() {
            continue;
        }
        match x {
            Value::Number(_) | Value::Bool(_) => {
                out.insert(k, x.clone());
            }
            Value::String(s) => {
                if let Some(s) = texto_curto(s) {
                    out.insert(k, Value::String(s));
                }
            }
            Value::Object(m) => {
                for (k2, y) in m {
                    let k2 = saneado(k2, 30);
                    if out.len() < 12 && !k2.is_empty() && (y.is_number() || y.is_boolean()) {
                        out.insert(format!("{k}.{k2}"), y.clone());
                    }
                }
            }
            Value::Array(a) => {
                if let Some(nome) = a.first().and_then(|e| e.get("nome")).and_then(Value::as_str) {
                    out.insert(format!("{k}.1"), Value::String(privacidade::nome_app(nome)));
                }
            }
            Value::Null => {}
        }
    }
    let det = Value::Object(out);
    (privacidade::detalhe_seguro(&det) && det.as_object().map(|m| !m.is_empty()).unwrap_or(false)).then_some(det)
}

/// A tela de toque achada no `getevent -pl`.
#[derive(Debug, Clone, PartialEq)]
pub struct TelaToque {
    pub dispositivo: String,
    pub max_x: u32,
    pub max_y: u32,
}

fn max_de(l: &str) -> Option<u32> {
    let i = l.find("max ")? + 4;
    l[i..].split(',').next()?.trim().parse().ok()
}

/// `getevent -pl`: o dispositivo com ABS_MT_POSITION_X/Y (de preferência o de nome "touchscreen") e os máximos.
pub fn parse_getevent_pl(txt: &str) -> Option<TelaToque> {
    let mut candidatos: Vec<(String, String, u32, u32)> = Vec::new();
    let mut atual: Option<(String, String, Option<u32>, Option<u32>)> = None;
    let fechar = |a: Option<(String, String, Option<u32>, Option<u32>)>, c: &mut Vec<(String, String, u32, u32)>| {
        if let Some((d, n, Some(x), Some(y))) = a {
            if x > 0 && y > 0 {
                c.push((d, n, x, y));
            }
        }
    };
    for l in txt.lines() {
        let t = l.trim();
        if let Some(r) = t.strip_prefix("add device") {
            fechar(atual.take(), &mut candidatos);
            let disp = r.split_once(':').map(|(_, p)| p.trim().to_string()).unwrap_or_default();
            atual = Some((disp, String::new(), None, None));
        } else if let Some(a) = atual.as_mut() {
            if let Some(n) = t.strip_prefix("name:") {
                a.1 = n.trim().trim_matches('"').to_lowercase();
            } else if t.contains("ABS_MT_POSITION_X") {
                a.2 = max_de(t);
            } else if t.contains("ABS_MT_POSITION_Y") {
                a.3 = max_de(t);
            }
        }
    }
    fechar(atual.take(), &mut candidatos);
    // o caminho vai para o shell: só /dev/input/eventN
    candidatos.retain(|(d, ..)| {
        d.strip_prefix("/dev/input/event").map(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())).unwrap_or(false)
    });
    let escolhido = candidatos.iter().find(|c| c.1.contains("touchscreen")).or_else(|| candidatos.first())?;
    Some(TelaToque { dispositivo: escolhido.0.clone(), max_x: escolhido.2, max_y: escolhido.3 })
}

/// Célula da grade 6 colunas x 12 linhas (0..71), na orientação natural (retrato) da tela.
pub fn celula(x: u32, y: u32, max_x: u32, max_y: u32) -> u16 {
    let col = (x as u64 * COLUNAS as u64 / (max_x as u64 + 1)).min(COLUNAS as u64 - 1);
    let lin = (y as u64 * LINHAS as u64 / (max_y as u64 + 1)).min(LINHAS as u64 - 1);
    (lin * COLUNAS as u64 + col) as u16
}

/// O que sai do rastreador: SÓ a célula e o tipo (a coordenada crua não sai).
#[derive(Debug, Clone, PartialEq)]
pub struct Gesto {
    pub celula: u16,
    pub tipo: &'static str,
}

#[derive(Debug, PartialEq)]
pub enum Passo {
    Nada,
    /// um dedo encostou (quem chama confere o estado da tela agora)
    Inicio,
    Fim(Gesto),
}

/// Máquina de estados das linhas do `getevent -l(t)`; acompanha só o 1º dedo (slot em que o toque começou).
pub struct Rastreador {
    max_x: u32,
    max_y: u32,
    x: Option<u32>,
    y: Option<u32>,
    slot: u32,
    slot_principal: Option<u32>,
    pressionado: bool,
    soltou: bool,
    inicio: Option<(u32, u32, u64)>,
    desloc_max: f64,
}

fn hex_ou_dec(v: &str) -> Option<u32> {
    u32::from_str_radix(v, 16).ok().or_else(|| v.parse().ok())
}

impl Rastreador {
    pub fn novo(tela: &TelaToque) -> Self {
        Rastreador {
            max_x: tela.max_x.max(1),
            max_y: tela.max_y.max(1),
            x: None,
            y: None,
            slot: 0,
            slot_principal: None,
            pressionado: false,
            soltou: false,
            inicio: None,
            desloc_max: 0.0,
        }
    }

    fn slot_ok(&self) -> bool {
        self.slot_principal.map(|s| s == self.slot).unwrap_or(true)
    }

    fn atualizar_desloc(&mut self) {
        if let (Some((x0, y0, _)), Some(x), Some(y)) = (self.inicio, self.x, self.y) {
            let dx = (x as f64 - x0 as f64) / self.max_x as f64;
            let dy = (y as f64 - y0 as f64) / self.max_y as f64;
            self.desloc_max = self.desloc_max.max((dx * dx + dy * dy).sqrt());
        }
    }

    /// Uma linha, com ou sem `[  123.456789]` e `/dev/input/eventN:` na frente. `agora_ms` vale quando a linha não
    /// traz hora.
    pub fn linha(&mut self, l: &str, agora_ms: u64) -> Passo {
        let mut resto = l.trim();
        let mut t = agora_ms;
        if let Some(r) = resto.strip_prefix('[') {
            if let Some((ts, depois)) = r.split_once(']') {
                if let Ok(s) = ts.trim().parse::<f64>() {
                    t = (s * 1000.0) as u64;
                }
                resto = depois.trim();
            }
        }
        if resto.starts_with('/') {
            if let Some((_, depois)) = resto.split_once(':') {
                resto = depois.trim();
            }
        }
        let mut p = resto.split_whitespace();
        let (Some(tipo), Some(cod), Some(val)) = (p.next(), p.next(), p.next()) else { return Passo::Nada };
        match (tipo, cod) {
            ("EV_ABS", "ABS_MT_SLOT") => {
                if let Some(s) = hex_ou_dec(val) {
                    self.slot = s;
                }
            }
            ("EV_ABS", "ABS_MT_POSITION_X") => {
                if self.slot_ok() {
                    self.x = hex_ou_dec(val).or(self.x);
                }
            }
            ("EV_ABS", "ABS_MT_POSITION_Y") => {
                if self.slot_ok() {
                    self.y = hex_ou_dec(val).or(self.y);
                }
            }
            ("EV_KEY", "BTN_TOUCH") => {
                if val == "DOWN" {
                    self.pressionado = true;
                    self.soltou = false;
                    self.inicio = None;
                    self.desloc_max = 0.0;
                    self.slot_principal = Some(self.slot);
                } else if val == "UP" {
                    self.soltou = true;
                }
            }
            ("EV_SYN", "SYN_REPORT") => return self.fechar_quadro(t),
            _ => {}
        }
        Passo::Nada
    }

    fn fechar_quadro(&mut self, t: u64) -> Passo {
        if self.soltou {
            self.atualizar_desloc();
            self.soltou = false;
            self.pressionado = false;
            self.slot_principal = None;
            let inicio = self.inicio.take().or_else(|| match (self.x, self.y) {
                (Some(x), Some(y)) => Some((x, y, t)), // encostou e soltou no mesmo quadro
                _ => None,
            });
            let Some((x0, y0, t0)) = inicio else { return Passo::Nada };
            let dur = t.saturating_sub(t0);
            let tipo = if self.desloc_max > 0.04 {
                "deslize"
            } else if dur >= 500 {
                "toque_longo"
            } else {
                "toque"
            };
            return Passo::Fim(Gesto { celula: celula(x0, y0, self.max_x, self.max_y), tipo });
        }
        if self.pressionado {
            match (self.inicio, self.x, self.y) {
                (None, Some(x), Some(y)) => {
                    self.inicio = Some((x, y, t));
                    return Passo::Inicio;
                }
                (Some(_), _, _) => self.atualizar_desloc(),
                _ => {}
            }
        }
        Passo::Nada
    }
}

/// Estado da tela, lido a cada 3 s pela thread de estado.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct EstadoTela {
    pub teclado: Option<bool>,
    pub bloqueio: Option<bool>,
    pub tela_ligada: Option<bool>,
    pub app: Option<String>,
    pub quando: Option<Instant>,
}

/// Saída do script de estado (input_method + window + power) -> estado, sem a hora.
pub fn parse_estado(txt: &str) -> EstadoTela {
    let j = parse_janela(txt);
    EstadoTela { teclado: parse_teclado(txt), bloqueio: j.bloqueio, tela_ligada: parse_tela_ligada(txt), app: j.app, quando: None }
}

/// O toque pode ser gravado agora? Devolve o app só se o estado é recente (<= 6 s), a tela está ligada, sem
/// bloqueio e sem teclado. Estado desconhecido (None) = descarta.
pub fn decidir(e: &EstadoTela, agora: Instant) -> Option<String> {
    let recente = e.quando.map(|q| agora.saturating_duration_since(q) <= ESTADO_MAX).unwrap_or(false);
    if recente && e.tela_ligada == Some(true) && e.bloqueio == Some(false) && e.teclado == Some(false) {
        e.app.clone()
    } else {
        None
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Fontes e threads
// ---------------------------------------------------------------------------------------------------------------

/// O que as fontes e as threads do mesmo celular dividem.
struct Compartilhado {
    online: AtomicBool,
    tela_ligada: AtomicBool,
    vivo: AtomicBool,
    estado: Mutex<EstadoTela>,
    /// serial do cabo (SERIAL0001) e o alvo do adb agora (o serial ou IP:5555 da DMZ/tailnet)
    serial_usb: String,
    alvo: Mutex<(String, u8)>,
    /// IP da tailnet e quando foi lido (10 min de cache)
    tailnet: Mutex<(String, Option<Instant>)>,
    /// alvo e hora em que os túneis (SSH, servidor, ponte) foram refeitos
    pontes_em: Mutex<Option<(String, Instant)>>,
    /// gateways (via 4) que já levaram a este celular: para soltar a conexão velha por eles na troca de via
    gw_vistos: Mutex<Vec<String>>,
    /// eventos de ligação (mudou/caiu/voltou) esperando a próxima coleta do Basico
    eventos: Mutex<Vec<(String, Value)>>,
    /// desde quando o celular está fora (para medir o tempo até voltar) e se já houve a 1ª escolha
    fora_desde: Mutex<Option<Instant>>,
    escolheu: AtomicBool,
}

impl Compartilhado {
    fn novo(serial: &str, online: bool, vivo: bool) -> Self {
        Self {
            online: AtomicBool::new(online),
            tela_ligada: AtomicBool::new(false),
            vivo: AtomicBool::new(vivo),
            estado: Mutex::new(EstadoTela::default()),
            serial_usb: serial.to_string(),
            alvo: Mutex::new((serial.to_string(), 0)),
            tailnet: Mutex::new((IP_TAILNET_RESERVA.to_string(), None)),
            pontes_em: Mutex::new(None),
            gw_vistos: Mutex::new(Vec::new()),
            eventos: Mutex::new(Vec::new()),
            fora_desde: Mutex::new(None),
            escolheu: AtomicBool::new(false),
        }
    }
    fn evento(&self, tipo: &str, det: Value) {
        let mut g = self.eventos.lock().unwrap_or_else(|e| e.into_inner());
        if g.len() < 64 {
            g.push((tipo.to_string(), det));
        }
    }
    fn tirar_eventos(&self) -> Vec<(String, Value)> {
        std::mem::take(&mut *self.eventos.lock().unwrap_or_else(|e| e.into_inner()))
    }
    /// O celular saiu do alcance (ou só ficou nos dados móveis): 1 evento por queda, com a via que caiu.
    fn caiu(&self, motivo: &str) {
        let mut f = self.fora_desde.lock().unwrap_or_else(|e| e.into_inner());
        if f.is_none() {
            *f = Some(Instant::now());
            if self.escolheu.load(Ordering::Relaxed) {
                self.evento("ligacao_caiu", serde_json::json!({"de": nome_via(self.via()), "motivo": motivo}));
            }
        }
        drop(f);
        // caiu = o transporte do adb some e leva junto os forward/reverse: na volta (mesmo alvo) refaz as pontes
        *self.pontes_em.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let mut g = self.alvo.lock().unwrap_or_else(|e| e.into_inner());
        *g = (self.serial_usb.clone(), 0);
    }
    /// Voltou: quanto tempo ficou fora (a medida que mostra se a reconexão automática funciona).
    fn voltou(&self) {
        let mut f = self.fora_desde.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = f.take() {
            if self.escolheu.load(Ordering::Relaxed) {
                self.evento("ligacao_voltou", serde_json::json!({"via": nome_via(self.via()), "fora_s": t.elapsed().as_secs()}));
            }
        }
        self.escolheu.store(true, Ordering::Relaxed);
    }
    fn alvo(&self) -> String {
        self.alvo.lock().unwrap_or_else(|e| e.into_inner()).0.clone()
    }
    fn via(&self) -> u8 {
        self.alvo.lock().unwrap_or_else(|e| e.into_inner()).1
    }
    fn trocar_alvo(&self, alvo: &str, via: u8) {
        // ordem dos travamentos SEMPRE fora_desde -> alvo (a de caiu/voltou): a thread de estado também chama
        // escolher_ligacao; na ordem inversa as duas threads podiam travar uma à outra e o coletor congelava calado
        let em_queda = self.fora_desde.lock().map(|f| f.is_some()).unwrap_or(false);
        let mut g = self.alvo.lock().unwrap_or_else(|e| e.into_inner());
        if g.0 != alvo || g.1 != via {
            crate::registrar(&format!("android: ligação agora por {}", nome_via(via)));
            // a 1ª escolha depois de ligar o coletor não é troca; volta de queda vira ligacao_voltou
            if self.escolheu.load(Ordering::Relaxed) && !em_queda {
                let de = nome_via(g.1);
                *g = (alvo.to_string(), via);
                drop(g);
                self.evento("ligacao_mudou", serde_json::json!({"de": de, "para": nome_via(via)}));
                return;
            }
        }
        *g = (alvo.to_string(), via);
    }
    fn estado(&self) -> EstadoTela {
        match self.estado.lock() {
            Ok(g) => g.clone(),
            Err(p) => p.into_inner().clone(),
        }
    }
    fn trocar_estado(&self, novo: EstadoTela) {
        match self.estado.lock() {
            Ok(mut g) => *g = novo,
            Err(p) => *p.into_inner() = novo,
        }
    }
}

const SCRIPT_BASICO: &str = "echo @@bat; dumpsys battery | head -n 20; \
echo @@term; dumpsys thermalservice | grep Temperature{; \
echo @@mem; head -n 3 /proc/meminfo; \
echo @@load; cat /proc/loadavg; \
echo @@stat; head -n 1 /proc/stat; \
echo @@net; cat /proc/net/dev; \
echo @@power; dumpsys power | grep -m1 mWakefulness=; \
echo @@win; dumpsys window | grep -e mCurrentFocus -e mCurrentRotation -e isKeyguardShowing -e mDreamingLockscreen; \
echo @@wifi; dumpsys wifi | grep -m1 mWifiInfo | grep -o -E 'RSSI: -?[0-9]+'; \
echo @@fim";

const SCRIPT_ESTADO: &str = "dumpsys input_method | grep -m1 mInputShown; \
dumpsys window | grep -e mCurrentFocus -e isKeyguardShowing -e mDreamingLockscreen; \
dumpsys power | grep -m1 mWakefulness=; echo @@fim";

const SCRIPT_SENSORES: &str = "dumpsys sensorservice; echo @@fim";

/// Recursos e serviços (29/11): USB (papel de dados/energia), redes ativas (só o TIPO: o `grep -o` roda no celular e
/// nome de rede, BSSID, MAC e IP nunca saem dele), velocidade do Wi-Fi, Ethernet (o RJ45 do hub), serviços, apps e
/// processos. Medido no A12: < 1 s.
/// Medido no A12 (29/11): < 1 s com os pacotes, ~0,4 s sem.
fn script_sistema(com_pacotes: bool) -> String {
    let pkg = if com_pacotes { "echo @@pkg; dumpsys package packages | grep -c 'Package [[]'; " } else { "" };
    format!(
        "echo @@usb; dumpsys usb | grep -o -E '(^| )(connected|host_connected|configured|data_role|power_role)=[a-z_]+' | head -n 12; \
echo @@con; dumpsys connectivity | grep -o -E 'ni[{{][A-Za-z_]+([[][A-Za-z0-9 -]*[]])? [A-Z_]+' | head -n 10; \
echo @@wl; dumpsys wifi | grep -m1 mWifiInfo | grep -o -E '(Link speed|Frequency): [0-9]+'; \
echo @@eth; grep -c -E '^ *eth[0-9]' /proc/net/dev; \
echo @@srv; dumpsys activity services | grep -o -E 'ServiceRecord[{{][0-9a-f]+ u0 [a-z0-9._]+' | head -n 400; \
echo @@inp; dumpsys input | grep -o -E '^      (Classes: [A-Z_ |]+|Identifier: bus=0x[0-9a-f]+, vendor=0x[0-9a-f]+, product=0x[0-9a-f]+)' | head -n 60; \
echo @@bt; dumpsys bluetooth_manager | grep -m1 -E '^  state:'; \
{pkg}echo @@proc; ls /proc | grep -c '^[0-9]'; \
echo @@arm; echo i; df -k /data | tail -n 1; echo c; df -k /storage/*-* | tail -n +2; \
echo v $(ls /sdcard/DCIM/OpenCamera | grep -c '^VID_'); \
echo @@fim"
    )
}

/// Apps das funções de ligar o celular a outro aparelho (o `link` do Univo usa o ScreenStream; KDE Connect e LocalSend).
const APPS_LIGACAO: [(&str, &str); 4] = [
    ("info.dvkr.screenstream", "screenstream"),
    ("org.kde.kdeconnect_tp", "kdeconnect"),
    ("org.localsend.localsend_app", "localsend"),
    ("com.termux", "termux"),
];

/// Aparelho de entrada externo (USB ou Bluetooth): tipo, barramento e VID:PID do hardware (nunca o nome dado a ele).
#[derive(Clone, Debug, PartialEq)]
pub struct Externo {
    pub tipo: &'static str,
    pub barramento: &'static str,
    pub vid: String,
    pub pid: String,
}

/// Controles conhecidos pelo VID:PID (o resto fica só "gamepad").
pub fn modelo_controle(vid: &str, pid: &str) -> Option<&'static str> {
    match (vid, pid) {
        ("054c", "0ce6") | ("054c", "0df2") => Some("dualsense_ps5"),
        ("054c", "05c4") | ("054c", "09cc") => Some("dualshock4_ps4"),
        ("045e", _) => Some("xbox"),
        ("3537", _) => Some("gamesir"),
        ("057e", _) => Some("nintendo"),
        _ => None,
    }
}

pub fn parse_entradas(txt: &str) -> Vec<Externo> {
    let mut v = Vec::new();
    let mut classes = String::new();
    for l in txt.lines() {
        let l = l.trim();
        if let Some(c) = l.strip_prefix("Classes:") {
            classes = c.to_string();
        } else if let Some(id) = l.strip_prefix("Identifier:") {
            let campo = |k: &str| {
                id.split(',').find_map(|p| p.trim().strip_prefix(k)).map(|x| x.trim_start_matches("0x").to_string())
            };
            let barramento = match campo("bus=").as_deref() {
                Some("0003") => "usb",
                Some("0005") => "bluetooth",
                _ => continue,
            };
            let tipo = if classes.contains("GAMEPAD") || classes.contains("JOYSTICK") {
                "gamepad"
            } else if classes.contains("ALPHAKEY") {
                "teclado"
            } else if classes.contains("CURSOR") {
                "mouse"
            } else if classes.contains("TOUCH") {
                "toque"
            } else {
                "outro"
            };
            v.push(Externo { tipo, barramento, vid: campo("vendor=").unwrap_or_default(), pid: campo("product=").unwrap_or_default() });
        }
    }
    v
}

/// Números da saída do SCRIPT_SISTEMA (sem aparelho: testado com texto fictício).
pub fn parse_sistema(txt: &str) -> Vec<(String, f64)> {
    let mut v = Vec::new();
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    let usb = secao(txt, "usb");
    let primeiro = |k: &str| {
        usb.split_whitespace().find_map(|p| p.strip_prefix(k).and_then(|r| r.strip_prefix('=')).map(str::to_string))
    };
    if let Some(c) = primeiro("connected") {
        v.push(("usb.conectado".into(), b(c == "true")));
    }
    if let Some(c) = primeiro("host_connected") {
        v.push(("usb.modo_host".into(), b(c == "true")));
    }
    if let Some(r) = primeiro("data_role") {
        v.push(("usb.dados_host".into(), b(r == "host")));
    }
    if let Some(r) = primeiro("power_role") {
        v.push(("usb.fornece_energia".into(), b(r == "source")));
    }
    let con = secao(txt, "con");
    let mut tipos: Vec<String> = Vec::new();
    for l in con.lines() {
        let l = l.trim().trim_start_matches("ni{");
        let mut p = l.split_whitespace();
        let (Some(tipo), Some(estado)) = (p.next(), p.last()) else { continue };
        if estado == "CONNECTED" {
            // 06/12/2026: o Android escreve "Ethernet" (os outros em maiusculas): o cabo nunca era contado
            tipos.push(tipo.split('[').next().unwrap_or(tipo).to_ascii_uppercase());
        }
    }
    for (chave, nome) in [("wifi", "WIFI"), ("celular", "MOBILE"), ("vpn", "VPN"), ("ethernet", "ETHERNET"), ("usb", "USB")] {
        v.push((format!("rede.ativa.{chave}"), b(tipos.iter().any(|t| t == nome))));
    }
    // 06/12/2026: armazenamento (a interna chegou a 0 bytes com 18 GB de dashcam e nenhuma IA via): KB do df
    // linhas cruas do df (Filesystem 1K-blocks Used Available ...) depois das marcas "i" (interna) e "c" (cartao)
    let mut qual = "";
    let mut ja_cartao = false;
    for l in secao(txt, "arm").lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        let gb = |kb: f64| (kb / 1_048_576.0 * 10.0).round() / 10.0;
        match p.as_slice() {
            ["i"] => qual = "interna",
            ["c"] => qual = "cartao",
            ["v", n] => {
                if let Ok(x) = n.parse::<f64>() {
                    v.push(("armazenamento.videos_na_interna".into(), x));
                }
            }
            [_, total, _, livre, ..] if !qual.is_empty() && !(qual == "cartao" && ja_cartao) => {
                if let (Ok(t), Ok(l)) = (total.parse::<f64>(), livre.parse::<f64>()) {
                    if t > 0.0 {
                        v.push((format!("armazenamento.{qual}_livre_gb"), gb(l)));
                        v.push((format!("armazenamento.{qual}_uso_pct"), ((t - l) / t * 100.0).round()));
                        ja_cartao |= qual == "cartao";
                    }
                }
            }
            _ => {}
        }
    }
    let wl = secao(txt, "wl");
    let de = |marca: &str| {
        wl.lines().find_map(|l| l.trim().strip_prefix(marca).and_then(|n| n.trim().parse::<f64>().ok()))
    };
    if let Some(x) = de("Link speed:") {
        v.push(("wifi.link_mbps".into(), x));
    }
    if let Some(x) = de("Frequency:") {
        v.push(("wifi.freq_mhz".into(), x));
    }
    let n = |sec: &str| secao(txt, sec).lines().find_map(|l| l.trim().parse::<f64>().ok());
    if let Some(x) = n("eth") {
        v.push(("rede.eth_interfaces".into(), x));
    }
    let srv: Vec<&str> = secao(txt, "srv").lines().filter_map(|l| l.split_whitespace().nth(2)).collect();
    if !srv.is_empty() {
        v.push(("servicos.rodando".into(), srv.len() as f64));
        let mut pacotes: Vec<&str> = srv.clone();
        pacotes.sort_unstable();
        pacotes.dedup();
        v.push(("servicos.pacotes".into(), pacotes.len() as f64));
        for (pacote, nome) in APPS_LIGACAO {
            v.push((format!("ligacao.{nome}_servicos"), srv.iter().filter(|p| **p == pacote).count() as f64));
        }
    }
    let ext = parse_entradas(secao(txt, "inp"));
    for tipo in ["gamepad", "teclado", "mouse"] {
        v.push((format!("entrada.{tipo}s_externos"), ext.iter().filter(|e| e.tipo == tipo).count() as f64));
    }
    v.push(("entrada.bluetooth".into(), ext.iter().filter(|e| e.barramento == "bluetooth").count() as f64));
    v.push(("entrada.usb".into(), ext.iter().filter(|e| e.barramento == "usb").count() as f64));
    if let Some(l) = secao(txt, "bt").lines().find_map(|l| l.trim().strip_prefix("state:")) {
        v.push(("bluetooth.ligado".into(), b(l.trim() == "ON")));
    }
    if let Some(x) = n("pkg") {
        v.push(("apps.instalados".into(), x));
    }
    if let Some(x) = n("proc") {
        v.push(("proc.total".into(), x));
    }
    v
}

const ARQ_EPISODIOS: &str = "/data/local/tmp/a12m/episodios.jsonl";

/// Linhas novas do episodios.jsonl depois da linha `k` (k < 0: só conta, sem importar o histórico).
fn script_episodios(k: i64) -> String {
    // 29/11: sem aritmética de shell (a trava só-leitura não a aceita); a 1ª linha pedida vem calculada daqui.
    // k < 0 (primeira vez): só conta as linhas (o histórico antigo não entra; um tail que começa longe não devolve nada).
    let s = if k < 0 { 999_999_999 } else { k + 1 };
    format!("echo @@n {s} $(wc -l < {ARQ_EPISODIOS}); tail -n +{s} {ARQ_EPISODIOS} | head -n 200; echo @@fim")
}

struct Basico {
    serial: String,
    disp: String,
    comp: Arc<Compartilhado>,
    fora: bool,
    stat: Option<(u64, u64)>,
    rede: Option<(u64, u64, Instant)>,
    rotacao: Option<u32>,
    app: Option<String>,
    /// hora (ms) da última linha lida do rede.jsonl do celular
    rede_t: Option<i64>,
    /// hora (ms) da última linha lida do botoes.jsonl do celular
    botoes_t: Option<i64>,
}

/// Teclas de volume e brilho (app Botões 2.5, 29/11/2026): brilho mínimo, lanterna e a guarda do brilho.
const SCRIPT_BOTOES_CEL: &str = "tail -n 50 /sdcard/Android/media/br.kit.botoes/botoes.jsonl; echo @@fim";

/// Linhas novas do botoes.jsonl: (t_ms, tipo do evento, detalhe). Só eventos e campos da lista fechada (nada de texto
/// livre do aparelho entra na telemetria). Pura (testada).
pub fn parse_botoes_cel(txt: &str, desde: Option<i64>) -> Vec<(i64, String, Value)> {
    const EVENTOS: [&str; 3] = ["brilho_minimo", "lanterna", "brilho_desfeito"];
    txt.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
        .filter_map(|v| {
            let t = v.get("t")?.as_i64()?;
            let ev = v.get("ev")?.as_str()?;
            if !EVENTOS.contains(&ev) || !desde.is_none_or(|d| t > d) {
                return None;
            }
            let mut det = serde_json::Map::new();
            for k in ["ligado", "modo_minimo"] {
                if let Some(b) = v.get(k).and_then(Value::as_bool) {
                    det.insert(k.into(), Value::Bool(b));
                }
            }
            for k in ["de", "para"] {
                if let Some(n) = v.get(k).and_then(Value::as_i64).filter(|n| (0..=4096).contains(n)) {
                    det.insert(k.into(), Value::from(n));
                }
            }
            for k in ["origem", "modo"] {
                if let Some(s) = v.get(k).and_then(Value::as_str).filter(|s| s.len() <= 12 && s.chars().all(|c| c.is_ascii_lowercase())) {
                    det.insert(k.into(), Value::String(s.into()));
                }
            }
            Some((t, format!("botoes_{ev}"), Value::Object(det)))
        })
        .collect()
}

/// Onde o app Botões anota cada troca da rede principal do celular (só tipo e se tem internet).
const SCRIPT_REDE_CEL: &str = "tail -n 30 /sdcard/Android/media/br.kit.botoes/rede.jsonl; echo @@fim";

/// Linhas novas do rede.jsonl: (t_ms, rede, internet), só as depois de `desde`. Pura (testada).
pub fn parse_rede_cel(txt: &str, desde: Option<i64>) -> Vec<(i64, String, bool)> {
    txt.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
        .filter_map(|v| {
            let t = v.get("t")?.as_i64()?;
            let rede = v.get("rede")?.as_str()?;
            let ok = rede.len() <= 12 && rede.chars().all(|c| c.is_ascii_uppercase());
            (ok && desde.is_none_or(|d| t > d)).then(|| (t, rede.to_string(), v.get("internet").and_then(Value::as_bool).unwrap_or(false)))
        })
        .collect()
}

impl Basico {
    fn valor(&self, saida: &mut Vec<Registro>, chave: &str, valor: Option<f64>) {
        if let Some(v) = valor.filter(|v| v.is_finite()) {
            saida.push(Registro::Valor { disp: self.disp.clone(), chave: chave.to_string(), valor: v });
        }
    }

    /// Transforma a saída do SCRIPT_BASICO em registros (separado de `coletar` para testar sem aparelho).
    fn processar(&mut self, txt: &str, agora: Instant, saida: &mut Vec<Registro>) {
        let b = parse_bateria(secao(txt, "bat"));
        self.valor(saida, "bateria.nivel_pct", b.nivel_pct);
        self.valor(saida, "bateria.temp_c", b.temp_c);
        self.valor(saida, "bateria.tensao_v", b.tensao_v);
        self.valor(saida, "bateria.carregando", b.carregando.map(|c| if c { 1.0 } else { 0.0 }));
        for (nome, v) in parse_termicas(secao(txt, "term")) {
            self.valor(saida, &format!("temp.{nome}_c"), Some(v));
        }
        self.valor(saida, "ram.disponivel_mb", parse_meminfo_disponivel_mb(secao(txt, "mem")));
        self.valor(saida, "carga.1min", parse_loadavg(secao(txt, "load")));
        if let Some(st) = parse_stat_cpu(secao(txt, "stat")) {
            let pct = self.stat.and_then(|a| cpu_pct(a, st));
            self.valor(saida, "cpu.total_pct", pct);
            self.stat = Some(st);
        }
        if let Some((rx, tx)) = parse_net_dev(secao(txt, "net")) {
            if let Some((rx0, tx0, t0)) = self.rede {
                let dt = agora.saturating_duration_since(t0).as_secs_f64();
                if dt > 0.5 {
                    // contador zerado (reinício) = sem amostra
                    self.valor(saida, "rede.rx_kbs", rx.checked_sub(rx0).map(|d| d as f64 / dt / 1024.0));
                    self.valor(saida, "rede.tx_kbs", tx.checked_sub(tx0).map(|d| d as f64 / dt / 1024.0));
                }
            }
            self.rede = Some((rx, tx, agora));
        }
        let ligada = parse_tela_ligada(secao(txt, "power"));
        self.valor(saida, "tela.ligada", ligada.map(|l| if l { 1.0 } else { 0.0 }));
        if let Some(l) = ligada {
            self.comp.tela_ligada.store(l, Ordering::Relaxed);
        }
        let j = parse_janela(secao(txt, "win"));
        self.valor(saida, "tela.rotacao", j.rotacao.map(f64::from));
        if let (Some(antes), Some(agora_r)) = (self.rotacao, j.rotacao) {
            if antes != agora_r {
                saida.push(Registro::Evento {
                    disp: self.disp.clone(),
                    tipo: "rotacao_mudou".into(),
                    detalhe: serde_json::json!({"de": antes, "para": agora_r}),
                });
            }
        }
        if j.rotacao.is_some() {
            self.rotacao = j.rotacao;
        }
        self.valor(saida, "wifi.rssi_dbm", parse_rssi(secao(txt, "wifi")));
        if ligada == Some(true) && j.bloqueio != Some(true) {
            if let Some(app) = j.app {
                saida.push(Registro::UsoApp { disp: self.disp.clone(), app: app.clone(), segundos: 60.0, toques: 0 });
                if self.app.as_deref() != Some(app.as_str()) {
                    let anterior = self.app.clone().map(Value::String).unwrap_or(Value::Null);
                    saida.push(Registro::Evento {
                        disp: self.disp.clone(),
                        tipo: "app_frente".into(),
                        detalhe: serde_json::json!({"app": app, "anterior": anterior}),
                    });
                    self.app = Some(app);
                }
            }
        }
    }
}

impl Fonte for Basico {
    fn nome(&self) -> &str {
        "android.basico"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(60)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let escolha = escolher_ligacao(&self.comp);
        for (tipo, detalhe) in self.comp.tirar_eventos() {
            saida.push(Registro::Evento { disp: self.disp.clone(), tipo, detalhe });
        }
        if let Err(e) = escolha {
            self.fora = true;
            self.comp.online.store(false, Ordering::Relaxed);
            return Err(e);
        }
        let _ = &self.serial;
        let txt = match adb_shell(&self.comp.alvo(), SCRIPT_BASICO, LIMITE_SAIDA) {
            Ok(t) => t,
            Err(e) => {
                self.fora = true;
                self.comp.online.store(false, Ordering::Relaxed);
                return Err(format!("celular fora ({e})"));
            }
        };
        self.fora = false;
        self.comp.online.store(true, Ordering::Relaxed);
        self.processar(&txt, Instant::now(), saida);
        // por onde veio: 0 = cabo, 1 = DMZ, 2 = Tailscale, 3 = rede local, 4 = gateway (hotspot/Bluetooth)
        saida.push(Registro::Valor { disp: self.disp.clone(), chave: "adb.via".into(), valor: f64::from(self.comp.via()) });
        // trocas da rede principal do celular, anotadas na hora pelo app Botões (a amostra de 60 s perderia as rápidas)
        if let Ok(txt) = adb_shell(&self.comp.alvo(), SCRIPT_REDE_CEL, 16 * 1024) {
            let novas = parse_rede_cel(&txt, self.rede_t);
            let agora_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
            if let Some(ult) = novas.iter().map(|n| n.0).max() {
                // 1ª leitura depois de ligar o coletor: só marca onde parou (o que veio antes já foi contado)
                if self.rede_t.is_some() {
                    for (t, rede, internet) in &novas {
                        saida.push(Registro::Evento {
                            disp: self.disp.clone(),
                            tipo: "rede_celular".into(),
                            detalhe: serde_json::json!({"rede": rede, "internet": internet, "ha_s": (agora_ms - t).max(0) / 1000}),
                        });
                    }
                }
                self.rede_t = Some(ult);
            } else if self.rede_t.is_none() {
                self.rede_t = Some(0);
            }
        }
        // teclas de volume e brilho (app Botões 2.5): mesma regra, a 1ª leitura só marca onde parou
        if let Ok(txt) = adb_shell(&self.comp.alvo(), SCRIPT_BOTOES_CEL, 16 * 1024) {
            let novas = parse_botoes_cel(&txt, self.botoes_t);
            if let Some(ult) = novas.iter().map(|n| n.0).max() {
                if self.botoes_t.is_some() {
                    for (_, tipo, detalhe) in novas {
                        saida.push(Registro::Evento { disp: self.disp.clone(), tipo, detalhe });
                    }
                }
                self.botoes_t = Some(ult);
            } else if self.botoes_t.is_none() {
                self.botoes_t = Some(0);
            }
        }
        Ok(())
    }
}

struct Sensores {
    #[allow(dead_code)] // o adb usa o alvo do Compartilhado (cabo, DMZ ou Tailscale)
    serial: String,
    disp: String,
    comp: Arc<Compartilhado>,
}

impl Fonte for Sensores {
    fn nome(&self) -> &str {
        "android.sensores"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(60)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        if !self.comp.online.load(Ordering::Relaxed) {
            return Err("celular fora".into());
        }
        if !self.comp.tela_ligada.load(Ordering::Relaxed) {
            return Ok(()); // tela apagada: não acorda o aparelho à toa
        }
        let txt = adb_shell(&self.comp.alvo(), SCRIPT_SENSORES, LIMITE_SAIDA_SENSORES)?;
        // valores fora de escala (o "scontext" da Samsung devolve 4e12, um código e não medida) ficam de fora
        for (chave, valor) in parse_sensores(&txt).into_iter().filter(|(_, v)| v.abs() < 1e7) {
            saida.push(Registro::Valor { disp: self.disp.clone(), chave, valor });
        }
        Ok(())
    }
}

/// Recursos e serviços do celular, a cada 10 min (o `dumpsys package` é o mais caro: ~0,9 s).
struct SistemaCel {
    #[allow(dead_code)] // o adb usa o alvo do Compartilhado (cabo, DMZ ou Tailscale)
    serial: String,
    disp: String,
    comp: Arc<Compartilhado>,
    antes: Vec<(String, f64)>,
    externos: Option<Vec<Externo>>,
    rodadas: u64,
}

impl Fonte for SistemaCel {
    fn nome(&self) -> &str {
        "android.sistema"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(120)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        if !self.comp.online.load(Ordering::Relaxed) {
            return Err("celular fora".into());
        }
        // apps instalados só a cada 15 rodadas (30 min): o `dumpsys package` é o mais caro
        let txt = adb_shell(&self.comp.alvo(), &script_sistema(self.rodadas % 15 == 0), LIMITE_SAIDA)?;
        self.rodadas += 1;
        let agora = parse_sistema(&txt);
        // controle/teclado/mouse que entrou ou saiu (ex.: o DualSense pareou; os GameSir que derrubam o Wi-Fi 2,4 GHz)
        let ext = parse_entradas(secao(&txt, "inp"));
        if let Some(antes) = &self.externos {
            for (e, tipo) in ext.iter().filter(|e| !antes.contains(e)).map(|e| (e, "aparelho_ligado"))
                .chain(antes.iter().filter(|e| !ext.contains(e)).map(|e| (e, "aparelho_desligado")))
            {
                saida.push(Registro::Evento {
                    disp: self.disp.clone(),
                    tipo: tipo.into(),
                    detalhe: serde_json::json!({"tipo": e.tipo, "barramento": e.barramento, "vid": e.vid, "pid": e.pid,
                        "modelo": modelo_controle(&e.vid, &e.pid)}),
                });
            }
        }
        self.externos = Some(ext);
        // mudança de rede ativa ou de USB vira evento (ex.: o cabo Ethernet do hub entrou, a VPN caiu)
        for (k, v) in &agora {
            if !(k.starts_with("rede.ativa.") || k.starts_with("usb.") || k == "bluetooth.ligado") {
                continue;
            }
            if let Some((_, a)) = self.antes.iter().find(|(ka, _)| ka == k) {
                if a != v {
                    saida.push(Registro::Evento {
                        disp: self.disp.clone(),
                        tipo: "conexao_mudou".into(),
                        detalhe: serde_json::json!({"o_que": k, "de": a, "para": v}),
                    });
                }
            }
        }
        for (chave, valor) in &agora {
            saida.push(Registro::Valor { disp: self.disp.clone(), chave: chave.clone(), valor: *valor });
        }
        self.antes = agora;
        Ok(())
    }
}

struct Episodios {
    #[allow(dead_code)] // o adb usa o alvo do Compartilhado (cabo, DMZ ou Tailscale)
    serial: String,
    disp: String,
    comp: Arc<Compartilhado>,
    /// última linha já lida (None = ainda não carregou do arquivo de posição)
    pos: Option<i64>,
}

fn arquivo_pos() -> std::path::PathBuf {
    crate::pasta_dados().join("a12m_episodios.pos")
}

/// Resposta do script_episodios ("@@n <1ª linha pedida> <n linhas do arquivo>") -> (n, 1ª linha pedida, linhas novas).
pub fn parse_resposta_episodios(txt: &str) -> Option<(i64, i64, Vec<&str>)> {
    let mut linhas = txt.lines();
    let cab = linhas.by_ref().find(|l| l.starts_with("@@n "))?;
    let mut p = cab.split_whitespace().skip(1);
    let s: i64 = p.next()?.parse().ok()?;
    let n: i64 = p.next()?.parse().ok()?;
    let novas: Vec<&str> = linhas.take_while(|l| !l.starts_with("@@fim")).filter(|l| !l.trim().is_empty()).collect();
    Some((n, s, novas))
}

impl Fonte for Episodios {
    fn nome(&self) -> &str {
        "android.episodios"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(300)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        if !self.comp.online.load(Ordering::Relaxed) {
            return Err("celular fora".into());
        }
        let k = match self.pos {
            Some(k) => k,
            None => std::fs::read_to_string(arquivo_pos()).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(-1),
        };
        let txt = adb_shell(&self.comp.alvo(), &script_episodios(k), LIMITE_SAIDA)?;
        let Some((n, s, novas)) = parse_resposta_episodios(&txt) else {
            return Ok(()); // arquivo do a12m ausente: nada a fazer
        };
        for l in &novas {
            if let Some(det) = parse_episodio(l) {
                saida.push(Registro::Evento { disp: self.disp.clone(), tipo: "a12m_episodio".into(), detalhe: det });
            }
        }
        let nova_pos = if k < 0 {
            n // primeira vez: começa do fim (só o que vier daqui em diante)
        } else if n < k {
            0 // o a12m girou o arquivo (episodios.1.jsonl): recomeça do início do novo
        } else {
            ((s - 1) + novas.len() as i64).min(n).max(0)
        };
        if self.pos != Some(nova_pos) {
            let _ = std::fs::write(arquivo_pos(), nova_pos.to_string());
        }
        self.pos = Some(nova_pos);
        Ok(())
    }
}

// =====================================================================================================================
// 01/12/2026 (pedido do Rafael: "cada processo, recurso, toque, log e erro do celular vira dado para as IAs").
// Três fontes novas, todas só de leitura:
// - `android.spool`: lê o JSONL que o próprio celular grava (a12m e scripts do Termux), formato em `crate::spool`;
// - `android.logs`: crash, ANR e tombstone por pacote e o tempo de abertura dos apps, filtrados NO celular pelo grep
//   (só pacote, tipo, hora e milissegundos saem; o texto da mensagem do log nunca);
// - `android.root`: zonas térmicas, frequência/governor e CPU/RAM por processo, DESLIGADA sem `su` no aparelho.
// =====================================================================================================================

fn arquivo_pos_spool() -> std::path::PathBuf {
    crate::pasta_dados().join("a12_spool.pos")
}

struct Spool {
    disp: String,
    comp: Arc<Compartilhado>,
    leitor: Option<crate::spool::Leitor>,
    banco: Option<crate::banco::Banco>,
}

impl Fonte for Spool {
    fn nome(&self) -> &str {
        "android.spool"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(60)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        if !self.comp.online.load(Ordering::Relaxed) {
            return Err("celular fora".into());
        }
        let leitor = self.leitor.get_or_insert_with(|| {
            crate::spool::Leitor::carregar(&std::fs::read_to_string(arquivo_pos_spool()).unwrap_or_default())
        });
        let script = crate::spool::script(&leitor.pendentes());
        if !so_leitura(&script) {
            return Err("spool: script recusado pela trava só-leitura".into());
        }
        let bytes = adb_bruto(&self.comp.alvo(), &["shell", &script], LIMITE_SAIDA)?;
        if !bytes.windows(5).any(|w| w == b"@@fim") {
            return Err("spool: saída incompleta (celular fora?)".into());
        }
        let agora = crate::coleta::agora_s();
        let antes = leitor.salvar();
        let lote = leitor.aplicar(&bytes, &self.disp, agora);
        if !lote.linhas.is_empty() {
            if self.banco.is_none() {
                let b = crate::banco::Banco::abrir(&crate::pasta_dados().join("tel.db")).map_err(|e| format!("spool: banco: {e}"))?;
                self.banco = Some(b);
            }
            if let Some(b) = self.banco.as_mut() {
                // falhou ao gravar: NÃO avança a posição (as linhas voltam na próxima leitura)
                if let Err(e) = crate::spool::gravar(&mut b.con, &self.disp, &lote.linhas, agora) {
                    *leitor = crate::spool::Leitor::carregar(&antes);
                    return Err(format!("spool: gravar: {e}"));
                }
            }
        }
        let depois = leitor.salvar();
        if depois != antes {
            // grava em .tmp e troca: queda no meio não deixa o arquivo pela metade (posições perdidas = tudo relido)
            let tmp = arquivo_pos_spool().with_extension("pos.tmp");
            if std::fs::write(&tmp, depois).is_ok() {
                let _ = std::fs::rename(&tmp, arquivo_pos_spool());
            }
        }
        let v = |chave: &str, valor: f64| Registro::Valor { disp: self.disp.clone(), chave: chave.into(), valor };
        saida.push(v("spool.linhas", lote.linhas.len() as f64));
        saida.push(v("spool.descartadas", f64::from(lote.descartadas)));
        saida.push(v("spool.pendente_kb", leitor.tamanhos.iter().map(|(c, t)| t.saturating_sub(leitor.pos.get(c).copied().unwrap_or(0))).sum::<u64>() as f64 / 1024.0));
        Ok(())
    }
}

// --- logs e erros ---------------------------------------------------------------------------------------------------

/// Filtro que roda NO celular: só as 4 formas de linha que interessam, cortadas no pacote (o resto da mensagem, que
/// pode ter texto de usuário, não sai do aparelho). Sem `>` (a trava só-leitura o recusa): o tombstone vai até `<<<`.
const RE_LOGS: &str = "^ *[0-9]+\\.[0-9]+ +[0-9]+ +[0-9]+ [VDIWEF] (ActivityTaskManager: Displayed [A-Za-z0-9._]+/[A-Za-z0-9._$]*: \\+[0-9a-z]+|ActivityManager: (Displayed [A-Za-z0-9._]+/[A-Za-z0-9._$]*: \\+[0-9a-z]+|ANR in [A-Za-z0-9._:]+)|AndroidRuntime: Process: [A-Za-z0-9._:]+|DEBUG +: pid: [0-9]+, tid: [0-9]+, name: [^<]*<<<)";

/// Linhas do log desde `desde` (epoch s, relógio do celular). Medido em 01/12 no A12: 30 min de log = ~106 mil linhas
/// e ~5 s; por isso a janela é curta (no máximo 10 min) e o `timeout 8` corta o logcat se passar disso.
pub fn script_logs(desde: i64) -> String {
    format!(
        "timeout 8 logcat -d -v epoch -b crash,main,system -t {desde}.000 | grep -E ': (Displayed |ANR in |Process: |pid: [0-9]+, tid: )' | grep -o -E '{RE_LOGS}' | head -n 300; echo @@fim"
    )
}

#[derive(Debug, Clone, PartialEq)]
pub enum ItemLog {
    Abriu { ts: f64, app: String, ms: u32 },
    Erro { ts: f64, app: String, tipo: &'static str },
}

/// "+1s179ms" / "+368ms" / "+1m2s3ms" -> milissegundos.
pub fn parse_duracao_ms(s: &str) -> Option<u32> {
    let s = s.trim().trim_start_matches('+').trim_end_matches(':');
    let (mut total, mut num, mut unidade) = (0u64, String::new(), String::new());
    let mut fechar = |num: &mut String, unidade: &mut String| -> Option<()> {
        let n: u64 = num.parse().ok()?;
        total += n * match unidade.as_str() {
            "ms" => 1,
            "s" => 1000,
            "m" => 60_000,
            "h" => 3_600_000,
            _ => return None,
        };
        num.clear();
        unidade.clear();
        Some(())
    };
    for c in s.chars() {
        if c.is_ascii_digit() {
            if !unidade.is_empty() {
                fechar(&mut num, &mut unidade)?;
            }
            num.push(c);
        } else if c.is_ascii_lowercase() {
            unidade.push(c);
        } else {
            return None;
        }
    }
    fechar(&mut num, &mut unidade)?;
    u32::try_from(total).ok().filter(|&ms| ms < 600_000)
}

/// Nome de pacote/processo vindo do log: corta `:serviço` e argumentos, passa pelo `privacidade::nome_app`.
fn pacote_do_log(bruto: &str) -> Option<String> {
    let p = bruto.split_whitespace().next()?.split(':').next()?;
    let n = privacidade::nome_app(p);
    (n != "(oculto)" && !n.contains(' ') && n.len() <= 80).then_some(n)
}

/// Saída do `script_logs` -> itens. Pura (testada).
pub fn parse_logs(txt: &str) -> Vec<ItemLog> {
    let mut v = Vec::new();
    for l in txt.lines() {
        let t: Vec<&str> = l.split_whitespace().collect();
        if t.len() < 6 {
            continue;
        }
        let Ok(ts) = t[0].parse::<f64>() else { continue };
        // tag pode vir "DEBUG   :" (com espaços antes dos dois-pontos)
        let (tag, k) = if t[4].ends_with(':') { (t[4].trim_end_matches(':'), 5) } else if t[5] == ":" { (t[4], 6) } else { continue };
        let msg = &t[k..];
        let item = match (tag, msg) {
            ("ActivityTaskManager" | "ActivityManager", ["Displayed", comp, dur, ..]) => {
                let app = comp.split('/').next().and_then(pacote_do_log);
                app.zip(parse_duracao_ms(dur)).map(|(app, ms)| ItemLog::Abriu { ts, app, ms })
            }
            ("ActivityManager", ["ANR", "in", p, ..]) => pacote_do_log(p).map(|app| ItemLog::Erro { ts, app, tipo: "anr" }),
            ("AndroidRuntime", ["Process:", p, ..]) => pacote_do_log(p).map(|app| ItemLog::Erro { ts, app, tipo: "crash" }),
            ("DEBUG", ["pid:", ..]) => l
                .split_once(">>> ")
                .and_then(|(_, r)| r.split_once(" <<<"))
                .and_then(|(p, _)| pacote_do_log(p))
                .map(|app| ItemLog::Erro { ts, app, tipo: "nativo" }),
            _ => None,
        };
        v.extend(item);
    }
    v
}

struct LogsCel {
    disp: String,
    comp: Arc<Compartilhado>,
    /// hora (relógio do celular) da última linha já contada
    ultimo: Option<f64>,
}

/// Itens novos (depois de `ultimo`) -> registros, e a nova marca. Pura (testada).
fn registros_logs(disp: &str, itens: &[ItemLog], ultimo: Option<f64>) -> (Vec<Registro>, Option<f64>) {
    let mut out = Vec::new();
    let (mut crash, mut anr, mut nativo, mut aberturas) = (0, 0, 0, 0);
    let mut marca = ultimo;
    for it in itens {
        let ts = match it {
            ItemLog::Abriu { ts, .. } | ItemLog::Erro { ts, .. } => *ts,
        };
        if ultimo.is_some_and(|u| ts <= u) {
            continue;
        }
        marca = Some(marca.map_or(ts, |m: f64| m.max(ts)));
        match it {
            ItemLog::Abriu { app, ms, .. } => {
                aberturas += 1;
                out.push(Registro::Evento {
                    disp: disp.into(),
                    tipo: "app_abriu".into(),
                    detalhe: serde_json::json!({"app": app, "ms": ms, "ts_cel": ts as i64}),
                });
                let chave = format!("app.abrir_ms.{}", saneado(app, 51));
                if privacidade::chave_valida(&chave) {
                    out.push(Registro::Valor { disp: disp.into(), chave, valor: f64::from(*ms) });
                }
            }
            ItemLog::Erro { app, tipo, .. } => {
                match *tipo {
                    "crash" => crash += 1,
                    "anr" => anr += 1,
                    _ => nativo += 1,
                }
                out.push(Registro::Evento {
                    disp: disp.into(),
                    tipo: "app_erro".into(),
                    detalhe: serde_json::json!({"app": app, "tipo": tipo, "ts_cel": ts as i64}),
                });
            }
        }
    }
    for (chave, n) in [("erros.crash_n", crash), ("erros.anr_n", anr), ("erros.nativo_n", nativo), ("app.aberturas_n", aberturas)] {
        out.push(Registro::Valor { disp: disp.into(), chave: chave.into(), valor: f64::from(n) });
    }
    (out, marca)
}

impl Fonte for LogsCel {
    fn nome(&self) -> &str {
        "android.logs"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(180)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        if !self.comp.online.load(Ordering::Relaxed) {
            return Err("celular fora".into());
        }
        let agora = crate::coleta::agora_s();
        // janela: desde a última linha contada, no máximo 10 min para trás (custo do logcat no aparelho)
        let desde = self.ultimo.map_or(agora - 180, |u| u.floor() as i64).max(agora - 600);
        let txt = adb_shell(&self.comp.alvo(), &script_logs(desde), LIMITE_SAIDA)?;
        let (regs, marca) = registros_logs(&self.disp, &parse_logs(&txt), self.ultimo.or(Some(desde as f64 - 0.001)));
        saida.extend(regs);
        self.ultimo = marca;
        Ok(())
    }
}

// --- só com root ------------------------------------------------------------------------------------------------------

/// Onde o `su` costuma ficar (Magisk 26+: /debug_ramdisk; antigos: /sbin, /system/xbin).
const SCRIPT_TEM_SU: &str = "ls /system/bin/su /system/xbin/su /sbin/su /debug_ramdisk/su /system_ext/bin/su; echo @@fim";
const TESTE_ROOT: Duration = Duration::from_secs(30 * 60);
/// Script que roda como root (`su -c`): só leitura, sem aspas simples (passa pelo `so_leitura` antes).
const SCRIPT_ROOT: &str = "echo @@zonas; head -n 1 /sys/class/thermal/thermal_zone*/type /sys/class/thermal/thermal_zone*/temp; \
echo @@freq; head -n 1 /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor /sys/devices/system/cpu/cpu*/cpufreq/scaling_cur_freq; \
echo @@stat; cat /proc/[0-9]*/stat; echo @@cmd; head -c 64 /proc/[0-9]*/cmdline; echo; echo @@fim";

/// Arquivo que LIBERA as fontes de root no PC. Motivo: o 1º `su -c` do shell abre o pedido do Magisk NA TELA do
/// celular (mudaria o aparelho e pediria uma decisão do Rafael); quem concede o su ao shell cria este arquivo depois.
fn arquivo_root_liberado() -> std::path::PathBuf {
    crate::pasta_dados().join("a12-root.liberado")
}

/// Saída do SCRIPT_TEM_SU: algum caminho existiu? (o `ls` de arquivo ausente vai para o stderr, que é descartado)
pub fn parse_tem_su(txt: &str) -> bool {
    txt.lines().any(|l| {
        let l = l.trim();
        l.starts_with('/') && l.ends_with("/su") && !l.contains(' ')
    })
}

/// `adb shell su -c '<script>'`: o script de dentro passa pela trava só-leitura e não pode ter aspas simples.
fn adb_shell_root(serial: &str, interno: &str, limite: u64) -> Result<String, String> {
    if interno.contains('\'') || !so_leitura(interno) || !interno.ends_with("echo @@fim") {
        return Err("comando root recusado: não é só leitura".into());
    }
    let txt = adb(serial, &["shell", &format!("su -c '{interno}'")], limite)?;
    if !txt.contains("@@fim") {
        return Err("root: saída incompleta (su negado?)".into());
    }
    Ok(txt)
}

/// Saída do `head` com vários arquivos ("==> caminho <==" + conteúdo) -> (caminho, conteúdo). Pura.
pub fn blocos_head(txt: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for b in txt.split("==> ").skip(1) {
        if let Some((cab, resto)) = b.split_once(" <==") {
            let conteudo = resto.trim_start_matches(['\r', '\n']).trim_end_matches(['\r', '\n']);
            v.push((cab.trim().to_string(), conteudo.to_string()));
        }
    }
    v
}

fn numero_no_caminho(caminho: &str, prefixo: &str) -> Option<u32> {
    let i = caminho.find(prefixo)? + prefixo.len();
    caminho[i..].split('/').next()?.parse().ok()
}

/// Zonas térmicas: (chave `temp.zona.<tipo>`, °C). Miligraus viram graus; fora de -40..150 °C é descartado.
pub fn parse_zonas(txt: &str) -> Vec<(String, f64)> {
    let mut tipos: HashMap<u32, String> = HashMap::new();
    let mut temps: HashMap<u32, f64> = HashMap::new();
    for (c, conteudo) in blocos_head(txt) {
        let Some(n) = numero_no_caminho(&c, "thermal_zone") else { continue };
        if c.ends_with("/type") {
            tipos.insert(n, saneado(conteudo.trim(), 40));
        } else if let (true, Ok(t)) = (c.ends_with("/temp"), conteudo.trim().parse::<f64>()) {
            temps.insert(n, if t.abs() > 1000.0 { t / 1000.0 } else { t });
        }
    }
    let mut zonas: Vec<u32> = temps.keys().copied().collect();
    zonas.sort_unstable();
    let mut usados = std::collections::HashSet::new();
    let mut v = Vec::new();
    for n in zonas {
        let t = temps[&n];
        if !(-40.0..=150.0).contains(&t) {
            continue;
        }
        let tipo = tipos.get(&n).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| format!("z{n}"));
        let mut chave = format!("temp.zona.{tipo}");
        if !usados.insert(chave.clone()) {
            chave = format!("temp.zona.{tipo}_{n}");
            usados.insert(chave.clone());
        }
        if privacidade::chave_valida(&chave) {
            v.push((chave, t));
        }
    }
    v
}

/// Frequência e governor por núcleo: (núcleo, MHz) e (núcleo, governor saneado).
pub fn parse_freq(txt: &str) -> (Vec<(u32, f64)>, Vec<(u32, String)>) {
    let (mut f, mut g) = (Vec::new(), Vec::new());
    for (c, conteudo) in blocos_head(txt) {
        let Some(n) = numero_no_caminho(&c, "/cpu/cpu") else { continue };
        if c.ends_with("/scaling_cur_freq") {
            if let Ok(khz) = conteudo.trim().parse::<f64>() {
                f.push((n, khz / 1000.0));
            }
        } else if c.ends_with("/scaling_governor") {
            let s = saneado(conteudo.trim(), 20);
            if !s.is_empty() {
                g.push((n, s));
            }
        }
    }
    (f, g)
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProcCel {
    pub pid: u32,
    pub inicio: u64,
    pub ticks: u64,
    pub rss_kb: u64,
    pub nome: String,
}

/// /proc/*/stat + 1º argumento do cmdline (cortado em 64 bytes no aparelho; só o argv[0] é usado: os argumentos
/// nunca saem daqui). Processo sem cmdline (thread do kernel) = "kernel". Pura (testada).
pub fn parse_procs(stat: &str, cmd: &str) -> Vec<ProcCel> {
    let mut argv0: HashMap<u32, String> = HashMap::new();
    for (c, conteudo) in blocos_head(cmd) {
        if let Some(pid) = numero_no_caminho(&c, "/proc/") {
            let a0 = conteudo.split(['\0', '\n']).next().unwrap_or("").trim();
            if !a0.is_empty() {
                argv0.insert(pid, a0.to_string());
            }
        }
    }
    let mut v = Vec::new();
    for l in stat.lines() {
        let (Some(a), Some(f)) = (l.find('('), l.rfind(')')) else { continue };
        let Ok(pid) = l[..a].trim().parse::<u32>() else { continue };
        let campos: Vec<&str> = l[f + 1..].split_whitespace().collect();
        if campos.len() < 22 {
            continue;
        }
        let num = |i: usize| campos[i].parse::<u64>().unwrap_or(0);
        let nome = match argv0.get(&pid) {
            Some(a0) => pacote_do_log(a0).unwrap_or_else(|| "(oculto)".into()),
            None => "kernel".into(),
        };
        v.push(ProcCel { pid, inicio: num(19), ticks: num(11) + num(12), rss_kb: num(21) * 4, nome });
    }
    v
}

/// Top 10 de CPU (% de um núcleo, CLK_TCK 100) e de RAM (MB) por nome, somando os processos do mesmo app.
pub fn top_procs(antes: &HashMap<(u32, u64), u64>, procs: &[ProcCel], dt_s: f64) -> (Vec<(String, f64)>, Vec<(String, f64)>) {
    let mut cpu: HashMap<&str, f64> = HashMap::new();
    let mut ram: HashMap<&str, f64> = HashMap::new();
    for p in procs {
        *ram.entry(&p.nome).or_default() += p.rss_kb as f64 / 1024.0;
        if let Some(t0) = antes.get(&(p.pid, p.inicio)).filter(|_| dt_s > 0.5) {
            *cpu.entry(&p.nome).or_default() += p.ticks.saturating_sub(*t0) as f64 / dt_s; // ticks/s ÷ 100 × 100 %
        }
    }
    let top = |m: HashMap<&str, f64>| {
        let mut v: Vec<(String, f64)> = m.into_iter().map(|(k, x)| (k.to_string(), (x * 10.0).round() / 10.0)).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(10);
        v
    };
    (top(cpu), top(ram))
}

struct RootCel {
    disp: String,
    comp: Arc<Compartilhado>,
    ultimo_teste: Option<Instant>,
    ligado: bool,
    antes: HashMap<(u32, u64), u64>,
    t_antes: Option<Instant>,
    governors: HashMap<u32, String>,
}

impl RootCel {
    /// Transforma a saída do SCRIPT_ROOT em registros (separado para testar sem aparelho).
    fn processar(&mut self, txt: &str, agora: Instant, saida: &mut Vec<Registro>) {
        let val = |chave: String, valor: f64| Registro::Valor { disp: self.disp.clone(), chave, valor };
        for (chave, t) in parse_zonas(secao(txt, "zonas")) {
            saida.push(val(chave, t));
        }
        let (freqs, govs) = parse_freq(secao(txt, "freq"));
        for (n, mhz) in freqs {
            saida.push(val(format!("cpu.freq_mhz.cpu{n}"), mhz));
        }
        for (n, g) in govs {
            let antes = self.governors.insert(n, g.clone());
            if antes.as_deref() != Some(g.as_str()) {
                saida.push(Registro::Evento {
                    disp: self.disp.clone(),
                    tipo: "governor_mudou".into(),
                    detalhe: serde_json::json!({"cpu": n, "de": antes, "para": g}),
                });
            }
        }
        let procs = parse_procs(secao(txt, "stat"), secao(txt, "cmd"));
        if !procs.is_empty() {
            let dt = self.t_antes.map_or(0.0, |t| agora.saturating_duration_since(t).as_secs_f64());
            let (cpu, ram) = top_procs(&self.antes, &procs, dt);
            for (nome, x) in cpu {
                saida.push(val(format!("proc.cpu_pct.{}", saneado(&nome, 40)), x));
            }
            for (nome, x) in ram {
                saida.push(val(format!("proc.ram_mb.{}", saneado(&nome, 40)), x));
            }
            saida.push(val("proc.root_total".into(), procs.len() as f64));
            self.antes = procs.iter().map(|p| ((p.pid, p.inicio), p.ticks)).collect();
            self.t_antes = Some(agora);
        }
    }
}

impl Fonte for RootCel {
    fn nome(&self) -> &str {
        "android.root"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(120)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        if !self.comp.online.load(Ordering::Relaxed) {
            return Ok(()); // fora: quem avisa são as outras fontes
        }
        if self.ultimo_teste.is_none_or(|t| t.elapsed() >= TESTE_ROOT) {
            self.ultimo_teste = Some(Instant::now());
            let tem_su = adb_shell(&self.comp.alvo(), SCRIPT_TEM_SU, 4096).map(|t| parse_tem_su(&t)).unwrap_or(false);
            let ligado = tem_su && arquivo_root_liberado().exists();
            if ligado != self.ligado {
                crate::registrar(&format!("android.root: {}", if ligado { "ligada (su presente e liberado)" } else { "desligada" }));
            }
            self.ligado = ligado;
            saida.push(Registro::Valor { disp: self.disp.clone(), chave: "root.su_presente".into(), valor: if tem_su { 1.0 } else { 0.0 } });
        }
        if !self.ligado {
            return Ok(());
        }
        match adb_shell_root(&self.comp.alvo(), SCRIPT_ROOT, LIMITE_SAIDA) {
            Ok(txt) => {
                self.processar(&txt, Instant::now(), saida);
                Ok(())
            }
            Err(e) => {
                self.ligado = false; // su negado ou sumiu: desliga até o próximo teste (30 min)
                Err(e)
            }
        }
    }
}

/// Thread de estado: a cada 3 s, teclado/bloqueio/tela/app; fora do cabo, estado desconhecido e nova tentativa em 30 s.
fn thread_estado(_serial: String, comp: Arc<Compartilhado>) {
    let mut voltas = 0u32;
    while comp.vivo.load(Ordering::Relaxed) {
        voltas = voltas.wrapping_add(1);
        // pela rede e o cabo voltou? troca já (no máximo 15 s com os dois no adb)
        if voltas % 5 == 0 && comp.via() != 0 && aparelho_presente(&comp.serial_usb) {
            let _ = escolher_ligacao(&comp);
        }
        match adb_shell(&comp.alvo(), SCRIPT_ESTADO, 64 * 1024) {
            Ok(txt) => {
                let mut e = parse_estado(&txt);
                e.quando = Some(Instant::now());
                if let Some(l) = e.tela_ligada {
                    comp.tela_ligada.store(l, Ordering::Relaxed);
                }
                comp.trocar_estado(e);
                std::thread::sleep(Duration::from_secs(3));
            }
            Err(_) => {
                comp.trocar_estado(EstadoTela::default());
                std::thread::sleep(Duration::from_secs(30));
            }
        }
    }
}

/// Um `getevent` de até 60 s no aparelho. Err(()) = o canal fechou (o coletor parou).
fn ler_toques(serial: &str, disp: &str, tela: &TelaToque, comp: &Compartilhado, tx: &Sender<Registro>) -> Result<(), ()> {
    // o `pkill -x getevent` antes: o órfão da sessão anterior (o adb caiu) sai em vez de ficar até o próximo toque
    let script = format!("pkill -x getevent; timeout {JANELA_GETEVENT_S} getevent -lt {}", tela.dispositivo);
    if !so_leitura(&script) {
        return Ok(());
    }
    let Ok(mut filho) = comando_adb(serial).args(["shell", script.as_str()]).spawn() else { return Ok(()) };
    let Some(saida) = filho.stdout.take() else {
        encerrar(&mut filho);
        return Ok(());
    };
    let (ltx, lrx) = mpsc::sync_channel::<String>(2048);
    let leitor = std::thread::Builder::new().name("adb-getevent".into()).spawn(move || {
        for l in BufReader::new(saida).lines() {
            let Ok(l) = l else { break };
            if l.len() <= 200 && ltx.send(l).is_err() {
                break;
            }
        }
    });
    if leitor.is_err() {
        encerrar(&mut filho);
        return Ok(());
    }
    let inicio = Instant::now();
    let prazo = inicio + Duration::from_secs(JANELA_GETEVENT_S + 5);
    let mut r = Rastreador::novo(tela);
    let mut ok_inicio: Option<bool> = None;
    let mut resultado = Ok(());
    let descartar = |tx: &Sender<Registro>| {
        tx.send(Registro::Valor { disp: disp.to_string(), chave: "toques.descartados".into(), valor: 1.0 }).map_err(|_| ())
    };
    while Instant::now() < prazo {
        let l = match lrx.recv_timeout(Duration::from_secs(1)) {
            Ok(l) => l,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        let agora_ms = inicio.elapsed().as_millis() as u64;
        match r.linha(&l, agora_ms) {
            Passo::Nada => {}
            Passo::Inicio => ok_inicio = Some(decidir(&comp.estado(), Instant::now()).is_some()),
            Passo::Fim(g) => {
                let permitido_inicio = ok_inicio.take().unwrap_or(false); // sem conferência no início: descarta (29/11, revisão)
                let envio = match decidir(&comp.estado(), Instant::now()) {
                    Some(app) if permitido_inicio => tx
                        .send(Registro::Toque { disp: disp.to_string(), app: app.clone(), celula: g.celula, tipo: g.tipo.to_string() })
                        .and_then(|_| tx.send(Registro::UsoApp { disp: disp.to_string(), app, segundos: 0.0, toques: 1 }))
                        .map_err(|_| ()),
                    _ => descartar(tx),
                };
                if envio.is_err() {
                    resultado = Err(());
                    break;
                }
            }
        }
    }
    encerrar(&mut filho);
    resultado
}

/// Thread de toques: só lê o `getevent` com a tela ligada e o estado recente; acha a tela de toque uma vez.
fn thread_toques(_serial: String, disp: String, comp: Arc<Compartilhado>, tx: Sender<Registro>) {
    let mut tela: Option<TelaToque> = None;
    while comp.vivo.load(Ordering::Relaxed) {
        let serial = comp.alvo();
        let e = comp.estado();
        let recente = e.quando.map(|q| q.elapsed() <= ESTADO_MAX).unwrap_or(false);
        if !(recente && e.tela_ligada == Some(true)) {
            std::thread::sleep(Duration::from_secs(3));
            continue;
        }
        if tela.is_none() {
            tela = adb_shell(&serial, "getevent -pl; echo @@fim", 256 * 1024).ok().and_then(|t| parse_getevent_pl(&t));
            if tela.is_none() {
                std::thread::sleep(Duration::from_secs(30)); // reconecta a cada 30 s
                continue;
            }
        }
        let Some(t) = tela.as_ref() else { continue };
        let comeco = Instant::now();
        if ler_toques(&serial, &disp, t, &comp, &tx).is_err() {
            comp.vivo.store(false, Ordering::Relaxed); // o coletor parou: a thread de estado também para
            break;
        }
        if comeco.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_secs(3)); // getevent caiu logo: não gira em falso
        }
    }
}

fn nome_disp(serial: &str) -> String {
    if serial == "SERIAL0001" { "a12".to_string() } else { "android".to_string() }
}

/// As fontes do celular `serial` e, se `toques`, as threads de estado e de toques que mandam pelo canal.
pub fn fontes(serial: &str, toques: Option<Sender<Registro>>) -> Vec<Box<dyn Fonte>> {
    let disp = nome_disp(serial);
    let comp = Arc::new(Compartilhado::novo(serial, false, true));
    if let Some(tx) = toques {
        let (s1, c1) = (serial.to_string(), comp.clone());
        let estado = std::thread::Builder::new().name("android-estado".into()).spawn(move || thread_estado(s1, c1));
        let (s2, d2, c2) = (serial.to_string(), disp.clone(), comp.clone());
        let toq = std::thread::Builder::new().name("android-toques".into()).spawn(move || thread_toques(s2, d2, c2, tx));
        if estado.is_err() || toq.is_err() {
            comp.vivo.store(false, Ordering::Relaxed);
            crate::registrar("android: não criou as threads de estado/toques");
        }
    }
    vec![
        Box::new(Basico {
            serial: serial.to_string(),
            disp: disp.clone(),
            comp: comp.clone(),
            fora: true,
            stat: None,
            rede: None,
            rotacao: None,
            app: None,
            rede_t: None,
            botoes_t: None,
        }),
        Box::new(Sensores { serial: serial.to_string(), disp: disp.clone(), comp: comp.clone() }),
        Box::new(SistemaCel { serial: serial.to_string(), disp: disp.clone(), comp: comp.clone(), antes: Vec::new(), externos: None, rodadas: 0 }),
        Box::new(Episodios { serial: serial.to_string(), disp: disp.clone(), comp: comp.clone(), pos: None }),
        Box::new(Spool { disp: disp.clone(), comp: comp.clone(), leitor: None, banco: None }),
        Box::new(LogsCel { disp: disp.clone(), comp: comp.clone(), ultimo: None }),
        Box::new(RootCel {
            disp,
            comp,
            ultimo_teste: None,
            ligado: false,
            antes: HashMap::new(),
            t_antes: None,
            governors: HashMap::new(),
        }),
    ]
}

#[cfg(test)]
mod testes_vias {
    use super::*;

    #[test]
    fn gateways_do_linux() {
        let t = "default via 10.0.20.1 dev enp5s0 proto dhcp metric 100\ndefault via 192.168.1.1 dev wlp4s0 metric 600\n";
        assert_eq!(gateways_do_pc_linux(t), vec!["10.0.20.1".to_string(), "192.168.1.1".to_string()]);
    }

    #[test]
    fn gateways_da_tabela_de_rotas() {
        let txt = "Active Routes:\n          0.0.0.0          0.0.0.0     10.0.20.1     10.0.20.100     25\n\
                   0.0.0.0          0.0.0.0  192.168.122.1  192.168.122.70     35\n\
                   127.0.0.0        255.0.0.0         On-link         127.0.0.1    331\n";
        assert_eq!(gateways_do_pc(txt), vec!["10.0.20.1".to_string(), "192.168.122.1".to_string()]);
    }

    #[test]
    fn rede_cel_so_linhas_novas_e_validas() {
        let txt = "{\"t\":100,\"rede\":\"WIFI\",\"internet\":true}\n{\"t\":200,\"rede\":\"ETHERNET\",\"internet\":false}\n\
                   {\"t\":300,\"rede\":\"192.168.0.1\",\"internet\":true}\nlixo\n@@fim\n";
        assert_eq!(parse_rede_cel(txt, Some(100)), vec![(200, "ETHERNET".to_string(), false)]);
        assert_eq!(parse_rede_cel(txt, None).len(), 2);
    }

    #[test]
    fn botoes_cel_so_eventos_e_campos_da_lista() {
        let txt = "{\"t\":100,\"ev\":\"lanterna\",\"modo\":\"fixa\",\"origem\":\"volume\"}
                   {\"t\":200,\"ev\":\"brilho_minimo\",\"ligado\":true,\"origem\":\"volume\",\"texto\":\"segredo\"}
                   {\"t\":300,\"ev\":\"outro\",\"ligado\":true}
                   {\"t\":400,\"ev\":\"brilho_desfeito\",\"de\":155,\"para\":56,\"origem\":\"Com Espaco\"}
lixo
@@fim
";
        let v = parse_botoes_cel(txt, Some(100));
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].1, "botoes_brilho_minimo");
        assert_eq!(v[0].2, serde_json::json!({"ligado": true, "origem": "volume"}));
        assert_eq!(v[1].2, serde_json::json!({"de": 155, "para": 56}));
        assert_eq!(parse_botoes_cel(txt, None).len(), 3);
    }

    #[test]
    fn getprop_le_mas_setprop_nao() {
        assert!(so_leitura("getprop ro.serialno; echo @@fim"));
        assert!(!so_leitura("setprop persist.x 1; echo @@fim"));
    }

    #[test]
    fn eventos_de_queda_e_volta() {
        let comp = Compartilhado::novo("X", true, false);
        // 1ª escolha (mesma ordem do escolher_ligacao: trocar_alvo e depois voltou): não é evento
        comp.trocar_alvo("IP_DO_CELULAR:5555", 1);
        comp.voltou();
        assert!(comp.tirar_eventos().is_empty());
        comp.caiu("fora");
        comp.caiu("fora"); // a mesma queda: 1 evento só
        comp.trocar_alvo("100.1.2.3:5555", 2);
        comp.voltou();
        let ev = comp.tirar_eventos();
        let tipos: Vec<&str> = ev.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(tipos, vec!["ligacao_caiu", "ligacao_voltou"]);
        assert_eq!(ev[1].1["via"], "tailscale");
        comp.trocar_alvo("IP_DO_CELULAR:5555", 1);
        assert_eq!(comp.tirar_eventos()[0].1["para"], "dmz");
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    // Saídas FICTÍCIAS escritas à mão, no formato do Android 12 da Samsung.
    const BATERIA: &str = "Current Battery Service state:\n  AC powered: false\n  USB powered: true\n  Wireless powered: false\n  status: 5\n  level: 80\n  scale: 100\n  voltage: 4050\n  temperature: 315\n  technology: Li-ion\n  charge counter: 1\n";
    const TERMICAS: &str = "Cached temperatures:\n\tTemperature{mValue=0.0, mType=2, mName=SUBBAT, mStatus=0}\n\tTemperature{mValue=31.5, mType=0, mName=AP, mStatus=0}\n\tTemperature{mValue=30.0, mType=2, mName=BAT, mStatus=0}\nCurrent temperatures from HAL:\n\tTemperature{mValue=32.0, mType=0, mName=AP, mStatus=0}\n";
    const NET: &str = "Inter-|   Receive                                                |  Transmit\n face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed\n    lo: 5000 10 0 0 0 0 0 0 5000 10 0 0 0 0 0 0\n wlan0: 2000 20 0 0 0 0 0 0 1000 10 0 0 0 0 0 0\nrmnet0: 500 5 0 0 0 0 0 0 300 3 0 0 0 0 0 0\n  tun0: 900 9 0 0 0 0 0 0 800 8 0 0 0 0 0 0\n";
    const JANELA: &str = "  mCurrentFocus=Window{1a2b3c u0 com.exemplo.app/com.exemplo.app.Principal}\n    mShowingDream=false mDreamingLockscreen=false\n    isKeyguardShowing=false\n      mCurrentRotation=ROTATION_90\n";

    #[test]
    fn bateria() {
        let b = parse_bateria(BATERIA);
        assert_eq!(b.nivel_pct, Some(80.0));
        assert_eq!(b.temp_c, Some(31.5));
        assert_eq!(b.tensao_v, Some(4.05));
        assert_eq!(b.carregando, Some(true));
        assert_eq!(parse_bateria("nada"), Bateria::default());
    }

    #[test]
    fn termicas() {
        assert_eq!(parse_termicas(TERMICAS), vec![("ap".to_string(), 32.0), ("bat".to_string(), 30.0)]);
    }

    #[test]
    fn cpu_e_memoria() {
        let a = parse_stat_cpu("cpu  100 0 100 700 100 0 0 0 0 0\ncpu0 1 2 3 4\n").unwrap();
        assert_eq!(a, (1000, 800));
        let b = parse_stat_cpu("cpu  200 0 200 1400 200 0 0 0 0 0\n").unwrap();
        assert_eq!(cpu_pct(a, b), Some(20.0)); // 200 ocupados de 1000 (29/11: o teste antigo somava 900)
        assert_eq!(cpu_pct(b, a), None);
        assert_eq!(parse_meminfo_disponivel_mb("MemTotal: 4096 kB\nMemFree: 100 kB\nMemAvailable:    2048 kB\n"), Some(2.0));
        assert_eq!(parse_loadavg("3.50 2.00 1.00 2/300 999\n"), Some(3.5));
    }

    #[test]
    fn rede_sem_loopback_nem_tunel() {
        assert_eq!(parse_net_dev(NET), Some((2500, 1300)));
        assert_eq!(parse_net_dev("lixo"), None);
    }

    #[test]
    fn janela_e_estado() {
        let j = parse_janela(JANELA);
        assert_eq!(j, Janela { app: Some("com.exemplo.app".into()), rotacao: Some(90), bloqueio: Some(false) });
        let b = parse_janela("  mCurrentFocus=Window{8bf9f0 u0 NotificationShade}\n mDreamingLockscreen=true\n isKeyguardShowing=true\n mCurrentRotation=ROTATION_0\n");
        assert_eq!(b, Janela { app: Some("(sistema)".into()), rotacao: Some(0), bloqueio: Some(true) });
        // título de janela com espaço nunca sai
        assert_eq!(parse_janela("mCurrentFocus=Window{1 u0 Nota da Turma 3A}").app, Some("(sistema)".into()));
        assert_eq!(parse_janela("mCurrentFocus=null").app, None);
        assert_eq!(parse_tela_ligada("  mWakefulness=Awake\n"), Some(true));
        assert_eq!(parse_tela_ligada("  mWakefulness=Dozing\n"), Some(false));
        assert_eq!(parse_teclado("  mShowRequested=false mShowForced=false mInputShown=true\n"), Some(true));
        assert_eq!(parse_teclado("mInputShown=false\nmIsInputViewShown=false"), Some(false));
        assert_eq!(parse_teclado(""), None);
        assert_eq!(parse_rssi("RSSI: -61"), Some(-61.0));
        assert_eq!(parse_rssi("RSSI: -127"), None);
    }

    #[test]
    fn decide_se_grava_o_toque() {
        let agora = Instant::now();
        let ok = EstadoTela {
            teclado: Some(false),
            bloqueio: Some(false),
            tela_ligada: Some(true),
            app: Some("com.exemplo.app".into()),
            quando: Some(agora),
        };
        assert_eq!(decidir(&ok, agora), Some("com.exemplo.app".into()));
        assert_eq!(decidir(&EstadoTela { teclado: Some(true), ..ok.clone() }, agora), None);
        assert_eq!(decidir(&EstadoTela { bloqueio: Some(true), ..ok.clone() }, agora), None);
        assert_eq!(decidir(&EstadoTela { tela_ligada: Some(false), ..ok.clone() }, agora), None);
        assert_eq!(decidir(&EstadoTela { teclado: None, ..ok.clone() }, agora), None);
        assert_eq!(decidir(&ok, agora + Duration::from_secs(7)), None); // estado velho
        assert_eq!(decidir(&EstadoTela::default(), agora), None);
        let e = parse_estado("mInputShown=false\nmCurrentFocus=Window{1 u0 com.x.y/A}\nisKeyguardShowing=false\nmWakefulness=Awake\n@@fim\n");
        assert_eq!((e.teclado, e.bloqueio, e.tela_ligada, e.app.as_deref()), (Some(false), Some(false), Some(true), Some("com.x.y")));
    }

    #[test]
    fn sensores() {
        let txt = "Sensor List:\n0x1) Acelerometro\nRecent Sensor events:\nLIS2DLC12 Accelerometer: last 2 events\n\t 1 (ts=10.0, wall=11-29 08:00:00.000) 0.00, 0.00, 1.00, \n\t 2 (ts=11.0, wall=11-29 08:00:01.000) 3.00, 4.00, 0.00, \nCamera Light Sensor: last 1 events\n\t 1 (ts=12.0, wall=11-29 08:00:02.000) 250.00, \nEar Hover Proximity Lite Sensor (ProToS Lite): last 1 events\n\t 1 (ts=13.0, wall=11-29 08:00:03.000) 5.00, \nGrip Notifier Sensor: last 1 events\n\t 1 (ts=14.0, wall=11-29 08:00:04.000) [value masked]\nStep Counter: last 1 events\n\t 1 (ts=15.0, wall=11-29 08:00:05.000) 1234.00, \nActive connections:\n\t nada aqui (ts=1) 9.0\n";
        let s = parse_sensores(txt);
        assert_eq!(
            s,
            vec![
                ("sensor.acel_ms2".to_string(), 5.0),
                ("sensor.luz_lux".to_string(), 250.0),
                ("sensor.proximidade_cm".to_string(), 5.0),
                ("sensor.step_counter".to_string(), 1234.0),
            ]
        );
        assert!(parse_sensores("sem a seção").is_empty());
    }

    #[test]
    fn episodios() {
        let l = r#"{"evento":"inicio","quando":"2026-11-29T07:00:00-03:00","espera_pct":{"cpu":1.5,"io":20.0},"mem_disponivel_mb":1500,"maiores_cpu":[{"nome":"com.exemplo.jogo","cpu_pct":50.0}],"texto":"aluno@escola.br","lista":[1,2]}"#;
        let d = parse_episodio(l).unwrap();
        assert_eq!(d["evento"], "inicio");
        assert_eq!(d["espera_pct.cpu"], 1.5);
        assert_eq!(d["mem_disponivel_mb"], 1500);
        assert_eq!(d["maiores_cpu.1"], "com.exemplo.jogo");
        assert!(d.get("texto").is_none());
        assert!(privacidade::detalhe_seguro(&d));
        assert_eq!(parse_episodio("não é json"), None);
        let r = parse_resposta_episodios("@@n 9 10\n{\"a\":1}\n{\"b\":2}\n@@fim\n").unwrap();
        assert_eq!((r.0, r.1, r.2.len()), (10, 9, 2));
    }

    const GETEVENT_PL: &str = "add device 1: /dev/input/event8\n  name:     \"grip_notifier\"\n  events:\n    REL (0002): REL_X\nadd device 2: /dev/input/event3\n  name:     \"sec_touchscreen\"\n  events:\n    KEY (0001): KEY_WAKEUP BTN_TOUCH\n    ABS (0003): ABS_MT_SLOT           : value 0, min 0, max 9, fuzz 0, flat 0, resolution 0\n                ABS_MT_POSITION_X     : value 0, min 0, max 719, fuzz 0, flat 0, resolution 0\n                ABS_MT_POSITION_Y     : value 0, min 0, max 1599, fuzz 0, flat 0, resolution 0\n  input props:\n    INPUT_PROP_DIRECT\n";

    fn tela() -> TelaToque {
        parse_getevent_pl(GETEVENT_PL).unwrap()
    }

    #[test]
    fn acha_a_tela_de_toque() {
        assert_eq!(tela(), TelaToque { dispositivo: "/dev/input/event3".into(), max_x: 719, max_y: 1599 });
        assert_eq!(parse_getevent_pl("add device 1: /dev/input/event1; rm\n ABS_MT_POSITION_X : max 9,\n ABS_MT_POSITION_Y : max 9,\n"), None);
    }

    #[test]
    fn grade() {
        assert_eq!(celula(0, 0, 719, 1599), 0);
        assert_eq!(celula(719, 1599, 719, 1599), 71);
        assert_eq!(celula(5000, 5000, 719, 1599), 71); // fora da tela não estoura
        assert_eq!(celula(360, 800, 719, 1599), 6 * 6 + 3);
    }

    fn quadro(x: u32, y: u32, botao: Option<&str>) -> Vec<String> {
        let mut v = vec![
            format!("/dev/input/event3: EV_ABS       ABS_MT_POSITION_X    {x:08x}"),
            format!("/dev/input/event3: EV_ABS       ABS_MT_POSITION_Y    {y:08x}"),
        ];
        if let Some(b) = botao {
            v.push(format!("/dev/input/event3: EV_KEY       BTN_TOUCH            {b}"));
        }
        v.push("/dev/input/event3: EV_SYN       SYN_REPORT           00000000".into());
        v
    }

    fn rodar(r: &mut Rastreador, linhas: &[String], t: u64) -> Vec<Passo> {
        linhas.iter().map(|l| r.linha(l, t)).filter(|p| *p != Passo::Nada).collect()
    }

    #[test]
    fn toque_curto_longo_e_deslize() {
        let mut r = Rastreador::novo(&tela());
        assert_eq!(rodar(&mut r, &quadro(0x1a3, 100, Some("DOWN")), 0), vec![Passo::Inicio]);
        let fim = rodar(&mut r, &["EV_KEY       BTN_TOUCH            UP".into(), "EV_SYN       SYN_REPORT           00000000".into()], 100);
        assert_eq!(fim, vec![Passo::Fim(Gesto { celula: 3, tipo: "toque" })]);

        assert_eq!(rodar(&mut r, &quadro(10, 1590, Some("DOWN")), 1000), vec![Passo::Inicio]);
        let fim = rodar(&mut r, &quadro(12, 1590, Some("UP")), 1800);
        assert_eq!(fim, vec![Passo::Fim(Gesto { celula: 66, tipo: "toque_longo" })]);

        assert_eq!(rodar(&mut r, &quadro(100, 1500, Some("DOWN")), 2000), vec![Passo::Inicio]);
        assert!(rodar(&mut r, &quadro(100, 1000, None), 2100).is_empty());
        assert!(rodar(&mut r, &quadro(100, 500, None), 2200).is_empty());
        let fim = rodar(&mut r, &quadro(100, 400, Some("UP")), 2300);
        assert_eq!(fim, vec![Passo::Fim(Gesto { celula: 11 * 6, tipo: "deslize" })]);
    }

    #[test]
    fn hora_do_getevent_t_e_segundo_dedo() {
        let mut r = Rastreador::novo(&tela());
        let l = |s: &str| format!("[   100.000000] /dev/input/event3: {s}");
        let mut linhas = vec![l("EV_ABS       ABS_MT_SLOT          00000000")];
        linhas.extend(quadro(700, 10, Some("DOWN")).iter().map(|q| format!("[   100.000000] {q}")));
        // segundo dedo no slot 1 não mexe no ponto do primeiro
        linhas.push(l("EV_ABS       ABS_MT_SLOT          00000001"));
        linhas.push(l("EV_ABS       ABS_MT_POSITION_X    00000000"));
        linhas.push(l("EV_ABS       ABS_MT_POSITION_Y    00000600"));
        linhas.push(l("EV_SYN       SYN_REPORT           00000000"));
        linhas.push("[   100.700000] EV_KEY       BTN_TOUCH            UP".into());
        linhas.push("[   100.700000] EV_SYN       SYN_REPORT           00000000".into());
        let p = rodar(&mut r, &linhas, 0);
        assert_eq!(p, vec![Passo::Inicio, Passo::Fim(Gesto { celula: 5, tipo: "toque_longo" })]);
    }

    #[test]
    fn ligacao_devices_e_tailnet() {
        let d = parse_devices("List of devices attached\nSERIAL0001\tdevice\nIP_DO_CELULAR:5555\toffline\n\n");
        assert_eq!(d, vec![("SERIAL0001".to_string(), "device".to_string()), ("IP_DO_CELULAR:5555".to_string(), "offline".to_string())]);
        let j = r#"{"Peer":{"a":{"HostName":"pc-x","TailscaleIPs":["100.1.1.1"]},"b":{"HostName":"samsung-a12","DNSName":"samsung-a12.tail.ts.net.","TailscaleIPs":["fd7a::1","100.64.0.2"]}}}"#;
        assert_eq!(ip_da_tailnet(j), Some("100.64.0.2".to_string()));
        assert_eq!(ip_da_tailnet("lixo"), None);
        // nome novo (09/12) e o nó do cofre, que tem "a12" no nome mas não é o celular do adb
        let novo = r#"{"Peer":{"k1":{"HostName":"a12-cofre","DNSName":"a12-cofre.x.ts.net.","TailscaleIPs":["100.64.0.1"]},
            "k2":{"HostName":"Galaxy A12","DNSName":"galaxy-a12.x.ts.net.","TailscaleIPs":["fd7a::1","100.64.0.2"]}}}"#;
        assert_eq!(ip_da_tailnet(novo), Some("100.64.0.2".to_string()));
        assert!(so_leitura(SCRIPT_REDE_LOCAL));
    }

    #[test]
    fn sistema_do_celular() {
        let txt = "@@usb
 connected=true
 configured=true
 host_connected=false
 power_role=sink
 data_role=device
 power_role=source
@@con
ni{VPN CONNECTED
ni{MOBILE[LTE] CONNECTED
ni{WIFI CONNECTED
ni{Ethernet CONNECTED
@@wl
Link speed: 78
Link speed: 72
Frequency: 2412
@@eth
0
@@srv
ServiceRecord{a1 u0 com.android.phone
ServiceRecord{b2 u0 info.dvkr.screenstream
ServiceRecord{c3 u0 com.android.phone
@@inp
      Classes: KEYBOARD | TOUCH | TOUCH_MT
      Identifier: bus=0x001c, vendor=0x0000, product=0x0000
      Classes: KEYBOARD | DPAD | GAMEPAD | JOYSTICK
      Identifier: bus=0x0005, vendor=0x054c, product=0x0ce6
@@bt
  state: ON
@@pkg
491
@@proc
648
@@arm
i
/dev/block/mmcblk0p49  53762032  52713456  1048576  98% /system/usr/keychars/Generic.kcm
c
/dev/fuse             499855232 394997632 104857600  79% /storage/1A2B-3C4D
v 5
@@fim
";
        let v = parse_sistema(txt);
        let de = |k: &str| v.iter().find(|(c, _)| c == k).map(|(_, x)| *x);
        assert_eq!(de("usb.conectado"), Some(1.0));
        assert_eq!(de("usb.dados_host"), Some(0.0));
        assert_eq!(de("usb.fornece_energia"), Some(0.0));
        assert_eq!(de("rede.ativa.wifi"), Some(1.0));
        assert_eq!(de("rede.ativa.celular"), Some(1.0));
        assert_eq!(de("rede.ativa.ethernet"), Some(1.0));   // 06/12: o Android escreve "Ethernet" (minusculas)
        assert_eq!(de("wifi.link_mbps"), Some(78.0));
        assert_eq!(de("armazenamento.interna_livre_gb"), Some(1.0));
        assert_eq!(de("armazenamento.interna_uso_pct"), Some(98.0));
        assert_eq!(de("armazenamento.cartao_livre_gb"), Some(100.0));
        assert_eq!(de("armazenamento.cartao_uso_pct"), Some(79.0));
        assert_eq!(de("armazenamento.videos_na_interna"), Some(5.0));
        assert_eq!(de("apps.instalados"), Some(491.0));
        assert_eq!(de("proc.total"), Some(648.0));
        assert_eq!(de("servicos.rodando"), Some(3.0));
        assert_eq!(de("servicos.pacotes"), Some(2.0));
        assert_eq!(de("ligacao.screenstream_servicos"), Some(1.0));
        assert_eq!(de("entrada.gamepads_externos"), Some(1.0));
        assert_eq!(de("entrada.bluetooth"), Some(1.0));
        assert_eq!(de("bluetooth.ligado"), Some(1.0));
        let e = parse_entradas(secao(txt, "inp"));
        assert_eq!(e.len(), 1);
        assert_eq!(modelo_controle(&e[0].vid, &e[0].pid), Some("dualsense_ps5"));
        assert!(v.iter().all(|(k, _)| crate::privacidade::chave_valida(k)));
    }

    #[test]
    fn so_comandos_de_leitura() {
        assert!(so_leitura(SCRIPT_BASICO));
        assert!(so_leitura(SCRIPT_ESTADO));
        assert!(so_leitura(SCRIPT_SENSORES));
        assert!(so_leitura(&script_episodios(-1)));
        assert!(so_leitura(&script_episodios(42)));
        assert!(so_leitura("timeout 60 getevent -lt /dev/input/event3"));
        assert!(so_leitura("pkill -x getevent; timeout 60 getevent -lt /dev/input/event3"));
        assert!(!so_leitura("pkill -x adbd"));
        assert!(!so_leitura("pkill getevent"));
        assert!(!so_leitura("pkill -x getevent -9"));
        assert!(!so_leitura("pkill -f getevent"));
        assert!(so_leitura("getevent -pl; echo @@fim"));
        assert!(so_leitura(&script_sistema(true)));
        assert!(so_leitura(&script_sistema(false)));
        assert!(so_leitura("dumpsys usb | grep -o -E '(a|b)=[a-z]+'"));
        for ruim in [
            "'rm' -rf /sdcard",
            "grep 'x' ; reboot",
            "echo 'sem fim",
            "sh -c 'rm x'",
            "am start -n x/y",
            "input tap 1 1",
            "pm list packages",
            "settings put global x 1",
            "svc wifi disable",
            "reboot",
            "rm -rf /sdcard",
            "echo x > /data/local/tmp/a",
            "dumpsys battery; am force-stop x",
            "dumpsys battery | sh",
            "timeout 5 rm x",
            "echo `id`",
            "X=1; reboot",
        ] {
            assert!(!so_leitura(ruim), "deveria recusar: {ruim}");
        }
    }

    #[test]
    fn basico_processa_saida_ficticia() {
        let comp = Arc::new(Compartilhado::novo("X", true, false));
        let mut b = Basico { serial: "X".into(), disp: "a12".into(), comp: comp.clone(), fora: false, stat: None, rede: None, rotacao: None, app: None, rede_t: None, botoes_t: None };
        let montar = |stat: &str, rot: &str| {
            format!(
                "@@bat\n{BATERIA}@@term\n{TERMICAS}@@mem\nMemAvailable: 1024 kB\n@@load\n1.5 1 1 1/1 1\n@@stat\n{stat}\n@@net\n{NET}@@power\n  mWakefulness=Awake\n@@win\n{}\n@@wifi\nRSSI: -50\n@@fim\n",
                JANELA.replace("ROTATION_90", rot)
            )
        };
        let t0 = Instant::now();
        let mut saida = Vec::new();
        b.processar(&montar("cpu  100 0 100 700 100 0 0 0", "ROTATION_0"), t0, &mut saida);
        let tem = |s: &[Registro], k: &str| s.iter().any(|r| matches!(r, Registro::Valor { chave, .. } if chave == k));
        assert!(tem(&saida, "bateria.nivel_pct") && tem(&saida, "temp.ap_c") && tem(&saida, "wifi.rssi_dbm"));
        assert!(!tem(&saida, "cpu.total_pct")); // 1ª leitura não tem delta
        assert!(saida.iter().any(|r| matches!(r, Registro::UsoApp { app, segundos, .. } if app == "com.exemplo.app" && *segundos == 60.0)));
        assert!(comp.tela_ligada.load(Ordering::Relaxed));
        let mut saida = Vec::new();
        b.processar(&montar("cpu  200 0 200 1400 200 0 0 0", "ROTATION_1"), t0 + Duration::from_secs(60), &mut saida);
        assert!(saida.iter().any(|r| matches!(r, Registro::Valor { chave, valor, .. } if chave == "cpu.total_pct" && (*valor - 20.0).abs() < 1e-9)));
        assert!(saida.iter().any(|r| matches!(r, Registro::Valor { chave, valor, .. } if chave == "rede.rx_kbs" && *valor == 0.0)));
        assert!(saida.iter().any(|r| matches!(r, Registro::Evento { tipo, .. } if tipo == "rotacao_mudou")));
        // todo evento passa pela trava de privacidade
        for r in &saida {
            if let Registro::Evento { detalhe, .. } = r {
                assert!(privacidade::detalhe_seguro(detalhe));
            }
        }
    }

    #[test]
    fn secoes() {
        let t = "@@a\nlinha1\n@@b\nlinha2\nlinha3\n@@fim\n";
        assert_eq!(secao(t, "a"), "linha1\n");
        assert_eq!(secao(t, "b"), "linha2\nlinha3\n");
        assert_eq!(secao(t, "z"), "");
        assert_eq!(saneado("Ear Hover (ProToS)", 40), "ear_hover_protos");
    }
}

#[cfg(test)]
mod testes_logs_root {
    use super::*;

    #[test]
    fn logcat_so_de_leitura() {
        assert!(so_leitura(&script_logs(1_796_130_000)));
        assert!(so_leitura(SCRIPT_TEM_SU));
        assert!(so_leitura(SCRIPT_ROOT) && !SCRIPT_ROOT.contains('\''));
        assert!(so_leitura("logcat -d -b crash -t 100"));
        for ruim in [
            "logcat -c",
            "logcat -d -c",
            "logcat -b crash",
            "logcat -d -G 16M",
            "logcat -d -f /sdcard/x",
            "logcat -d '-c'",
            "timeout 5 logcat -c",
            "logcat -d -b radio",
            "logcat -d -P '~'",
        ] {
            assert!(!so_leitura(ruim), "deveria recusar: {ruim}");
        }
        // root: script com aspas ou escrita nunca chega ao su
        assert!(adb_shell_root("x", "cat /proc/1/stat'; reboot; echo '@@fim", 10).is_err());
        assert!(adb_shell_root("x", "echo a > /data/x; echo @@fim", 10).is_err());
    }

    const LOG: &str = "         1796130151.534  1436  1475 I ActivityTaskManager: Displayed com.whatsapp.w4b/com.whatsapp.Conversation: +1s179ms
         1796130160.370  1436  1475 I ActivityTaskManager: Displayed com.whatsapp.w4b/com.whatsapp.Conversation: +368ms
         1796130170.000  1436  1475 E ActivityManager: ANR in com.exemplo.jogo:servico
         1796130171.000  9999  9999 E AndroidRuntime: Process: com.exemplo.jogo
         1796130172.000  8888  8888 F DEBUG   : pid: 8888, tid: 8890, name: RenderThread  >>> com.exemplo.jogo <<<
         1796130173.000  7777  7777 F DEBUG   : pid: 7777, tid: 7777, name: x  >>> /system/bin/surfaceflinger --arg secreto <<<
         1796130174.000  1436  1475 E AndroidRuntime: Process: aluno@escola.sp.gov.br
lixo sem formato
@@fim";

    #[test]
    fn logs_viram_itens_sem_texto() {
        let v = parse_logs(LOG);
        assert_eq!(v.len(), 6, "{v:?}");
        assert_eq!(v[0], ItemLog::Abriu { ts: 1_796_130_151.534, app: "com.whatsapp.w4b".into(), ms: 1179 });
        assert_eq!(v[1], ItemLog::Abriu { ts: 1_796_130_160.370, app: "com.whatsapp.w4b".into(), ms: 368 });
        assert_eq!(v[2], ItemLog::Erro { ts: 1_796_130_170.0, app: "com.exemplo.jogo".into(), tipo: "anr" });
        assert_eq!(v[3], ItemLog::Erro { ts: 1_796_130_171.0, app: "com.exemplo.jogo".into(), tipo: "crash" });
        assert_eq!(v[4], ItemLog::Erro { ts: 1_796_130_172.0, app: "com.exemplo.jogo".into(), tipo: "nativo" });
        assert_eq!(v[5], ItemLog::Erro { ts: 1_796_130_173.0, app: "surfaceflinger".into(), tipo: "nativo" });
        assert_eq!(parse_duracao_ms("+1m2s3ms"), Some(62_003));
        assert_eq!(parse_duracao_ms("+abc"), None);
        assert_eq!(parse_duracao_ms("+12x"), None);
    }

    #[test]
    fn logs_viram_registros_uma_vez() {
        let itens = parse_logs(LOG);
        let (regs, marca) = registros_logs("a12", &itens, Some(1_796_130_155.0));
        assert_eq!(marca, Some(1_796_130_173.0));
        let tipos: Vec<&str> = regs.iter().filter_map(|r| if let Registro::Evento { tipo, .. } = r { Some(tipo.as_str()) } else { None }).collect();
        assert_eq!(tipos, ["app_abriu", "app_erro", "app_erro", "app_erro", "app_erro"]);
        assert!(regs.contains(&Registro::Valor { disp: "a12".into(), chave: "app.abrir_ms.com_whatsapp_w4b".into(), valor: 368.0 }));
        assert!(regs.contains(&Registro::Valor { disp: "a12".into(), chave: "erros.nativo_n".into(), valor: 2.0 }));
        for r in &regs {
            if let Registro::Evento { detalhe, .. } = r {
                assert!(privacidade::detalhe_seguro(detalhe));
                assert!(!detalhe.to_string().contains("secreto") && !detalhe.to_string().contains("RenderThread"));
            }
        }
        // 2ª leitura com as mesmas linhas: nada repetido
        let (regs2, _) = registros_logs("a12", &itens, marca);
        assert!(regs2.iter().all(|r| matches!(r, Registro::Valor { valor, .. } if *valor == 0.0)));
    }

    const ROOT: &str = "@@zonas
==> /sys/class/thermal/thermal_zone0/type <==
mtktscpu

==> /sys/class/thermal/thermal_zone1/type <==
battery

==> /sys/class/thermal/thermal_zone2/type <==
mtktscpu

==> /sys/class/thermal/thermal_zone0/temp <==
45123

==> /sys/class/thermal/thermal_zone1/temp <==
31000

==> /sys/class/thermal/thermal_zone2/temp <==
-274000
@@freq
==> /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor <==
schedutil

==> /sys/devices/system/cpu/cpu4/cpufreq/scaling_governor <==
performance

==> /sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq <==
1484000

==> /sys/devices/system/cpu/cpu4/cpufreq/scaling_cur_freq <==
2000000
@@stat
1 (init) S 0 0 0 0 -1 1077952768 203185 0 0 0 50 30 0 0 20 0 1 0 5 100 500 0
2 (kthreadd) S 0 0 0 0 -1 0 0 0 0 0 7 3 0 0 20 0 1 0 2 0 0 0
300 (Thread (x) y) S 1 0 0 0 -1 0 0 0 0 0 100 50 0 0 20 0 1 0 900 0 25600 0
301 (ackage.jogo) S 1 0 0 0 -1 0 0 0 0 0 10 10 0 0 20 0 1 0 901 0 2560 0
@@cmd
==> /proc/1/cmdline <==
/system/bin/init\0second_stage\0
==> /proc/2/cmdline <==

==> /proc/300/cmdline <==
com.exemplo.jogo\0
==> /proc/301/cmdline <==
com.exemplo.jogo:servico\0
@@fim";

    fn root() -> RootCel {
        RootCel {
            disp: "a12".into(),
            comp: Arc::new(Compartilhado::novo("x", true, true)),
            ultimo_teste: None,
            ligado: true,
            antes: HashMap::new(),
            t_antes: None,
            governors: HashMap::new(),
        }
    }

    #[test]
    fn root_zonas_freq_e_processos() {
        let txt = ROOT.replace("\\0", "\0");
        assert_eq!(parse_zonas(secao(&txt, "zonas")), vec![("temp.zona.mtktscpu".into(), 45.123), ("temp.zona.battery".into(), 31.0)]);
        let mut r = root();
        let t0 = Instant::now();
        let mut s = Vec::new();
        r.processar(&txt, t0, &mut s);
        assert!(s.contains(&Registro::Valor { disp: "a12".into(), chave: "cpu.freq_mhz.cpu4".into(), valor: 2000.0 }));
        assert_eq!(s.iter().filter(|x| matches!(x, Registro::Evento { tipo, .. } if tipo == "governor_mudou")).count(), 2);
        // RAM: os dois processos do jogo somados (25600 + 2560 páginas de 4 KB = 110 MB)
        assert!(s.contains(&Registro::Valor { disp: "a12".into(), chave: "proc.ram_mb.com_exemplo_jogo".into(), valor: 110.0 }));
        assert!(s.iter().all(|x| !matches!(x, Registro::Valor { chave, .. } if chave.contains("second_stage"))));
        // 2ª amostra 10 s depois: jogo gastou +200 ticks = 20 % de um núcleo; governor igual = sem evento
        let txt2 = txt.replace("300 (Thread (x) y) S 1 0 0 0 -1 0 0 0 0 0 100 50", "300 (Thread (x) y) S 1 0 0 0 -1 0 0 0 0 0 250 100");
        let mut s2 = Vec::new();
        r.processar(&txt2, t0 + Duration::from_secs(10), &mut s2);
        assert!(s2.contains(&Registro::Valor { disp: "a12".into(), chave: "proc.cpu_pct.com_exemplo_jogo".into(), valor: 20.0 }));
        assert!(!s2.iter().any(|x| matches!(x, Registro::Evento { .. })));
        assert!(s2.iter().all(|x| match x {
            Registro::Valor { chave, .. } => privacidade::chave_valida(chave),
            _ => true,
        }));
    }

    #[test]
    fn su_presente() {
        assert!(!parse_tem_su("@@fim\n"));
        assert!(parse_tem_su("/debug_ramdisk/su\n@@fim\n"));
        assert!(!parse_tem_su("ls: /sbin/su: No such file or directory\n@@fim"));
    }
}
