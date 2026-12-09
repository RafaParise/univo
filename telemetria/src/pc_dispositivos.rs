//! Fontes do PC para "cada recurso e serviço" (pedido do Rafael, 29/11/2026): serviços do Windows, dispositivos USB
//! (com a porta e o hub de cada um: o hub Ugreen CM512 e as suas portas) e adaptadores de rede (cabo do FortiGate,
//! Ethernet do hub, Wi-Fi, Tailscale), com velocidade do link e tráfego por adaptador.
//!
//! Privacidade: nome de serviço, VID:PID e descrição que o próprio aparelho USB informa, nome do adaptador. Nunca
//! número de série do USB, MAC, IP nem nome de rede Wi-Fi. Sem administrador (tudo isso o usuário comum lê).

use crate::coleta::{Fonte, Registro};
use std::collections::HashMap;
use std::time::{Duration, Instant};

const DISP: &str = "pc";
/// No máximo tantos eventos por coleta (um driver que liga e desliga sem parar não enche o banco).
const EVENTOS_MAX: usize = 30;

fn valor(chave: &str, v: f64) -> Registro {
    Registro::Valor { disp: DISP.into(), chave: chave.into(), valor: v }
}

fn evento(tipo: &str, detalhe: serde_json::Value) -> Registro {
    Registro::Evento { disp: DISP.into(), tipo: tipo.into(), detalhe }
}

// =====================================================================================================================
// Parte pura (testada)
// =====================================================================================================================

/// Nome do serviço sem o sufixo por usuário (`CDPUserSvc_4f2a1` -> `CDPUserSvc`), para o nome não mudar a cada logon.
pub fn servico_estavel(nome: &str) -> String {
    if let Some((base, suf)) = nome.rsplit_once('_') {
        if !base.is_empty() && (4..=8).contains(&suf.len()) && suf.chars().all(|c| c.is_ascii_hexdigit()) {
            return base.to_string();
        }
    }
    nome.to_string()
}

pub fn estado_servico(codigo: u32) -> &'static str {
    match codigo {
        1 => "parado",
        2 => "iniciando",
        3 => "parando",
        4 => "rodando",
        5 => "continuando",
        6 => "pausando",
        7 => "pausado",
        _ => "desconhecido",
    }
}

/// Diferença entre duas fotos {serviço: estado}. Devolve (serviço, antes, depois); serviço novo vem com antes = None.
pub fn mudancas_servicos<'a>(
    antes: &'a HashMap<String, u32>,
    agora: &'a HashMap<String, u32>,
) -> Vec<(&'a str, Option<u32>, Option<u32>)> {
    let mut v: Vec<(&str, Option<u32>, Option<u32>)> = Vec::new();
    for (nome, &e) in agora {
        match antes.get(nome) {
            Some(&a) if a == e => {}
            a => v.push((nome.as_str(), a.copied(), Some(e))),
        }
    }
    for (nome, &a) in antes {
        if !agora.contains_key(nome) {
            v.push((nome.as_str(), Some(a), None));
        }
    }
    v.sort();
    v
}

/// Do identificador `USB\VID_0BDA&PID_8153\000001` tira ("0bda", "8153"). O número de série (3ª parte) nunca sai.
pub fn vid_pid(id: &str) -> Option<(String, String)> {
    let meio = id.split('\\').nth(1)?.to_ascii_uppercase();
    let vid = meio.split('&').find_map(|p| p.strip_prefix("VID_"))?;
    let pid = meio.split('&').find_map(|p| p.strip_prefix("PID_"))?;
    let ok = |s: &str| s.len() == 4 && s.chars().all(|c| c.is_ascii_hexdigit());
    (ok(vid) && ok(pid)).then(|| (vid.to_ascii_lowercase(), pid.to_ascii_lowercase()))
}

/// Interface de um aparelho composto (`...&MI_01`): não conta como aparelho à parte.
pub fn e_interface(id: &str) -> bool {
    id.split('\\').nth(1).map(|m| m.to_ascii_uppercase().contains("&MI_")).unwrap_or(false)
}

/// `Port_#0002.Hub_#0003` -> (porta 2, hub 3).
pub fn porta_hub(loc: &str) -> (Option<u32>, Option<u32>) {
    let num = |marca: &str| {
        loc.split('.')
            .find_map(|p| p.trim().strip_prefix(marca))
            .and_then(|n| n.trim_start_matches('0').parse::<u32>().ok().or(Some(0)))
    };
    (num("Port_#"), num("Hub_#"))
}

/// Texto curto e seguro para descrição de aparelho/adaptador (sem `@`, sem `://`, até 60 caracteres).
pub fn texto_seguro(s: &str) -> String {
    let t: String = s.chars().filter(|c| !c.is_control()).take(60).collect();
    if t.contains('@') || t.contains("://") { "(oculto)".into() } else { t.trim().to_string() }
}

