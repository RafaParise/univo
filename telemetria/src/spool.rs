//! Leitor do "spool" do celular (01/12/2026): o a12m/a12-daemon e os scripts do Termux gravam JSONL no aparelho e o
//! PC lê pelo adb quando alcança o celular (cabo, DMZ, Wi-Fi ou Tailscale). Formato combinado entre as frentes:
//!
//! ```text
//! {"ts":<epoch s>,"tipo":"valor","dispositivo":"a12","chave":"<[a-z0-9._]{1,64}>","v":<número>}
//! {"ts":<epoch s>,"tipo":"evento","dispositivo":"a12","nome":"<[a-z0-9_]{1,40}>","detalhe":{<raso>}}
//! ```
//!
//! Regras: o LEITOR (PC) nunca apaga nada no celular; guarda o deslocamento (bytes) já lido de cada arquivo e lê só o
//! que veio depois, até o último `\n` (linha pela metade fica para a próxima). Cada linha é validada: campo a mais,
//! chave fora do padrão, texto com cara de e-mail, URL, IP, MAC, caminho ou número longo = linha descartada.
//!
//! Hora: o `Registro` do motor não tem hora própria (o agregador usa a hora em que recebe). Como o spool pode trazer
//! dias de atraso (celular longe do PC), este leitor grava DIRETO no tel.db (outra conexão; WAL + busy_timeout) com
//! a hora ORIGINAL: valores somados por minuto em `minuto` (mesmo UPSERT do agregador), eventos em `evento`, e as
//! horas já fechadas recalculadas em `hora` (a manutenção do motor só olha as 2 últimas horas).

use crate::privacidade;
use rusqlite::{params, Connection};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

/// As pastas do spool no celular: quem roda como shell, os scripts do Termux e (09/12/2026) o app do carro
/// Univo Injeção (médias por minuto da central do Gol: chaves `carro.*`).
pub const PASTAS: [&str; 3] = [
    "/data/local/tmp/univo-tel/spool",
    "/sdcard/Android/media/com.termux/univo-tel/spool",
    "/sdcard/Android/data/br.univo.injecao/files/spool",
];
/// No máximo isso por arquivo e por leitura (o resto vem nas próximas, de minuto em minuto).
pub const BYTES_POR_ARQUIVO: u64 = 128 * 1024;
/// Arquivos lidos por chamada.
pub const ARQUIVOS_POR_VEZ: usize = 4;
const LINHA_MAX: usize = 4096;
/// O tel.db guarda a série por minuto por 90 dias: linha mais velha que isso não entra.
const IDADE_MAX_S: i64 = 90 * 86_400;
/// Relógio do celular adiantado: até 5 min aceito; mais que isso, linha descartada.
const FUTURO_MAX_S: i64 = 300;

#[derive(Debug, Clone, PartialEq)]
pub enum LinhaSpool {
    Valor { ts: i64, chave: String, v: f64 },
    Evento { ts: i64, nome: String, detalhe: Value },
}

/// Texto curto aceitável num detalhe do spool (além do `detalhe_seguro`): ASCII visível, sem barra (caminho), sem
/// cara de IP (4 grupos de números), de MAC/IPv6 (2+ dois-pontos) e sem 8+ dígitos (telefone, número de série).
pub fn texto_seguro(s: &str) -> bool {
    if s.len() > 80 || s.contains('@') || s.contains("://") || s.contains('/') || s.contains('\\') {
        return false;
    }
    if !s.chars().all(|c| c.is_ascii_graphic() || c == ' ') {
        return false;
    }
    if s.chars().filter(|c| c.is_ascii_digit()).count() >= 8 || s.matches(':').count() >= 2 {
        return false;
    }
    let partes: Vec<&str> = s.split('.').collect();
    let parece_ip = partes.len() == 4 && partes.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
    !parece_ip
}

