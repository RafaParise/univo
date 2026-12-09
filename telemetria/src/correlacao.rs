//! Correlações para as IAs (09/12/2026, próximo passo do ESTADO): cruza, hora a hora, sinais que sozinhos não explicam
//! nada. Por enquanto, no celular: (1) por tipo de rede (cabo, Wi-Fi, dados móveis), quanto a bateria cai por hora sem
//! carregar, a temperatura média e quanto a tela ficou ligada; (2) Wi-Fi com o Bluetooth ligado contra desligado (sinal e
//! velocidade do link: em 04/11 dois controles no Bluetooth sufocaram o Wi-Fi de 2,4 GHz).
//!
//! Lê só a tabela `hora` (médias por hora). Parte pura (`linhas`) testada com horas fictícias.

use crate::banco::Banco;
use rusqlite::params;
use std::collections::{BTreeMap, HashMap};

/// Hora (segundos Unix) -> chave -> média da hora.
pub type Horas = BTreeMap<i64, HashMap<String, f64>>;

const CHAVES: [&str; 11] = [
    "bateria.nivel_pct", "bateria.carregando", "bateria.temp_c", "temp.bat_c", "tela.ligada", "rede.ativa.ethernet",
    "rede.ativa.wifi", "rede.ativa.celular", "bluetooth.ligado", "wifi.rssi_dbm", "wifi.link_mbps",
];
/// Menos horas que isto num grupo: não se compara (pouco dado engana).
const MIN_HORAS: usize = 2;

pub fn horas(b: &Banco, disp: &str, desde: i64) -> rusqlite::Result<Horas> {
    let mut st = b.con.prepare("SELECT ts, chave, media FROM hora WHERE disp = ?1 AND ts >= ?2")?;
    let mut h = Horas::new();
    let linhas = st.query_map(params![disp, desde], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, f64>(2)?)))?;
    for l in linhas {
        let (ts, chave, media) = l?;
        if CHAVES.contains(&chave.as_str()) {
            h.entry(ts).or_default().insert(chave, media);
        }
    }
    Ok(h)
}

fn rede(m: &HashMap<String, f64>) -> Option<&'static str> {
    let liga = |k: &str| m.get(k).is_some_and(|v| *v > 0.5);
    if liga("rede.ativa.ethernet") {
        Some("cabo")
    } else if liga("rede.ativa.wifi") {
        Some("Wi-Fi")
    } else if liga("rede.ativa.celular") {
        Some("dados móveis")
    } else if m.contains_key("rede.ativa.wifi") || m.contains_key("rede.ativa.celular") {
        Some("sem rede")
    } else {
        None
    }
}

fn media(v: &[f64]) -> Option<f64> {
    if v.is_empty() { None } else { Some(v.iter().sum::<f64>() / v.len() as f64) }
}

/// As linhas da seção (vazia = pouco dado).
pub fn linhas(h: &Horas) -> Vec<String> {
    let mut out = Vec::new();
    // (1) por rede: queda da bateria entre esta hora e a seguinte (as duas sem carregar), temperatura e tela
    #[derive(Default)]
    struct G {
        horas: usize,
        queda: Vec<f64>,
        temp: Vec<f64>,
        tela: Vec<f64>,
    }
    let mut por: BTreeMap<&str, G> = BTreeMap::new();
    let ts: Vec<&i64> = h.keys().collect();
    for (i, t) in ts.iter().enumerate() {
        let m = &h[*t];
        let Some(r) = rede(m) else { continue };
        let g = por.entry(r).or_default();
        g.horas += 1;
        if let Some(x) = m.get("bateria.temp_c").or(m.get("temp.bat_c")) {
            g.temp.push(*x);
        }
        if let Some(x) = m.get("tela.ligada") {
            g.tela.push(*x * 100.0);
        }
        let sem_carga = |m: &HashMap<String, f64>| m.get("bateria.carregando").is_some_and(|c| *c < 0.05);
        if let Some(prox) = ts.get(i + 1) {
            let n = &h[*prox];
            if **prox - **t == 3600 && sem_carga(m) && sem_carga(n) {
                if let (Some(a), Some(b)) = (m.get("bateria.nivel_pct"), n.get("bateria.nivel_pct")) {
                    if a >= b {
                        g.queda.push(a - b);
                    }
                }
            }
        }
    }
    for (r, g) in &por {
        if g.horas < MIN_HORAS {
            continue;
        }
        let mut partes = vec![format!("{} h", g.horas)];
        if g.queda.len() >= MIN_HORAS {
            partes.push(format!("bateria cai {:.1} %/h sem carregar ({} h medidas)", media(&g.queda).unwrap_or(0.0), g.queda.len()));
        }
        if let Some(t) = media(&g.temp) {
            partes.push(format!("temperatura média {t:.1} C"));
        }
        if let Some(t) = media(&g.tela) {
            partes.push(format!("tela ligada {t:.0}% do tempo"));
        }
        out.push(format!("{r}: {}", partes.join(", ")));
    }
    // (2) Wi-Fi com Bluetooth ligado x desligado
    let (mut com, mut sem): (Vec<(f64, Option<f64>)>, Vec<(f64, Option<f64>)>) = (Vec::new(), Vec::new());
    for m in h.values() {
        if rede(m) != Some("Wi-Fi") {
            continue;
        }
        let (Some(bt), Some(rssi)) = (m.get("bluetooth.ligado"), m.get("wifi.rssi_dbm")) else { continue };
        let par = (*rssi, m.get("wifi.link_mbps").copied());
        if *bt > 0.5 { com.push(par) } else { sem.push(par) }
    }
    if com.len() >= MIN_HORAS && sem.len() >= MIN_HORAS {
        let resumo = |v: &[(f64, Option<f64>)]| {
            let r = media(&v.iter().map(|x| x.0).collect::<Vec<_>>()).unwrap_or(0.0);
            let l: Vec<f64> = v.iter().filter_map(|x| x.1).collect();
            match media(&l) {
                Some(l) => format!("sinal {r:.0} dBm, link {l:.0} Mbps ({} h)", v.len()),
                None => format!("sinal {r:.0} dBm ({} h)", v.len()),
            }
        };
        let rssi = |v: &[(f64, Option<f64>)]| media(&v.iter().map(|x| x.0).collect::<Vec<_>>()).unwrap_or(0.0);
        let link = |v: &[(f64, Option<f64>)]| media(&v.iter().filter_map(|x| x.1).collect::<Vec<_>>());
        let pior = rssi(&com) <= rssi(&sem) - 5.0
            || matches!((link(&com), link(&sem)), (Some(c), Some(s)) if c < s * 0.8);
        let leitura = if pior {
            "PIOR com o Bluetooth: conferir controles ligados (em 04/11 dois controles sufocaram o Wi-Fi de 2,4 GHz)"
        } else {
            "sem efeito visível do Bluetooth"
        };
        out.push(format!("Wi-Fi com Bluetooth ligado: {}; desligado: {} ({leitura})", resumo(&com), resumo(&sem)));
    }
    out
}