/// Nome de adaptador vira pedaço de chave `[a-z0-9_]` (até 24): "Cabo FortiGate 60D" -> "cabo_fortigate_60d".
pub fn slug(nome: &str) -> String {
    let mut s = String::new();
    for c in nome.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('_') && !s.is_empty() {
            s.push('_');
        }
    }
    let s: String = s.trim_end_matches('_').chars().take(24).collect();
    let s = s.trim_end_matches('_').to_string();
    if s.is_empty() { "sem_nome".into() } else { s }
}

pub fn tipo_adaptador(tipo: u32, descricao: &str) -> &'static str {
    let usb = descricao.to_ascii_lowercase().contains("usb");
    match tipo {
        6 if usb => "ethernet_usb",
        6 => "ethernet",
        71 => "wifi",
        53 => "virtual",
        _ => "outro",
    }
}

/// Uma leitura de adaptador (só números e nome).
#[derive(Clone, Debug, PartialEq)]
pub struct Adaptador {
    pub nome: String,
    pub descricao: String,
    pub tipo: &'static str,
    pub conectado: bool,
    pub mbps: f64,
    pub rx: u64,
    pub tx: u64,
    pub erros: u64,
}

// =====================================================================================================================
// Serviços do Windows
// =====================================================================================================================

#[derive(Default)]
pub struct Servicos {
    antes: Option<HashMap<String, u32>>,
}

impl Servicos {
    pub fn processar(&mut self, agora: HashMap<String, u32>, saida: &mut Vec<Registro>) {
        let rodando = agora.values().filter(|&&e| e == 4).count();
        saida.push(valor("servicos.total", agora.len() as f64));
        saida.push(valor("servicos.rodando", rodando as f64));
        if let Some(antes) = &self.antes {
            let mud = mudancas_servicos(antes, &agora);
            let total = mud.len();
            for (nome, a, d) in mud.into_iter().take(EVENTOS_MAX) {
                saida.push(evento(
                    "servico_mudou",
                    serde_json::json!({
                        "servico": texto_seguro(nome),
                        "de": a.map(estado_servico).unwrap_or("(novo)"),
                        "para": d.map(estado_servico).unwrap_or("(removido)"),
                    }),
                ));
            }
            if total > EVENTOS_MAX {
                saida.push(valor("servicos.mudancas_cortadas", (total - EVENTOS_MAX) as f64));
            }
        }
        self.antes = Some(agora);
    }
}

impl Fonte for Servicos {
    fn nome(&self) -> &str {
        "pc.servicos"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(60)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let foto = sistema::servicos()?;
        self.processar(foto, saida);
        Ok(())
    }
}

// =====================================================================================================================
// USB (aparelhos, portas e hubs)
// =====================================================================================================================

/// Um aparelho USB presente: chave interna (o identificador completo, só na memória) e o que pode ser gravado.
#[derive(Clone, Debug)]
pub struct AparelhoUsb {
    pub vid: String,
    pub pid: String,
    pub descricao: String,
    pub porta: Option<u32>,
    pub hub: Option<u32>,
    pub e_hub: bool,
}

#[derive(Default)]
pub struct Usb {
    antes: Option<HashMap<String, AparelhoUsb>>,
}

impl Usb {
    pub fn processar(&mut self, agora: HashMap<String, AparelhoUsb>, saida: &mut Vec<Registro>) {
        let hubs = agora.values().filter(|a| a.e_hub).count();
        saida.push(valor("usb.aparelhos", (agora.len() - hubs) as f64));
        saida.push(valor("usb.hubs", hubs as f64));
        if let Some(antes) = &self.antes {
            let mut n = 0;
            let detalhe = |a: &AparelhoUsb| {
                serde_json::json!({
                    "vid": a.vid, "pid": a.pid, "descricao": a.descricao,
                    "porta": a.porta, "hub": a.hub, "e_hub": a.e_hub,
                })
            };
            for (id, a) in &agora {
                if !antes.contains_key(id) && n < EVENTOS_MAX {
                    saida.push(evento("usb_conectado", detalhe(a)));
                    n += 1;
                }
            }
            for (id, a) in antes {
                if !agora.contains_key(id) && n < EVENTOS_MAX {
                    saida.push(evento("usb_desconectado", detalhe(a)));
                    n += 1;
                }
            }
        }
        self.antes = Some(agora);
    }
}

impl Fonte for Usb {
    fn nome(&self) -> &str {
        "pc.usb"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(15)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let foto = sistema::usb()?;
        self.processar(foto, saida);
        Ok(())
    }
}

// =====================================================================================================================
// Adaptadores de rede
// =====================================================================================================================

#[derive(Default)]
pub struct Adaptadores {
    antes: Option<(HashMap<String, Adaptador>, Instant)>,
}