fn nome_evento_valido(n: &str) -> bool {
    !n.is_empty() && n.len() <= 40 && n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Uma linha do spool -> `LinhaSpool`, ou None se não bate o formato ou fere a privacidade. Pura (testada).
pub fn validar_linha(linha: &str, disp: &str, agora: i64) -> Option<LinhaSpool> {
    let linha = linha.trim();
    if linha.is_empty() || linha.len() > LINHA_MAX || !linha.is_ascii() {
        return None;
    }
    let v: Value = serde_json::from_str(linha).ok()?;
    let m = v.as_object()?;
    let ts = m.get("ts")?.as_i64()?;
    if ts < agora - IDADE_MAX_S || ts > agora + FUTURO_MAX_S {
        return None;
    }
    if m.get("dispositivo")?.as_str()? != disp {
        return None;
    }
    match m.get("tipo")?.as_str()? {
        "valor" => {
            if m.len() != 5 {
                return None; // campo a mais = linha recusada (nada de texto extra entrando)
            }
            let chave = m.get("chave")?.as_str()?;
            let n = m.get("v")?.as_f64()?;
            (privacidade::chave_valida(chave) && n.is_finite()).then(|| LinhaSpool::Valor { ts, chave: chave.to_string(), v: n })
        }
        "evento" => {
            if m.len() != 5 {
                return None;
            }
            let nome = m.get("nome")?.as_str()?;
            let det = m.get("detalhe")?;
            if !nome_evento_valido(nome) || !privacidade::detalhe_seguro(det) {
                return None;
            }
            let textos_ok = det.as_object()?.values().all(|x| x.as_str().is_none_or(texto_seguro));
            textos_ok.then(|| LinhaSpool::Evento { ts, nome: nome.to_string(), detalhe: det.clone() })
        }
        _ => None,
    }
}

/// Nome de arquivo do spool aceito (vai para dentro de um `adb shell`: nada de espaço, aspas ou `;`).
pub fn nome_arquivo_valido(nome: &str) -> bool {
    nome.len() <= 40
        && nome.ends_with(".jsonl")
        && nome.len() > 6
        && nome.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        && !nome.starts_with('.')
}

/// Caminho completo aceito: uma das duas pastas + nome válido.
pub fn caminho_valido(caminho: &str) -> bool {
    caminho.rsplit_once('/').is_some_and(|(pasta, nome)| PASTAS.contains(&pasta) && nome_arquivo_valido(nome))
}

/// Script de UMA chamada `adb shell`: lê os pedaços pendentes (calculados da listagem anterior) e lista os tamanhos
/// atuais. Só cat/tail/head/wc/echo (passa pelo `so_leitura`).
pub fn script(pendentes: &[(String, u64)]) -> String {
    let mut s = String::new();
    for (caminho, desde) in pendentes.iter().filter(|(c, _)| caminho_valido(c)) {
        // `echo` depois do pedaço: a marca começa sempre em linha nova; o `\n` dela não conta como dado
        s.push_str(&format!(
            "echo @@arq {caminho}; tail -c +{} {caminho} | head -c {BYTES_POR_ARQUIVO}; echo; echo @@fimarq; ",
            desde + 1
        ));
    }
    s.push_str(&format!("echo @@tam; wc -c {}/*.jsonl {}/*.jsonl {}/*.jsonl; echo @@fim", PASTAS[0], PASTAS[1], PASTAS[2]));
    s
}

fn achar(h: &[u8], agulha: &[u8], desde: usize) -> Option<usize> {
    if desde >= h.len() {
        return None;
    }
    h[desde..].windows(agulha.len()).position(|w| w == agulha).map(|p| p + desde)
}

/// Resposta do `script` -> (tamanhos atuais, se a listagem veio; pedaços lidos por caminho). Pura (testada).
pub fn parse_resposta(b: &[u8]) -> (Option<Vec<(String, u64)>>, Vec<(String, Vec<u8>)>) {
    let mut pedacos = Vec::new();
    let mut i = 0;
    while let Some(ini) = achar(b, b"@@arq ", i) {
        let Some(fim_cab) = achar(b, b"\n", ini) else { break };
        let caminho = String::from_utf8_lossy(&b[ini + 6..fim_cab]).trim().to_string();
        let Some(fim) = achar(b, b"\n@@fimarq\n", fim_cab) else { break };
        if caminho_valido(&caminho) {
            pedacos.push((caminho, b[fim_cab + 1..fim].to_vec()));
        }
        i = fim + 10;
    }
    let mut tamanhos = None;
    if let Some(t) = achar(b, b"@@tam\n", i) {
        let mut v = Vec::new();
        let resto = String::from_utf8_lossy(&b[t + 6..]);
        for l in resto.lines().take_while(|l| !l.starts_with("@@fim")) {
            let mut p = l.split_whitespace();
            if let (Some(n), Some(c), None) = (p.next().and_then(|n| n.parse::<u64>().ok()), p.next(), p.next()) {
                if caminho_valido(c) {
                    v.push((c.to_string(), n));
                }
            }
        }
        tamanhos = Some(v);
    }
    (tamanhos, pedacos)
}

/// Data AAAAMMDD do nome do arquivo (rodízio do escritor) -> dias desde 1970.
fn dia_do_nome(caminho: &str) -> Option<i64> {
    let nome = caminho.rsplit('/').next()?;
    let d = nome.strip_suffix(".jsonl")?;
    if d.len() != 8 || !d.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (a, m, dia): (i64, i64, i64) = (d[..4].parse().ok()?, d[4..6].parse().ok()?, d[6..].parse().ok()?);
    // inverso do coleta::civil (Howard Hinnant)
    let a = if m <= 2 { a - 1 } else { a };
    let era = a.div_euclid(400);
    let yoe = a - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// Estado do leitor: deslocamento lido por arquivo e o último tamanho visto.
#[derive(Debug, Default)]
pub struct Leitor {
    pub pos: HashMap<String, u64>,
    pub tamanhos: HashMap<String, u64>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Lote {
    pub linhas: Vec<LinhaSpool>,
    pub descartadas: u32,
}

impl Leitor {
    /// Texto do arquivo de posições ("caminho deslocamento" por linha).
    pub fn carregar(txt: &str) -> Leitor {
        let mut l = Leitor::default();
        for linha in txt.lines() {
            if let Some((c, n)) = linha.rsplit_once(' ') {
                if let (true, Ok(n)) = (caminho_valido(c), n.parse()) {
                    l.pos.insert(c.to_string(), n);
                }
            }
        }
        l
    }

    pub fn salvar(&self) -> String {
        let ord: BTreeSet<_> = self.pos.iter().collect();
        ord.into_iter().map(|(c, n)| format!("{c} {n}\n")).collect()
    }

    /// Arquivos com bytes novos (pela última listagem), do mais antigo para o mais novo, no máximo ARQUIVOS_POR_VEZ.
    pub fn pendentes(&self) -> Vec<(String, u64)> {
        let mut v: Vec<(String, u64)> = self
            .tamanhos
            .iter()
            .filter_map(|(c, &t)| {
                let p = self.pos.get(c).copied().unwrap_or(0);
                (t > p).then(|| (c.clone(), p))
            })
            .collect();
        v.sort_by(|a, b| a.0.rsplit('/').next().cmp(&b.0.rsplit('/').next()).then(a.0.cmp(&b.0)));
        v.truncate(ARQUIVOS_POR_VEZ);
        v
    }

    /// Aplica a resposta: valida as linhas inteiras de cada pedaço, avança os deslocamentos e guarda os tamanhos.
    pub fn aplicar(&mut self, resposta: &[u8], disp: &str, agora: i64) -> Lote {
        let (tamanhos, pedacos) = parse_resposta(resposta);
        let mut lote = Lote::default();
        for (caminho, dados) in pedacos {
            // só até o último \n: linha pela metade fica para a próxima leitura
            let Some(ult) = dados.iter().rposition(|&c| c == b'\n') else {
                if dados.len() as u64 >= BYTES_POR_ARQUIVO {
                    // uma "linha" maior que o pedaço inteiro nunca vai caber: pula o pedaço
                    *self.pos.entry(caminho).or_insert(0) += dados.len() as u64;
                    lote.descartadas += 1;
                }
                continue;
            };
            for l in dados[..ult].split(|&c| c == b'\n') {
                if l.iter().all(|c| c.is_ascii_whitespace()) {
                    continue;
                }
                match std::str::from_utf8(l).ok().and_then(|t| validar_linha(t, disp, agora)) {
                    Some(x) => lote.linhas.push(x),
                    None => lote.descartadas += 1,
                }
            }
            *self.pos.entry(caminho).or_insert(0) += ult as u64 + 1;
        }
        if let Some(t) = tamanhos {
            self.tamanhos = t.into_iter().collect();
            // arquivo encolheu (o escritor o reescreveu): recomeça do início dele. Só com a listagem DESTA resposta:
            // com a antiga (saída cortada no meio), a posição que já passou do tamanho velho voltaria a 0 e o
            // arquivo inteiro entraria de novo no banco (linhas repetidas).
            for (c, t) in &self.tamanhos {
                if self.pos.get(c).is_some_and(|p| p > t) {
                    self.pos.insert(c.clone(), 0);
                }
            }
        }
        // posição de arquivo do rodízio com mais de 10 dias some (o escritor apaga com 7); sumir da listagem NÃO
        // apaga a posição (pasta fora do ar por um instante não pode fazer o histórico entrar de novo), e arquivo
        // velho que AINDA está na listagem (escritor não apagou) guarda a posição, senão seria relido do zero a cada minuto
        let hoje = agora.div_euclid(86_400);
        let listados = &self.tamanhos;
        self.pos.retain(|c, _| dia_do_nome(c).is_none_or(|d| hoje - d <= 10) || listados.contains_key(c));
        lote
    }
}

/// Medidas que o PC também lê AO VIVO pelo adb (android.rs) e que o vigia a12m grava no spool desde 08/12/2026 para a
/// telemetria seguir sem o PC (a12m/src/offline.rs). Um (chave, minuto) destas que já tem dado no banco NÃO recebe a
/// linha do spool: com o PC por perto vale o ao vivo e nada conta duas vezes; longe dele, o spool preenche o buraco.
pub const ESPELHO: [&str; 15] = [
    "bateria.nivel_pct", "bateria.temp_c", "bateria.tensao_v", "bateria.carregando", "tela.ligada", "wifi.rssi_dbm",
    "armazenamento.interna_livre_gb", "armazenamento.interna_uso_pct", "armazenamento.cartao_livre_gb",
    "armazenamento.cartao_uso_pct", "ram.disponivel_mb", "carga.1min", "cpu.total_pct", "rede.rx_kbs", "rede.tx_kbs",
];

/// Detalhe do evento `toques` do a12m -> (app, célula 0..71, tipo, n). Fora do formato = linha ignorada.
fn toque_offline(d: &Value) -> Option<(String, i64, &str, i64)> {
    let app = privacidade::nome_app(d.get("app")?.as_str()?);
    let cel = d.get("celula")?.as_i64().filter(|c| (0..72).contains(c))?;
    let tipo = d.get("tipo")?.as_str().filter(|t| matches!(*t, "toque" | "toque_longo" | "deslize"))?;
    let n = d.get("n")?.as_i64().filter(|n| (1..=100_000).contains(n))?;
    (d.as_object()?.len() == 4).then_some((app, cel, tipo, n))
}

/// Grava o lote no tel.db com a hora ORIGINAL de cada linha. Devolve quantas linhas do banco mudaram.
pub fn gravar(con: &mut Connection, disp: &str, linhas: &[LinhaSpool], agora: i64) -> rusqlite::Result<usize> {
    // valores somados por (minuto, chave): n, soma, mín, máx
    let mut acc: HashMap<(i64, &str), (u32, f64, f64, f64)> = HashMap::new();
    let mut horas: BTreeSet<i64> = BTreeSet::new();
    let tx = con.transaction()?;
    let mut mudou = 0;
    for l in linhas {
        match l {
            LinhaSpool::Valor { ts, chave, v } => {
                let min = ts - ts.rem_euclid(60);
                let e = acc.entry((min, chave.as_str())).or_insert((0, 0.0, *v, *v));
                e.0 += 1;
                e.1 += v;
                e.2 = e.2.min(*v);
                e.3 = e.3.max(*v);
                horas.insert(ts - ts.rem_euclid(3600));
            }
            LinhaSpool::Evento { ts, nome, detalhe } if nome == "toques" => {
                // toques offline do a12m (08/12): mesmas tabelas do ao vivo (toque por dia/célula/tipo e uso_app por minuto)
                let Some((app, cel, tipo, n)) = toque_offline(detalhe) else { continue };
                let min = ts - ts.rem_euclid(60);
                tx.execute(
                    "INSERT INTO toque (dia, disp, app, celula, tipo, n) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                     ON CONFLICT (disp, app, dia, celula, tipo) DO UPDATE SET n = n + excluded.n",
                    params![ts.div_euclid(86_400), disp, app, cel, tipo, n],
                )?;
                tx.execute(
                    "INSERT INTO uso_app (ts, disp, app, segundos, toques) VALUES (?1, ?2, ?3, 0, ?4)
                     ON CONFLICT (disp, app, ts) DO UPDATE SET toques = toques + excluded.toques",
                    params![min, disp, app, n],
                )?;
                mudou += 1;
            }
            LinhaSpool::Evento { ts, nome, detalhe } => {
                tx.execute(
                    "INSERT INTO evento (ts, disp, tipo, detalhe) VALUES (?1, ?2, ?3, ?4)",
                    params![ts, disp, nome, detalhe.to_string()],
                )?;
                mudou += 1;
            }
        }
    }
    for ((min, chave), (n, soma, mn, mx)) in acc {
        if ESPELHO.contains(&chave) {
            mudou += tx.execute(
                "INSERT INTO minuto (ts, disp, chave, n, media, minimo, maximo) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT (disp, chave, ts) DO NOTHING",
                params![min, disp, chave, n, soma / n as f64, mn, mx],
            )?;
            continue;
        }
        tx.execute(
            "INSERT INTO minuto (ts, disp, chave, n, media, minimo, maximo) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (disp, chave, ts) DO UPDATE SET
               media = (media * n + excluded.media * excluded.n) / (n + excluded.n),
               n = n + excluded.n, minimo = MIN(minimo, excluded.minimo), maximo = MAX(maximo, excluded.maximo)",
            params![min, disp, chave, n, soma / n as f64, mn, mx],
        )?;
        mudou += 1;
    }
    // horas já fechadas: recalcula a linha de `hora` daquele aparelho a partir de `minuto` (idempotente)
    let hora_atual = agora - agora.rem_euclid(3600);
    for h in horas.into_iter().filter(|&h| h < hora_atual) {
        tx.execute(
            "INSERT OR REPLACE INTO hora (ts, disp, chave, n, media, minimo, maximo)
             SELECT ?1, disp, chave, SUM(n), SUM(media * n) / SUM(n), MIN(minimo), MAX(maximo)
             FROM minuto WHERE disp = ?2 AND ts >= ?1 AND ts < ?1 + 3600 GROUP BY chave",
            params![h, disp],
        )?;
    }
    tx.commit()?;
    Ok(mudou)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::banco::Banco;
    use std::path::Path;

    const AGORA: i64 = 1_796_130_000;
    const P0: &str = "/data/local/tmp/univo-tel/spool/20261201.jsonl";
    const P1: &str = "/sdcard/Android/media/com.termux/univo-tel/spool/20261130.jsonl";

    #[test]
    fn aceita_a_pasta_do_app_do_carro() {
        assert!(caminho_valido("/sdcard/Android/data/br.univo.injecao/files/spool/carro-2026-12-09.jsonl"));
        assert!(!caminho_valido("/sdcard/Android/data/outro.app/files/spool/carro-2026-12-09.jsonl"));
        assert!(script(&[]).contains("br.univo.injecao/files/spool/*.jsonl"));
    }

    #[test]
    fn valida_linhas_do_formato() {
        let ok = format!(r#"{{"ts":{AGORA},"tipo":"valor","dispositivo":"a12","chave":"cpu.total_pct","v":12.5}}"#);
        assert_eq!(validar_linha(&ok, "a12", AGORA), Some(LinhaSpool::Valor { ts: AGORA, chave: "cpu.total_pct".into(), v: 12.5 }));
        let ev = format!(r#"{{"ts":{AGORA},"tipo":"evento","dispositivo":"a12","nome":"cel_uso","detalhe":{{"script":"cel","s":3,"ok":true}}}}"#);
        assert!(matches!(validar_linha(&ev, "a12", AGORA), Some(LinhaSpool::Evento { .. })));
        for ruim in [
            format!(r#"{{"ts":{AGORA},"tipo":"valor","dispositivo":"a12","chave":"CPU","v":1}}"#),
            format!(r#"{{"ts":{AGORA},"tipo":"valor","dispositivo":"a12","chave":"x","v":1,"texto":"oi"}}"#),
            format!(r#"{{"ts":{AGORA},"tipo":"valor","dispositivo":"pc","chave":"x","v":1}}"#),
            format!(r#"{{"ts":{},"tipo":"valor","dispositivo":"a12","chave":"x","v":1}}"#, AGORA + 3600),
            format!(r#"{{"ts":{},"tipo":"valor","dispositivo":"a12","chave":"x","v":1}}"#, AGORA - 100 * 86_400),
            format!(r#"{{"ts":{AGORA},"tipo":"valor","dispositivo":"a12","chave":"x","v":"1"}}"#),
            format!(r#"{{"ts":{AGORA}.5,"tipo":"valor","dispositivo":"a12","chave":"x","v":1}}"#),
            format!(r#"{{"ts":{AGORA},"tipo":"evento","dispositivo":"a12","nome":"Uso","detalhe":{{}}}}"#),
            format!(r#"{{"ts":{AGORA},"tipo":"evento","dispositivo":"a12","nome":"x","detalhe":{{"u":"https://a"}}}}"#),
            format!(r#"{{"ts":{AGORA},"tipo":"evento","dispositivo":"a12","nome":"x","detalhe":{{"ip":"192.168.0.10"}}}}"#),
            format!(r#"{{"ts":{AGORA},"tipo":"evento","dispositivo":"a12","nome":"x","detalhe":{{"mac":"aa:bb:cc:dd:ee:ff"}}}}"#),
            format!(r#"{{"ts":{AGORA},"tipo":"evento","dispositivo":"a12","nome":"x","detalhe":{{"tel":"11987654321"}}}}"#),
            format!(r#"{{"ts":{AGORA},"tipo":"evento","dispositivo":"a12","nome":"x","detalhe":{{"arq":"/sdcard/notas.txt"}}}}"#),
            format!(r#"{{"ts":{AGORA},"tipo":"evento","dispositivo":"a12","nome":"x","detalhe":{{"d":{{"a":1}}}}}}"#),
            "nao e json".to_string(),
        ] {
            assert_eq!(validar_linha(&ruim, "a12", AGORA), None, "deveria recusar: {ruim}");
        }
    }

    #[test]
    fn caminhos_e_script() {
        assert!(caminho_valido(P0) && caminho_valido(P1));
        assert!(!caminho_valido("/data/local/tmp/univo-tel/spool/a;reboot.jsonl"));
        assert!(!caminho_valido("/data/local/tmp/outra/20261201.jsonl"));
        assert!(!caminho_valido("/data/local/tmp/univo-tel/spool/x y.jsonl"));
        let s = script(&[(P0.into(), 10), ("/etc/x;rm.jsonl".into(), 0)]);
        assert!(s.contains("tail -c +11 /data/local/tmp/univo-tel/spool/20261201.jsonl | head -c 131072"));
        assert!(!s.contains("/etc/x"));
        assert!(crate::android::so_leitura(&s), "o script do spool precisa passar na trava só-leitura");
    }

    #[test]
    fn dia_do_nome_bate_com_o_civil() {
        let d = dia_do_nome(P0).unwrap();
        assert_eq!(crate::coleta::civil(d), (2026, 12, 1));
        assert_eq!(dia_do_nome("/x/abc.jsonl"), None);
    }

    fn linha(ts: i64, v: f64) -> String {
        format!("{{\"ts\":{ts},\"tipo\":\"valor\",\"dispositivo\":\"a12\",\"chave\":\"bateria.temp_c\",\"v\":{v}}}\n")
    }

    #[test]
    fn le_so_linhas_inteiras_e_guarda_deslocamento() {
        let mut l = Leitor::default();
        // 1ª chamada: só a listagem
        let r1 = format!("@@tam\n  120 {P0}\n  50 {P1}\n 170 total\n@@fim\n");
        assert_eq!(l.aplicar(r1.as_bytes(), "a12", AGORA), Lote::default());
        let pend = l.pendentes();
        assert_eq!(pend, vec![(P1.to_string(), 0), (P0.to_string(), 0)], "mais antigo primeiro");
        // 2ª: pedaço com 2 linhas inteiras + 1 pela metade e 1 linha inválida
        let (a, b) = (linha(AGORA - 120, 30.0), linha(AGORA - 60, 32.0));
        let dados = format!("{a}lixo\n{b}{{\"ts\":1");
        let r2 = format!("@@arq {P0}\n{dados}\n@@fimarq\n@@tam\n {} {P0}\n@@fim\n", dados.len() + 40);
        let lote = l.aplicar(r2.as_bytes(), "a12", AGORA);
        assert_eq!(lote.linhas.len(), 2);
        assert_eq!(lote.descartadas, 1);
        assert_eq!(l.pos[P0], (a.len() + 5 + b.len()) as u64, "para antes da linha pela metade");
        // posições sobrevivem ao arquivo e ao sumiço da listagem
        let mut l2 = Leitor::carregar(&l.salvar());
        assert_eq!(l2.pos[P0], l.pos[P0]);
        l2.aplicar(b"@@tam\n@@fim\n", "a12", AGORA);
        assert!(l2.pos.contains_key(P0));
        // arquivo encolheu: recomeça
        l2.aplicar(format!("@@tam\n 3 {P0}\n@@fim\n").as_bytes(), "a12", AGORA);
        assert_eq!(l2.pos[P0], 0);
        // arquivo velho do rodízio: posição esquecida
        l2.pos.insert("/data/local/tmp/univo-tel/spool/20261101.jsonl".into(), 9);
        l2.aplicar(b"@@tam\n@@fim\n", "a12", AGORA);
        assert!(!l2.pos.contains_key("/data/local/tmp/univo-tel/spool/20261101.jsonl"));
    }

    #[test]
    fn saida_cortada_e_arquivo_velho_nao_repetem_linhas() {
        let mut l = Leitor::default();
        l.aplicar(format!("@@tam\n 100 {P0}\n@@fim\n").as_bytes(), "a12", AGORA);
        // o arquivo cresceu e o pedaço lido passa do tamanho velho; a listagem não chegou (adb caiu no meio)
        let dados = linha(AGORA - 60, 30.0).repeat(3);
        assert!(dados.len() > 100);
        let r = format!("@@arq {P0}\n{dados}\n@@fimarq\n");
        assert_eq!(l.aplicar(r.as_bytes(), "a12", AGORA).linhas.len(), 3);
        assert_eq!(l.pos[P0], dados.len() as u64, "não volta a 0 com a listagem antiga");
        // arquivo do rodízio com 20 dias que o escritor não apagou: a posição fica enquanto ele estiver listado
        let velho = "/data/local/tmp/univo-tel/spool/20261101.jsonl";
        l.pos.insert(velho.into(), 500);
        l.aplicar(format!("@@tam\n 500 {velho}\n@@fim\n").as_bytes(), "a12", AGORA);
        assert_eq!(l.pos.get(velho), Some(&500));
        assert!(l.pendentes().is_empty());
    }

    #[test]
    fn grava_com_a_hora_original() {
        let mut b = Banco::abrir(Path::new(":memory:")).unwrap();
        let h = AGORA - AGORA.rem_euclid(3600) - 7200; // 2 h atrás: hora fechada
        let linhas = vec![
            LinhaSpool::Valor { ts: h + 5, chave: "a12m.temp.bat_max_c".into(), v: 30.0 },
            LinhaSpool::Valor { ts: h + 50, chave: "a12m.temp.bat_max_c".into(), v: 34.0 },
            LinhaSpool::Valor { ts: h + 70, chave: "a12m.temp.bat_max_c".into(), v: 40.0 },
            LinhaSpool::Evento { ts: h + 9, nome: "cel_uso".into(), detalhe: serde_json::json!({"script": "cel", "s": 2}) },
        ];
        assert_eq!(gravar(&mut b.con, "a12", &linhas, AGORA).unwrap(), 3);
        let (n, media, mx): (i64, f64, f64) = b
            .con
            .query_row("SELECT n, media, maximo FROM minuto WHERE ts = ?1", [h], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap();
        assert_eq!((n, media, mx), (2, 32.0, 34.0));
        let (hn, hmax): (i64, f64) =
            b.con.query_row("SELECT n, maximo FROM hora WHERE ts = ?1", [h], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!((hn, hmax), (3, 40.0));
        let ts_ev: i64 = b.con.query_row("SELECT ts FROM evento WHERE tipo = 'cel_uso'", [], |r| r.get(0)).unwrap();
        assert_eq!(ts_ev, h + 9);
        // segunda leitura do mesmo minuto soma (mesmo UPSERT do agregador)
        gravar(&mut b.con, "a12", &linhas[..1], AGORA).unwrap();
        let n2: i64 = b.con.query_row("SELECT n FROM minuto WHERE ts = ?1", [h], |r| r.get(0)).unwrap();
        assert_eq!(n2, 3);
    }

    #[test]
    fn toques_offline_vao_para_as_tabelas_do_ao_vivo() {
        let mut b = Banco::abrir(Path::new(":memory:")).unwrap();
        let h = AGORA - AGORA.rem_euclid(3600) - 7200;
        let ev = |n: i64, cel: i64, tipo: &str| LinhaSpool::Evento {
            ts: h + 30,
            nome: "toques".into(),
            detalhe: serde_json::json!({"app": "app.lawnchair", "celula": cel, "tipo": tipo, "n": n}),
        };
        let linhas = vec![ev(3, 5, "toque"), ev(2, 5, "toque"), ev(1, 99, "toque"), ev(1, 5, "beliscao")];
        assert_eq!(gravar(&mut b.con, "a12", &linhas, AGORA).unwrap(), 2, "célula 99 e tipo estranho ficam de fora");
        let n: i64 = b.con.query_row("SELECT n FROM toque WHERE app = 'app.lawnchair' AND celula = 5", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 5);
        let t: i64 = b.con.query_row("SELECT toques FROM uso_app WHERE app = 'app.lawnchair' AND ts = ?1", [h], |r| r.get(0)).unwrap();
        assert_eq!(t, 5);
        let ev_n: i64 = b.con.query_row("SELECT COUNT(*) FROM evento", [], |r| r.get(0)).unwrap();
        assert_eq!(ev_n, 0, "toque não enche a tabela de eventos");
    }

    #[test]
    fn espelho_do_ao_vivo_nao_conta_duas_vezes() {
        let mut b = Banco::abrir(Path::new(":memory:")).unwrap();
        let h = AGORA - AGORA.rem_euclid(3600) - 7200;
        // o PC leu ao vivo o minuto h (bateria 50 %); o spool traz o mesmo minuto (51 %) e o seguinte (52 %)
        b.con.execute("INSERT INTO minuto (ts, disp, chave, n, media, minimo, maximo) VALUES (?1, 'a12', 'bateria.nivel_pct', 1, 50, 50, 50)", [h]).unwrap();
        let linhas = vec![
            LinhaSpool::Valor { ts: h + 10, chave: "bateria.nivel_pct".into(), v: 51.0 },
            LinhaSpool::Valor { ts: h + 70, chave: "bateria.nivel_pct".into(), v: 52.0 },
        ];
        assert_eq!(gravar(&mut b.con, "a12", &linhas, AGORA).unwrap(), 1, "só o minuto sem o ao vivo entra");
        let q = |con: &Connection, ts: i64| -> (i64, f64) { con.query_row("SELECT n, media FROM minuto WHERE ts = ?1 AND chave = 'bateria.nivel_pct'", [ts], |r| Ok((r.get(0)?, r.get(1)?))).unwrap() };
        assert_eq!(q(&b.con, h), (1, 50.0), "o ao vivo vence");
        assert_eq!(q(&b.con, h + 60), (1, 52.0), "o buraco sem PC é preenchido pelo spool");
        // repetir o lote (leitura de novo) não soma
        gravar(&mut b.con, "a12", &linhas, AGORA).unwrap();
        assert_eq!(q(&b.con, h + 60), (1, 52.0));
    }
}