#[cfg(test)]
mod testes {
    use super::*;

    fn hora(pares: &[(&str, f64)]) -> HashMap<String, f64> {
        pares.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn bateria_e_calor_por_rede_e_bluetooth_contra_wifi() {
        let mut h = Horas::new();
        // 3 horas nos dados, descarregando 5 %/h, 38 C
        for (i, nivel) in [80.0, 75.0, 70.0].iter().enumerate() {
            h.insert(i as i64 * 3600, hora(&[("rede.ativa.celular", 1.0), ("rede.ativa.wifi", 0.0), ("bateria.carregando", 0.0),
                                              ("bateria.nivel_pct", *nivel), ("bateria.temp_c", 38.0), ("tela.ligada", 0.5)]));
        }
        // 4 horas no Wi-Fi: 2 com Bluetooth (sinal pior), 2 sem; carregando (sem queda medida)
        for i in 10..14 {
            let bt = if i < 12 { 1.0 } else { 0.0 };
            h.insert(i * 3600, hora(&[("rede.ativa.wifi", 1.0), ("bateria.carregando", 1.0), ("bateria.nivel_pct", 90.0),
                                      ("bluetooth.ligado", bt), ("wifi.rssi_dbm", if bt > 0.5 { -70.0 } else { -50.0 }),
                                      ("wifi.link_mbps", if bt > 0.5 { 20.0 } else { 72.0 }), ("temp.bat_c", 30.0)]));
        }
        // 1 hora de cabo: pouco dado, não aparece
        h.insert(20 * 3600, hora(&[("rede.ativa.ethernet", 1.0)]));
        let l = linhas(&h);
        assert_eq!(l.len(), 3, "{l:?}");
        assert!(l.iter().any(|x| x.starts_with("dados móveis: 3 h, bateria cai 5.0 %/h sem carregar (2 h medidas), temperatura média 38.0 C, tela ligada 50%")), "{l:?}");
        assert!(l.iter().any(|x| x.starts_with("Wi-Fi: 4 h, temperatura média 30.0 C")), "{l:?}");
        assert!(l.iter().any(|x| x.contains("Bluetooth ligado: sinal -70 dBm, link 20 Mbps (2 h); desligado: sinal -50 dBm, link 72 Mbps (2 h) (PIOR com o Bluetooth")), "{l:?}");
        assert!(!l.iter().any(|x| x.starts_with("cabo")));
    }

    #[test]
    fn hora_que_falta_ou_carregando_nao_vira_queda() {
        let mut h = Horas::new();
        h.insert(0, hora(&[("rede.ativa.celular", 1.0), ("bateria.carregando", 0.0), ("bateria.nivel_pct", 80.0)]));
        h.insert(7200, hora(&[("rede.ativa.celular", 1.0), ("bateria.carregando", 0.0), ("bateria.nivel_pct", 60.0)]));
        h.insert(10800, hora(&[("rede.ativa.celular", 1.0), ("bateria.carregando", 1.0), ("bateria.nivel_pct", 50.0)]));
        let l = linhas(&h);
        assert_eq!(l, vec!["dados móveis: 3 h".to_string()]);
        assert!(linhas(&Horas::new()).is_empty());
    }
}