impl Adaptadores {
    pub fn processar(&mut self, agora: Vec<Adaptador>, t: Instant, saida: &mut Vec<Registro>) {
        let mapa: HashMap<String, Adaptador> = agora.into_iter().map(|a| (slug(&a.nome), a)).collect();
        let conectados = mapa.values().filter(|a| a.conectado).count();
        saida.push(valor("rede.adaptadores_conectados", conectados as f64));
        for (k, a) in &mapa {
            saida.push(valor(&format!("rede.if.{k}.conectado"), if a.conectado { 1.0 } else { 0.0 }));
            if a.conectado {
                saida.push(valor(&format!("rede.if.{k}.link_mbps"), a.mbps));
            }
        }
        if let Some((antes, t0)) = &self.antes {
            let dt = t.saturating_duration_since(*t0).as_secs_f64();
            for (k, a) in &mapa {
                let Some(b) = antes.get(k) else { continue };
                if dt > 0.5 && a.conectado {
                    // contador zerado (adaptador reiniciado) = sem amostra
                    if let (Some(drx), Some(dtx)) = (a.rx.checked_sub(b.rx), a.tx.checked_sub(b.tx)) {
                        saida.push(valor(&format!("rede.if.{k}.rx_kbs"), drx as f64 / dt / 1024.0));
                        saida.push(valor(&format!("rede.if.{k}.tx_kbs"), dtx as f64 / dt / 1024.0));
                    }
                    if let Some(de) = a.erros.checked_sub(b.erros).filter(|&d| d > 0) {
                        saida.push(valor(&format!("rede.if.{k}.erros"), de as f64));
                    }
                }
                if a.conectado != b.conectado || (a.conectado && a.mbps != b.mbps) {
                    saida.push(evento(
                        "adaptador_mudou",
                        serde_json::json!({
                            "adaptador": texto_seguro(&a.nome), "descricao": texto_seguro(&a.descricao),
                            "tipo": a.tipo, "conectado": a.conectado, "mbps": a.mbps, "antes_mbps": b.mbps,
                        }),
                    ));
                }
            }
            for (k, a) in &mapa {
                if !antes.contains_key(k) {
                    saida.push(evento(
                        "adaptador_novo",
                        serde_json::json!({"adaptador": texto_seguro(&a.nome), "descricao": texto_seguro(&a.descricao),
                            "tipo": a.tipo, "conectado": a.conectado, "mbps": a.mbps}),
                    ));
                }
            }
            for (k, b) in antes {
                if !mapa.contains_key(k) {
                    saida.push(evento(
                        "adaptador_sumiu",
                        serde_json::json!({"adaptador": texto_seguro(&b.nome), "tipo": b.tipo}),
                    ));
                }
            }
        }
        self.antes = Some((mapa, t));
    }
}

impl Fonte for Adaptadores {
    fn nome(&self) -> &str {
        "pc.adaptadores"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(10)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let lista = sistema::adaptadores()?;
        self.processar(lista, Instant::now(), saida);
        Ok(())
    }
}

pub fn fontes() -> Vec<Box<dyn Fonte>> {
    #[allow(unused_mut)]
    let mut v: Vec<Box<dyn Fonte>> = vec![Box::new(Servicos::default()), Box::new(Usb::default()), Box::new(Adaptadores::default())];
    #[cfg(not(windows))]
    v.push(Box::new(WifiLinux::default()));
    v
}

// =====================================================================================================================
// Wi-Fi do PC no Linux (01/12/2026): estado da placa e do Wi-Fi Direct (p2p-dev), sinal e frequência
// =====================================================================================================================
//
// Privacidade: do `nmcli` só TIPO e ESTADO (o nome da placa vira "wifi"/"p2p"); do `iw dev X link` só as linhas
// signal, freq e bitrate. O nome da rede (SSID) e o endereço do roteador (BSSID) nunca são lidos para registro.

/// Estado do NetworkManager em número (100 conectado, 50 conectando, 30 desconectado, 20 indisponível, 10 sem gerência).
#[cfg(not(windows))]
pub fn estado_nm(estado: &str) -> u32 {
    match estado {
        "connected" => 100,
        e if e.starts_with("connecting") => 50,
        "disconnected" | "deactivating" => 30,
        "unavailable" => 20,
        "unmanaged" => 10,
        _ => 0,
    }
}

/// `nmcli -t -f DEVICE,TYPE,STATE device`: (placa wifi, estado da wifi, estado do p2p). Só a 1ª de cada tipo.
#[cfg(not(windows))]
pub fn ler_nmcli(saida: &str) -> (Option<String>, Option<u32>, Option<u32>) {
    let (mut placa, mut wifi, mut p2p) = (None, None, None);
    for l in saida.lines() {
        let c: Vec<&str> = l.splitn(3, ':').collect();
        let [dev, tipo, estado] = c[..] else { continue };
        match tipo {
            "wifi" if wifi.is_none() => {
                placa = Some(dev.to_string());
                wifi = Some(estado_nm(estado));
            }
            "wifi-p2p" if p2p.is_none() => p2p = Some(estado_nm(estado)),
            _ => {}
        }
    }
    (placa, wifi, p2p)
}

