//! Fonte `pc.ia`: os provedores de IA do OmniRoute que FALHAM, com o motivo (08/12/2026; pedido do Rafael: "as
//! telemetrias devem sempre explicar qualquer erro ou problema com qualquer app, servico ou recurso").
//!
//! Le so o que entrou no registro do OmniRoute (`~/.omniroute/logs/application/app.log`) desde a coleta anterior: cada
//! linha `[ProxyEgress] <provedor> status=success|error` conta, e o codigo HTTP da falha vem das linhas seguintes
//! (`❌ duckduckgo-web [429]`, `403 on connection`, `unavailable (403)`). Privacidade: so o nome do provedor e o
//! codigo; nunca pedido, resposta, conta ou chave (o registro ja mascara a conta com ***).

use crate::coleta::{Fonte, Registro};
use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::Duration;

const DISP: &str = "pc";
/// Maximo lido por coleta (o registro cresce dezenas de MB por dia; o que passar disso fica para a proxima).
const MAX_LEITURA: u64 = 8 * 1024 * 1024;
/// Linhas olhadas depois de um `status=error` a procura do codigo HTTP.
const JANELA_CODIGO: usize = 6;

/// Por provedor: (sucessos, falhas, falhas por codigo HTTP; "?" = sem codigo no registro).
pub type Contagem = BTreeMap<String, (u64, u64, BTreeMap<String, u64>)>;

/// Motivo escrito em texto (sem codigo HTTP), que explica mais que o codigo: o Cloudflare Playground responde 502 com
/// fluxo vazio e so a linha "Blocked for: code interpreter abuse" diz que a conta foi BLOQUEADA (08/12/2026).
fn motivo_em_texto(l: &str) -> Option<String> {
    if l.contains("Blocked for:") {
        Some("bloqueado".into())
    } else if l.contains("Stream ended before producing") || l.contains("closed the stream early") {
        Some("vazio".into())
    } else {
        None
    }
}

/// Primeiro codigo HTTP 4xx/5xx de uma linha nos formatos que o OmniRoute escreve.
fn codigo_da_linha(l: &str) -> Option<String> {
    let b = l.as_bytes();
    for i in 0..b.len().saturating_sub(2) {
        let tres = &b[i..i + 3];
        if !(tres[0] == b'4' || tres[0] == b'5') || !tres[1].is_ascii_digit() || !tres[2].is_ascii_digit() {
            continue;
        }
        let antes = if i == 0 { b' ' } else { b[i - 1] };
        let depois = b.get(i + 3).copied().unwrap_or(b' ');
        let fecha = matches!(depois, b']' | b')') || l[i + 3..].starts_with(" on connection") || l[i + 3..].starts_with(" forbidden");
        if (antes == b'[' || antes == b'(' || antes == b' ' || antes == b'"') && fecha {
            return Some(String::from_utf8_lossy(tres).into_owned());
        }
    }
    None
}

/// Conta sucessos e falhas por provedor no trecho do registro (parte pura, testada).
pub fn contar_egresso(texto: &str) -> Contagem {
    let linhas: Vec<&str> = texto.lines().collect();
    let mut c: Contagem = BTreeMap::new();
    for (i, l) in linhas.iter().enumerate() {
        let Some(p) = l.find("[ProxyEgress] ") else { continue };
        let resto = &l[p + 14..];
        let Some((prov, est)) = resto.split_once(" status=") else { continue };
        let prov: String = prov.chars().filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '.' | '_')).take(40).collect();
        if prov.is_empty() {
            continue;
        }
        let e = c.entry(prov.clone()).or_default();
        if est.starts_with("success") {
            e.0 += 1;
        } else if est.starts_with("error") {
            e.1 += 1;
            let janela: Vec<&&str> = linhas[i + 1..linhas.len().min(i + 1 + JANELA_CODIGO)]
                .iter()
                .take_while(|x| !x.contains("[ProxyEgress] "))
                .collect();
            let cod = janela.iter().find_map(|x| motivo_em_texto(x))
                .or_else(|| janela.iter().find_map(|x| codigo_da_linha(x)))
                .unwrap_or_else(|| "?".into());
            *e.2.entry(cod).or_default() += 1;
        }
    }
    c
}

/// Um evento `ia_provedor` por provedor que teve chamada no intervalo: {prov, ok, erro, codigo (o mais comum)}.
pub fn registros_ia(c: &Contagem) -> Vec<Registro> {
    c.iter()
        .filter(|(_, (ok, erro, _))| ok + erro > 0)
        .map(|(prov, (ok, erro, cods))| {
            let codigo = cods.iter().max_by_key(|(_, n)| **n).map(|(k, _)| k.clone()).unwrap_or_default();
            Registro::Evento {
                disp: DISP.into(),
                tipo: "ia_provedor".into(),
                detalhe: serde_json::json!({"prov": prov, "ok": ok, "erro": erro, "codigo": codigo}),
            }
        })
        .collect()
}

/// O que o codigo HTTP quer dizer e o que fazer (para a linha do resumo).
pub fn explicar_codigo(cod: &str) -> &'static str {
    match cod {
        "401" => "chave recusada: trocar a chave (omniroute-trocar-chave.sh)",
        "403" => "acesso negado pela conta (modelo ou plano sem permissao; conferir a chave no site)",
        "429" => "limite de uso do provedor (volta sozinho; se for sempre, tirar da frente do combo)",
        "400" => "pedido recusado (o modelo nao aceita esse formato)",
        "404" => "modelo nao existe mais no provedor (atualizar os combos)",
        "bloqueado" => "o provedor BLOQUEOU o acesso (ex.: Cloudflare 'code interpreter abuse'); nao volta sozinho, deixar no fim do combo",
        "vazio" => "respondeu vazio (fechou a resposta antes do texto)",
        c if c.starts_with('5') => "provedor fora do ar ou ocupado",
        _ => "falha sem codigo no registro",
    }
}