/// Do `iw dev X link`: sinal (dBm), frequência (MHz) e taxas rx/tx (Mbit/s). SSID e BSSID ficam de fora.
#[cfg(not(windows))]
pub fn ler_iw_link(saida: &str) -> Vec<(&'static str, f64)> {
    let mut v = Vec::new();
    for l in saida.lines().map(str::trim) {
        let (chave, resto) = if let Some(r) = l.strip_prefix("signal:") {
            ("wifi.sinal_dbm", r)
        } else if let Some(r) = l.strip_prefix("freq:") {
            ("wifi.freq_mhz", r)
        } else if let Some(r) = l.strip_prefix("rx bitrate:") {
            ("wifi.rx_mbps", r)
        } else if let Some(r) = l.strip_prefix("tx bitrate:") {
            ("wifi.tx_mbps", r)
        } else {
            continue;
        };
        if let Some(n) = resto.split_whitespace().next().and_then(|n| n.parse::<f64>().ok()) {
            v.push((chave, n));
        }
    }
    v
}

#[cfg(not(windows))]
#[derive(Default)]
pub struct WifiLinux {
    anterior: [Option<u32>; 2],
}

#[cfg(not(windows))]
impl Fonte for WifiLinux {
    fn nome(&self) -> &str {
        "pc.wifi"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(30)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let r = std::process::Command::new("nmcli")
            .args(["-t", "-f", "DEVICE,TYPE,STATE", "device"])
            .output()
            .map_err(|e| format!("nmcli: {e}"))?;
        let (placa, wifi, p2p) = ler_nmcli(&String::from_utf8_lossy(&r.stdout));
        for (i, (chave, papel, estado)) in [("wifi.estado", "wifi", wifi), ("wifi.p2p_estado", "p2p", p2p)].into_iter().enumerate() {
            let Some(e) = estado else { continue };
            saida.push(valor(chave, e as f64));
            if let Some(a) = self.anterior[i].filter(|&a| a != e) {
                saida.push(evento("wifi_mudou", serde_json::json!({"placa": papel, "de": a, "para": e})));
            }
            self.anterior[i] = Some(e);
        }
        if let (Some(p), Some(100)) = (placa, wifi) {
            if let Ok(s) = std::process::Command::new("iw").args(["dev", &p, "link"]).output() {
                for (k, n) in ler_iw_link(&String::from_utf8_lossy(&s.stdout)) {
                    saida.push(valor(k, n));
                }
            }
        }
        Ok(())
    }
}

#[cfg(all(test, not(windows)))]
mod testes_wifi {
    use super::*;

    #[test]
    fn nmcli_vira_estados_sem_nome_de_rede() {
        let s = "enp5s0:ethernet:connected\nwlp4s0:wifi:connected\ntailscale0:tun:connected (externally)\n\
                 p2p-dev-wlp4s0:wifi-p2p:disconnected\n";
        assert_eq!(ler_nmcli(s), (Some("wlp4s0".into()), Some(100), Some(30)));
        assert_eq!(ler_nmcli("wlp4s0:wifi:connecting (getting IP configuration)\n").1, Some(50));
        assert_eq!(ler_nmcli(""), (None, None, None));
    }

    #[test]
    fn iw_so_sinal_frequencia_e_taxas() {
        let s = "Connected to aa:bb:cc:dd:ee:ff (on wlp4s0)\n\tSSID: Rede da Escola\n\tfreq: 5180.0\n\tsignal: -39 dBm\n\
                 \trx bitrate: 1921.5 MBit/s 160MHz\n\ttx bitrate: 2401.9 MBit/s 160MHz\n";
        let v = ler_iw_link(s);
        assert_eq!(v, vec![("wifi.freq_mhz", 5180.0), ("wifi.sinal_dbm", -39.0), ("wifi.rx_mbps", 1921.5), ("wifi.tx_mbps", 2401.9)]);
        assert!(v.iter().all(|(k, _)| crate::privacidade::chave_valida(k)));
    }
}

// =====================================================================================================================
// A parte que conversa com o Windows
// =====================================================================================================================

#[cfg(windows)]
mod sistema {
    use super::*;
    use windows::Win32::Devices::DeviceAndDriverInstallation::{
        CM_GETIDLIST_FILTER_ENUMERATOR, CM_GETIDLIST_FILTER_PRESENT, CM_Get_DevNode_PropertyW, CM_Get_Device_ID_ListW,
        CM_Get_Device_ID_List_SizeW, CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CR_SUCCESS,
    };
    use windows::Win32::Devices::Properties::{
        DEVPKEY_Device_BusReportedDeviceDesc, DEVPKEY_Device_DeviceDesc, DEVPKEY_Device_LocationInfo, DEVPROPTYPE,
    };
    use windows::Win32::Foundation::{DEVPROPKEY, NO_ERROR};
    use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
    use windows::Win32::System::Services::{
        CloseServiceHandle, ENUM_SERVICE_STATUS_PROCESSW, EnumServicesStatusExW, OpenSCManagerW, SC_ENUM_PROCESS_INFO,
        SC_MANAGER_ENUMERATE_SERVICE, SERVICE_STATE_ALL, SERVICE_WIN32,
    };
    use windows::core::{PCWSTR, w};

    fn texto_w(p: *const u16) -> String {
        if p.is_null() {
            return String::new();
        }
        // SAFETY: ponteiro de texto terminado em zero devolvido pelo Windows, válido enquanto o buffer existe
        unsafe { PCWSTR(p).to_string().unwrap_or_default() }
    }

    fn texto_arr(a: &[u16]) -> String {
        let fim = a.iter().position(|&c| c == 0).unwrap_or(a.len());
        String::from_utf16_lossy(&a[..fim])
    }

    pub fn servicos() -> Result<HashMap<String, u32>, String> {
        // SAFETY: chamadas Win32 com buffers do tamanho pedido pelo próprio Windows; o handle é fechado no fim
        unsafe {
            let scm = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_ENUMERATE_SERVICE)
                .map_err(|e| format!("OpenSCManager: {e}"))?;
            let mut precisa = 0u32;
            let mut qtd = 0u32;
            let mut retomar = 0u32;
            let _ = EnumServicesStatusExW(
                scm, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_STATE_ALL, None, &mut precisa, &mut qtd,
                Some(&mut retomar), PCWSTR::null(),
            );
            let mut buf = vec![0u8; precisa as usize + 4096];
            retomar = 0;
            let r = EnumServicesStatusExW(
                scm, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_STATE_ALL, Some(&mut buf), &mut precisa, &mut qtd,
                Some(&mut retomar), PCWSTR::null(),
            );
            let mut mapa = HashMap::new();
            if r.is_ok() {
                let itens = std::slice::from_raw_parts(buf.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW, qtd as usize);
                for s in itens {
                    let nome = servico_estavel(&texto_w(s.lpServiceName.0));
                    if !nome.is_empty() {
                        mapa.insert(nome, s.ServiceStatusProcess.dwCurrentState.0);
                    }
                }
            }
            let _ = CloseServiceHandle(scm);
            r.map_err(|e| format!("EnumServicesStatusEx: {e}"))?;
            Ok(mapa)
        }
    }

    fn propriedade(dev: u32, chave: &DEVPROPKEY) -> Option<String> {
        let mut tipo = DEVPROPTYPE::default();
        let mut buf = vec![0u16; 256];
        let mut tam = (buf.len() * 2) as u32;
        // SAFETY: buffer de 512 bytes; o tamanho vai junto e o Windows não escreve além dele
        let r = unsafe { CM_Get_DevNode_PropertyW(dev, chave, &mut tipo, Some(buf.as_mut_ptr() as *mut u8), &mut tam, 0) };
        (r == CR_SUCCESS).then(|| texto_arr(&buf)).filter(|s| !s.is_empty())
    }

    pub fn usb() -> Result<HashMap<String, AparelhoUsb>, String> {
        let filtro = w!("USB");
        let flags = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
        let mut tam = 0u32;
        // SAFETY: tamanho pedido antes; a lista vem em um buffer desse tamanho
        let r = unsafe { CM_Get_Device_ID_List_SizeW(&mut tam, filtro, flags) };
        if r != CR_SUCCESS {
            return Err(format!("CM_Get_Device_ID_List_Size: {}", r.0));
        }
        let mut buf = vec![0u16; tam as usize + 256];
        let r = unsafe { CM_Get_Device_ID_ListW(filtro, &mut buf, flags) };
        if r != CR_SUCCESS {
            return Err(format!("CM_Get_Device_ID_List: {}", r.0));
        }
        let mut mapa = HashMap::new();
        for id in buf.split(|&c| c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy) {
            if e_interface(&id) {
                continue;
            }
            let id_up = id.to_ascii_uppercase();
            let e_hub = id_up.contains("ROOT_HUB");
            let (vid, pid) = vid_pid(&id).unwrap_or_else(|| ("raiz".into(), "hub".into()));
            let mut dev = 0u32;
            let mut wid: Vec<u16> = id.encode_utf16().chain(std::iter::once(0)).collect();
            // SAFETY: identificador terminado em zero
            let ok = unsafe { CM_Locate_DevNodeW(&mut dev, PCWSTR(wid.as_mut_ptr()), CM_LOCATE_DEVNODE_NORMAL) };
            let (descricao, porta, hub) = if ok == CR_SUCCESS {
                let d = propriedade(dev, &DEVPKEY_Device_BusReportedDeviceDesc)
                    .or_else(|| propriedade(dev, &DEVPKEY_Device_DeviceDesc))
                    .unwrap_or_default();
                let (p, h) = propriedade(dev, &DEVPKEY_Device_LocationInfo).map(|l| porta_hub(&l)).unwrap_or((None, None));
                (d, p, h)
            } else {
                (String::new(), None, None)
            };
            let e_hub = e_hub || descricao.to_ascii_lowercase().contains("hub");
            mapa.insert(id, AparelhoUsb { vid, pid, descricao: texto_seguro(&descricao), porta, hub, e_hub });
        }
        Ok(mapa)
    }

    pub fn adaptadores() -> Result<Vec<Adaptador>, String> {
        let mut tabela: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        // SAFETY: o Windows aloca a tabela; liberada com FreeMibTable no fim
        let r = unsafe { GetIfTable2(&mut tabela) };
        if r != NO_ERROR || tabela.is_null() {
            return Err(format!("GetIfTable2: {}", r.0));
        }
        let mut v = Vec::new();
        unsafe {
            let n = (*tabela).NumEntries as usize;
            let linhas = std::slice::from_raw_parts((*tabela).Table.as_ptr(), n);
            for l in linhas {
                let bits = l.InterfaceAndOperStatusFlags._bitfield;
                let hardware = bits & 1 != 0;
                let filtro = bits & 2 != 0;
                if filtro || matches!(l.Type, 24 | 131) {
                    continue; // camadas de filtro (cópias do mesmo adaptador), loopback e túnel do sistema
                }
                if !hardware && l.Type != 53 {
                    continue;
                }
                let nome = texto_arr(&l.Alias);
                let descricao = texto_arr(&l.Description);
                if nome.is_empty() || nome.contains("Filter") {
                    continue;
                }
                let conectado = l.OperStatus.0 == 1;
                v.push(Adaptador {
                    tipo: tipo_adaptador(l.Type, &descricao),
                    nome,
                    descricao,
                    conectado,
                    mbps: (l.ReceiveLinkSpeed.max(l.TransmitLinkSpeed) as f64 / 1e6).round(),
                    rx: l.InOctets,
                    tx: l.OutOctets,
                    erros: l.InErrors + l.OutErrors,
                });
            }
            FreeMibTable(tabela as *const _);
        }
        // Tailscale e outros virtuais só entram ligados (os desligados são restos de VPN antigas)
        v.retain(|a| a.tipo != "virtual" || a.conectado);
        Ok(v)
    }
}