#[derive(Default)]
pub struct IaOmniroute {
    pos: Option<u64>,
    caminho: Option<PathBuf>,
}

impl IaOmniroute {
    fn arquivo(&self) -> PathBuf {
        self.caminho.clone().unwrap_or_else(|| {
            std::env::var_os("OMNIROUTE_APP_LOG").map(PathBuf::from).unwrap_or_else(|| {
                let casa = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
                casa.join(".omniroute/logs/application/app.log")
            })
        })
    }
}

impl Fonte for IaOmniroute {
    fn nome(&self) -> &str {
        "pc.ia"
    }
    fn intervalo(&self) -> Duration {
        Duration::from_secs(300)
    }
    fn coletar(&mut self, saida: &mut Vec<Registro>) -> Result<(), String> {
        let caminho = self.arquivo();
        let Ok(mut f) = std::fs::File::open(&caminho) else { return Ok(()) }; // sem OmniRoute neste PC: nada a contar
        let tam = f.metadata().map(|m| m.len()).unwrap_or(0);
        // 1a coleta comeca no fim (nao conta o historico); arquivo menor que a posicao = girou: comeca do inicio
        let inicio = match self.pos {
            None => tam,
            Some(p) if p > tam => 0,
            Some(p) => p,
        };
        let fim = tam.min(inicio + MAX_LEITURA);
        let mut buf = vec![0u8; (fim - inicio) as usize];
        f.seek(SeekFrom::Start(inicio)).map_err(|e| e.to_string())?;
        f.read_exact(&mut buf).map_err(|e| e.to_string())?;
        // so linhas inteiras: o pedaco final sem \n fica para a proxima coleta
        let corte = buf.iter().rposition(|&b| b == b'\n').map(|i| i + 1).unwrap_or(0);
        self.pos = Some(inicio + corte as u64);
        saida.extend(registros_ia(&contar_egresso(&String::from_utf8_lossy(&buf[..corte]))));
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const LOG: &str = r#"{"msg":"Using duckduckgo-web account: ***..."}
{"timestamp":"2026-12-08T04:02:55.557Z","component":"ProxyEgress","message":"[ProxyEgress] duckduckgo-web status=success"}
{"timestamp":"2026-12-08T04:02:55.640Z","component":"ProxyEgress","message":"[ProxyEgress] duckduckgo-web status=error"}
{"level":"error","message":"❌ duckduckgo-web [429]: DuckDuckGo AI Chat error: ERR_RATE_LIMIT"}
{"timestamp":"2026-12-05T17:16:49.509Z","message":"[ProxyEgress] nvidia status=error"}
{"level":40,"msg":"403 on connection dfa29844 - key marked as failed (failure #2)"}
{"timestamp":"x","message":"[ProxyEgress] cloudflare-playground status=error"}
{"msg":"Account noauth... unavailable (502), trying fallback"}
{"msg":"Stream ended before producing a non-ping SSE event: Blocked for: code interpreter abuse. (cloudflare-playground/x)"}
{"timestamp":"x","message":"[ProxyEgress] groq status=error"}
{"timestamp":"x","message":"[ProxyEgress] groq status=success"}
"#;

    #[test]
    fn conta_por_provedor_com_o_codigo_da_falha() {
        let c = contar_egresso(LOG);
        assert_eq!(c["duckduckgo-web"].0, 1);
        assert_eq!(c["duckduckgo-web"].2.get("429"), Some(&1));
        assert_eq!(c["nvidia"].2.get("403"), Some(&1));
        // o motivo em texto vence o 502 que vem antes dele
        assert_eq!(c["cloudflare-playground"].2.get("bloqueado"), Some(&1));
        // a linha seguinte e outro ProxyEgress: o codigo nao vem dela
        assert_eq!(c["groq"].2.get("?"), Some(&1));
        assert_eq!((c["groq"].0, c["groq"].1), (1, 1));
    }

    #[test]
    fn codigo_so_em_formato_de_codigo() {
        assert_eq!(codigo_da_linha("❌ cohere [429]: x").as_deref(), Some("429"));
        assert_eq!(codigo_da_linha("Account dfa29844... unavailable (403), trying").as_deref(), Some("403"));
        assert_eq!(codigo_da_linha("failure #2 em 4500 ms"), None);
        assert_eq!(explicar_codigo("401"), "chave recusada: trocar a chave (omniroute-trocar-chave.sh)");
    }

    #[test]
    fn coleta_comeca_no_fim_e_le_so_o_novo_em_linhas_inteiras() {
        let d = std::env::temp_dir().join(format!("tel-ia-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("app.log");
        std::fs::write(&f, LOG).unwrap();
        let mut ia = IaOmniroute { pos: None, caminho: Some(f.clone()) };
        let mut s = Vec::new();
        ia.coletar(&mut s).unwrap();
        assert!(s.is_empty(), "o historico nao conta");
        use std::io::Write;
        let mut h = std::fs::OpenOptions::new().append(true).open(&f).unwrap();
        write!(h, "{{\"message\":\"[ProxyEgress] gemini status=error\"}}\n{{\"message\":\"❌ gemini [503]\"}}\n{{\"message\":\"[ProxyEgress] gem").unwrap();
        ia.coletar(&mut s).unwrap();
        assert_eq!(s.len(), 1);
        let Registro::Evento { detalhe, .. } = &s[0] else { panic!() };
        assert_eq!(detalhe["prov"], "gemini");
        assert_eq!(detalhe["codigo"], "503");
        let _ = std::fs::remove_dir_all(&d);
    }
}