/// Linux (30/11/2026): as mesmas três fotos, lidas do systemd e do /sys. Nunca número de série, MAC ou IP.
#[cfg(not(windows))]
mod sistema {
    use super::*;
    use std::fs;
    use std::path::Path;

    fn texto(p: impl AsRef<Path>) -> String {
        fs::read_to_string(p).map(|s| s.trim().to_string()).unwrap_or_default()
    }

    /// Serviços do sistema e os do usuário (prefixo `u/`), com os códigos do Windows (1 parado, 2 iniciando, 4 rodando).
    pub fn servicos() -> Result<HashMap<String, u32>, String> {
        let mut mapa = HashMap::new();
        for (prefixo, extra) in [("", None), ("u/", Some("--user"))] {
            let mut cmd = std::process::Command::new("systemctl");
            cmd.args(extra).args(["list-units", "--type=service", "--all", "--no-legend", "--plain"]);
            let r = cmd.output().map_err(|e| format!("systemctl: {e}"))?;
            if !r.status.success() {
                return Err("systemctl list-units falhou".into());
            }
            ler_unidades(&String::from_utf8_lossy(&r.stdout), prefixo, &mut mapa);
        }
        Ok(mapa)
    }

    pub(super) fn ler_unidades(saida: &str, prefixo: &str, mapa: &mut HashMap<String, u32>) {
        for linha in saida.lines() {
            let c: Vec<&str> = linha.split_whitespace().collect();
            let (Some(unidade), Some(sub)) = (c.first(), c.get(3)) else { continue };
            let Some(nome) = unidade.strip_suffix(".service") else { continue };
            // unidades passageiras (um programa aberto, um comando avulso) encheriam o banco de eventos
            if ["app-", "run-", "dbus-:", "flatpak-", "systemd-coredump@", "user@", "drkonqi-"].iter().any(|p| nome.starts_with(p)) {
                continue;
            }
            let estado = match *sub {
                "running" => 4,
                "start" | "start-pre" | "start-post" | "auto-restart" => 2,
                "stop" | "stop-sigterm" | "stop-sigkill" => 3,
                _ => 1,
            };
            mapa.insert(format!("{prefixo}{nome}"), estado);
        }
    }

    pub fn usb() -> Result<HashMap<String, AparelhoUsb>, String> {
        let mut mapa = HashMap::new();
        let dir = fs::read_dir("/sys/bus/usb/devices").map_err(|e| format!("/sys/bus/usb: {e}"))?;
        for e in dir.flatten() {
            let id = e.file_name().to_string_lossy().into_owned();
            let p = e.path();
            let (vid, pid) = (texto(p.join("idVendor")), texto(p.join("idProduct")));
            if id.contains(':') || vid.is_empty() {
                continue; // interface de um aparelho composto
            }
            let raiz = id.starts_with("usb");
            let e_hub = raiz || texto(p.join("bDeviceClass")) == "09";
            let porta = texto(p.join("devpath")).rsplit('.').next().and_then(|n| n.parse().ok()).filter(|_| !raiz);
            let hub = texto(p.join("busnum")).parse().ok();
            let descricao = texto_seguro(&texto(p.join("product")));
            mapa.insert(id, AparelhoUsb { vid, pid, descricao, porta, hub, e_hub });
        }
        Ok(mapa)
    }

    /// "tx bitrate: 2401.9 MBit/s 160MHz ..." da saida do `iw dev X link`.
    pub(super) fn ler_taxa_do_iw(saida: &str) -> Option<f64> {
        saida.lines().find_map(|l| l.trim().strip_prefix("tx bitrate:")?.split_whitespace().next()?.parse().ok())
    }

    fn taxa_do_wifi(placa: &str) -> Option<f64> {
        let s = std::process::Command::new("iw").args(["dev", placa, "link"]).output().ok()?;
        ler_taxa_do_iw(&String::from_utf8_lossy(&s.stdout))
    }

    pub fn adaptadores() -> Result<Vec<Adaptador>, String> {
        let mut v = Vec::new();
        let dir = fs::read_dir("/sys/class/net").map_err(|e| format!("/sys/class/net: {e}"))?;
        for e in dir.flatten() {
            let placa = e.file_name().to_string_lossy().into_owned();
            if placa == "lo" || ["veth", "docker", "podman", "virbr", "br-"].iter().any(|p| placa.starts_with(p)) {
                continue;
            }
            let p = e.path();
            let sem_fio = p.join("wireless").exists();
            let virtual_ = !p.join("device").exists();
            let usb = fs::canonicalize(p.join("device")).map(|d| d.to_string_lossy().contains("/usb")).unwrap_or(false);
            // os mesmos nomes do Windows, para a série do banco não se partir
            let nome = if placa.starts_with("tailscale") {
                "Tailscale".to_string()
            } else if sem_fio {
                "Wi-Fi".to_string()
            } else if placa == "enp5s0" {
                "Cabo FortiGate 60D".to_string()
            } else {
                placa.clone()
            };
            let operstate = texto(p.join("operstate"));
            let conectado = operstate == "up" || (operstate == "unknown" && texto(p.join("carrier")) == "1");
            let tipo = if sem_fio { "wifi" } else if virtual_ { "virtual" } else if usb { "ethernet_usb" } else { "ethernet" };
            let num = |arq: &str| texto(p.join(arq)).parse::<u64>().unwrap_or(0);
            let mbps = texto(p.join("speed")).parse::<f64>().ok().filter(|&m| m > 0.0).unwrap_or(0.0);
            // no Wi-Fi o /sys/.../speed da "argumento invalido": a taxa vem do iw
            let mbps = if sem_fio && conectado { taxa_do_wifi(&placa).unwrap_or(mbps) } else { mbps };
            if virtual_ && !conectado {
                continue;
            }
            v.push(Adaptador {
                descricao: placa,
                nome,
                tipo,
                conectado,
                mbps,
                rx: num("statistics/rx_bytes"),
                tx: num("statistics/tx_bytes"),
                erros: num("statistics/rx_errors") + num("statistics/tx_errors"),
            });
        }
        Ok(v)
    }
}

#[cfg(all(test, not(windows)))]
mod testes_linux {
    use std::collections::HashMap;

    #[test]
    fn taxa_do_wifi_vem_do_iw() {
        let s = "Connected to aa (on wlp4s0)\n\trx bitrate: 1921.5 MBit/s\n\ttx bitrate: 2401.9 MBit/s 160MHz\n";
        assert_eq!(super::sistema::ler_taxa_do_iw(s), Some(2401.9));
        assert_eq!(super::sistema::ler_taxa_do_iw("Not connected.\n"), None);
    }

    #[test]
    fn unidades_do_systemd_viram_codigos_e_as_passageiras_ficam_fora() {
        let saida = "ponte-pc.service loaded active running Ponte\n\
                     x.service loaded failed failed X\n\
                     app-org.kde.kate@1.service loaded active running Kate\n";
        let mut m = HashMap::new();
        super::sistema::ler_unidades(saida, "u/", &mut m);
        assert_eq!(m.get("u/ponte-pc"), Some(&4));
        assert_eq!(m.get("u/x"), Some(&1));
        assert_eq!(m.len(), 2);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn servico_sem_sufixo_de_usuario() {
        assert_eq!(servico_estavel("CDPUserSvc_4f2a1"), "CDPUserSvc");
        assert_eq!(servico_estavel("Spooler"), "Spooler");
        assert_eq!(servico_estavel("wuauserv_xyz"), "wuauserv_xyz");
    }

    #[test]
    fn mudancas_de_servico() {
        let antes: HashMap<String, u32> = [("A".into(), 4), ("B".into(), 1), ("C".into(), 4)].into();
        let agora: HashMap<String, u32> = [("A".into(), 4), ("B".into(), 4), ("D".into(), 1)].into();
        let m = mudancas_servicos(&antes, &agora);
        assert_eq!(m, vec![("B", Some(1), Some(4)), ("C", Some(4), None), ("D", None, Some(1))]);
    }

    #[test]
    fn servicos_primeira_foto_sem_eventos() {
        let mut s = Servicos::default();
        let mut out = Vec::new();
        s.processar([("A".into(), 4), ("B".into(), 1)].into(), &mut out);
        assert!(out.iter().all(|r| matches!(r, Registro::Valor { .. })));
        out.clear();
        s.processar([("A".into(), 1), ("B".into(), 1)].into(), &mut out);
        assert!(out.iter().any(|r| matches!(r, Registro::Evento { tipo, .. } if tipo == "servico_mudou")));
    }

    #[test]
    fn vid_pid_sem_serie() {
        assert_eq!(vid_pid(r"USB\VID_0BDA&PID_8153\000001000000"), Some(("0bda".into(), "8153".into())));
        assert_eq!(vid_pid(r"USB\ROOT_HUB30\4&1a2b"), None);
        assert!(e_interface(r"USB\VID_04E8&PID_6860&MI_01\6&abc"));
        assert!(!e_interface(r"USB\VID_04E8&PID_6860\R58N"));
    }

    #[test]
    fn porta_e_hub() {
        assert_eq!(porta_hub("Port_#0002.Hub_#0003"), (Some(2), Some(3)));
        assert_eq!(porta_hub("0000.0014.0000.001.000.000.000.000.000"), (None, None));
    }

    #[test]
    fn slug_de_adaptador() {
        assert_eq!(slug("Cabo FortiGate 60D"), "cabo_fortigate_60d");
        assert_eq!(slug("Conexão Local* 10"), "conexao_local_10");
        assert_eq!(slug("***"), "sem_nome");
    }

    #[test]
    fn texto_seguro_corta() {
        assert_eq!(texto_seguro("a@b"), "(oculto)");
        assert_eq!(texto_seguro("http://x"), "(oculto)");
        assert_eq!(texto_seguro("Realtek USB GbE"), "Realtek USB GbE");
    }

    fn ad(nome: &str, conectado: bool, mbps: f64, rx: u64) -> Adaptador {
        Adaptador { nome: nome.into(), descricao: "Realtek USB GbE".into(), tipo: "ethernet_usb", conectado, mbps, rx, tx: rx / 2, erros: 0 }
    }

    #[test]
    fn adaptador_taxa_e_mudanca() {
        let mut a = Adaptadores::default();
        let t0 = Instant::now();
        let mut out = Vec::new();
        a.processar(vec![ad("Ethernet 2", true, 100.0, 1000)], t0, &mut out);
        out.clear();
        a.processar(vec![ad("Ethernet 2", true, 1000.0, 1000 + 10 * 1024 * 10)], t0 + Duration::from_secs(10), &mut out);
        let rx = out.iter().find_map(|r| match r {
            Registro::Valor { chave, valor, .. } if chave == "rede.if.ethernet_2.rx_kbs" => Some(*valor),
            _ => None,
        });
        assert_eq!(rx, Some(10.0));
        assert!(out.iter().any(|r| matches!(r, Registro::Evento { tipo, .. } if tipo == "adaptador_mudou")));
    }

    #[test]
    fn usb_conecta_e_desconecta() {
        let mut u = Usb::default();
        let ap = |p| AparelhoUsb { vid: "0403".into(), pid: "6001".into(), descricao: "FT232R".into(), porta: Some(p), hub: Some(1), e_hub: false };
        let mut out = Vec::new();
        u.processar([("x".to_string(), ap(1))].into(), &mut out);
        out.clear();
        u.processar([("y".to_string(), ap(2))].into(), &mut out);
        let tipos: Vec<&str> = out.iter().filter_map(|r| match r { Registro::Evento { tipo, .. } => Some(tipo.as_str()), _ => None }).collect();
        assert_eq!(tipos, vec!["usb_conectado", "usb_desconectado"]);
    }
}
