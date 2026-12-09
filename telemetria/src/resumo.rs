//! Escreve os tópicos `tel-<aparelho>.md` para a memória dos dois Univo: números e tendências, nada de linha crua
//! (as IAs pequenas do celular precisam de resumo, não de milhares de amostras).

use crate::banco::Banco;
use crate::coleta::hora_local;
use rusqlite::params;
use std::fmt::Write as _;
use std::path::Path;

fn tabela_metricas(b: &Banco, disp: &str, desde: i64) -> rusqlite::Result<Vec<(String, f64, f64, f64, i64)>> {
    // hora (consolidada) + minuto da hora atual ainda não consolidada
    let mut st = b.con.prepare(
        "SELECT chave, SUM(media * n) / SUM(n), MIN(minimo), MAX(maximo), SUM(n) FROM (
             SELECT chave, media, n, minimo, maximo FROM hora WHERE disp = ?1 AND ts >= ?2
             UNION ALL
             SELECT chave, media, n, minimo, maximo FROM minuto WHERE disp = ?1 AND ts >= MAX(?2, (SELECT IFNULL(MAX(ts) + 3600, 0) FROM hora WHERE disp = ?1))
         ) GROUP BY chave ORDER BY chave",
    )?;
    let linhas = st
        .query_map(params![disp, desde], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(linhas)
}

fn fmt(v: f64) -> String {
    if v.abs() >= 100.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

/// 06/12/2026 (telemetria maxima): o que as IAs precisam ver PRIMEIRO, em portugues, das ultimas 24 h: limites passados
/// (interna quase cheia, bateria quase zerada, calor, RAM do PC) e o que os scripts do celular FIZERAM (eventos do spool).
/// "nao_reconheceu" do `cel faz` = frase que o Univo nao entendeu: o Claude deve ensinar (sem a frase: so a contagem).
pub fn alertas(b: &Banco, disp: &str, agora: i64) -> rusqlite::Result<Vec<String>> {
    let desde = agora - 86_400;
    let m: HashMap<String, (f64, f64, f64)> =
        tabela_metricas(b, disp, desde)?.into_iter().map(|(k, me, mn, mx, _)| (k, (me, mn, mx))).collect();
    let mut a = Vec::new();
    let mn = |k: &str| m.get(k).map(|x| x.1);
    let mx = |k: &str| m.get(k).map(|x| x.2);
    if let Some(x) = mn("armazenamento.interna_livre_gb") {
        if x < 3.0 {
            a.push(format!("ALERTA: memoria interna chegou a {} GB livres (abaixo de 3 GB o Android fecha apps e recusa instalar)", fmt(x)));
        }
    }
    if let Some(x) = mx("armazenamento.videos_na_interna") {
        if x > 0.0 {
            a.push(format!("ALERTA: {x:.0} video(s) do Open Camera na memoria interna (o lugar e Cartao SD > Dashcam)"));
        }
    }
    if let Some(x) = mn("armazenamento.cartao_livre_gb") {
        if x < 10.0 {
            a.push(format!("ALERTA: cartao SD com {} GB livres", fmt(x)));
        }
    }
    if let Some(x) = mn("bateria.nivel_pct") {
        if x < 10.0 {
            a.push(format!("ALERTA: bateria chegou a {}%", fmt(x)));
        }
    }
    for k in ["a12m.temp.ap_max_c", "temp.ap_c", "cpu.temp_c"] {
        if let Some(x) = mx(k) {
            if x >= 60.0 {
                a.push(format!("calor: {k} chegou a {} C", fmt(x)));
            }
        }
    }
    if let Some(x) = mn("ram.livre_mb").or(mn("mem.livre_mb")) {
        if disp == "pc" && x < 500.0 {
            a.push(format!("ALERTA: RAM livre do PC chegou a {} MB", fmt(x)));
        }
    }
    let mut st = b.con.prepare(
        "SELECT tipo, json_extract(detalhe,'$.acao'), json_extract(detalhe,'$.resultado'), COUNT(*),
                SUM(json_extract(detalhe,'$.arquivos')), SUM(json_extract(detalhe,'$.mb'))
         FROM evento WHERE disp = ?1 AND ts >= ?2
           AND tipo IN ('bateria_economia','sd_gerente','modo_banco','faz_frase','viagem','viagem_na_interna',
                        'espaco_baixo','cabo_preferido','remoto')
         GROUP BY 1, 2, 3 ORDER BY 1, 2, 3",
    )?;
    let ev: Vec<(String, Option<String>, Option<String>, i64, Option<f64>, Option<f64>)> = st
        .query_map(params![disp, desde], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?
        .collect::<rusqlite::Result<_>>()?;
    // 08/12/2026 (Rafael: "as telemetrias devem sempre explicar qualquer erro ou problema"): o MOTIVO (ou o app) de cada
    // evento vai junto da linha, com a contagem ("sem rodar: tela acesa e em uso 18, camera aberta 2").
    let mut st2 = b.con.prepare(
        "SELECT tipo, COALESCE(json_extract(detalhe,'$.acao'),''),
                COALESCE(json_extract(detalhe,'$.motivo'), json_extract(detalhe,'$.app')) AS por, COUNT(*)
         FROM evento WHERE disp = ?1 AND ts >= ?2 AND por IS NOT NULL
           AND tipo IN ('bateria_economia','sd_gerente','modo_banco','faz_frase','viagem','viagem_na_interna',
                        'espaco_baixo','cabo_preferido','remoto')
         GROUP BY 1, 2, 3 ORDER BY 4 DESC, 3",
    )?;
    let por: Vec<(String, String, String, i64)> = st2
        .query_map(params![disp, desde], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let motivos = |tipo: &str, acao: &str| -> String {
        let v: Vec<String> = por.iter().filter(|(t, a, _, _)| t == tipo && a == acao).take(4)
            .map(|(_, _, m, n)| format!("{} {n}", m.replace('_', " "))).collect();
        if v.is_empty() { String::new() } else { format!(": {}", v.join(", ")) }
    };
    let mut adb_fora = 0i64;
    let mut adb_volta = 0i64;
    for (tipo, acao, res, n, arq, mb) in ev {
        let acao = acao.unwrap_or_default();
        let m = motivos(&tipo, &acao);
        if tipo == "modo_banco" && acao == "adb_desligado" { adb_fora = n; }
        if tipo == "modo_banco" && acao == "adb_devolvido" { adb_volta = n; }
        let linha = match (tipo.as_str(), acao.as_str(), res.as_deref()) {
            ("faz_frase", _, Some("nao_reconheceu")) => format!("ENSINAR: {n} frase(s) que o Univo nao entendeu (`cel faz`); veja o que o Rafael pediu e ensine"),
            ("faz_frase", _, Some("falta_detalhe")) => format!("{n} frase(s) do Univo pediram um detalhe"),
            ("faz_frase", _, _) => format!("{n} frase(s) do Univo viraram comando"),
            ("sd_gerente", "levou", _) => format!("gerente do cartao: {n} ciclo(s), levou {:.0} arquivo(s), {:.0} MB", arq.unwrap_or(0.0), mb.unwrap_or(0.0)),
            ("sd_gerente", "nao_rodou", _) => format!("gerente do cartao: {n} ciclo(s) sem rodar{m}"),
            ("modo_banco", "entrou", _) => format!("modo banco: {n} vez(es) um app de banco/documento veio para a frente (Botoes e acesso remoto saem da acessibilidade){m}"),
            ("modo_banco", "saiu", _) => format!("modo banco: {n} saida(s) (acessibilidade devolvida)"),
            ("modo_banco", "adb_desligado", _) => format!("modo banco: {n} vez(es) o ADB foi DESLIGADO para o app abrir (o PC perde o celular ate sair dele){m}"),
            ("modo_banco", "adb_devolvido", _) => format!("modo banco: {n} vez(es) o ADB voltou ao sair do app"),
            ("modo_banco", "reabriu", _) => format!("modo banco: {n} vez(es) o app sensivel foi reaberto{m}"),
            ("modo_banco", "religou_botoes", _) => format!("modo banco: {n} vez(es) os Botoes voltaram a acessibilidade"),
            ("cabo_preferido", "wifi_desligado", _) => format!("rede: {n} vez(es) o Wi-Fi foi desligado porque o cabo tinha internet"),
            ("viagem_na_interna", _, _) => format!("ALERTA: {n} viagem(ns) tentaram gravar na memoria interna (parado pelo cel)"),
            ("espaco_baixo", _, _) => format!("ALERTA: {n} aviso(s) de celular quase cheio"),
            ("remoto", "pareamento", Some("falhou")) => format!("ACESSO REMOTO: {n} pareamento(s) do Moonlight NAO concluido(s){m}. O PIN que o Moonlight mostra se digita NO PC, em https://localhost:47990 (fora de casa: entre pelo aFreeRDP e abra esse endereco no Chromium do PC); o painel nao abre pelo celular de fora da rede de casa"),
            ("remoto", "pareamento", _) => format!("acesso remoto: {n} pareamento(s) do Moonlight concluido(s)"),
            ("remoto", "pareamento_pedido", _) => format!("acesso remoto: o Moonlight pediu pareamento {n}x"),
            ("remoto", "conectou", _) => format!("acesso remoto: {n} sessao(oes) do Moonlight"),
            ("remoto", "erro", _) => format!("Sunshine: {n} tipo(s) de erro/aviso no log{m} (detalhe: ~/.config/sunshine/sunshine.log)"),
            ("cabo_preferido", "sem_internet_no_cabo", _) => format!("rede: {n} vez(es) o cabo nao tinha internet (ficou no Wi-Fi)"),
            (t, a2, _) => format!("{t} {a2}: {n}x{m}"),
        };
        a.push(linha);
    }
    // 08/12/2026: provedor de IA (OmniRoute) que falha muito, com o motivo e o que fazer (fonte pc.ia)
    let mut st3 = b.con.prepare(
        "SELECT json_extract(detalhe,'$.prov'), COALESCE(json_extract(detalhe,'$.codigo'),''),
                SUM(json_extract(detalhe,'$.ok')), SUM(json_extract(detalhe,'$.erro'))
         FROM evento WHERE disp = ?1 AND ts >= ?2 AND tipo = 'ia_provedor' GROUP BY 1, 2",
    )?;
    let linhas_ia: Vec<(String, String, f64, f64)> = st3
        .query_map(params![disp, desde], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, Option<f64>>(2)?.unwrap_or(0.0),
                                                 r.get::<_, Option<f64>>(3)?.unwrap_or(0.0))))?
        .collect::<rusqlite::Result<_>>()?;
    // por provedor: (ok, erro, codigo da maior parte das falhas)
    let mut ia: std::collections::BTreeMap<String, (f64, f64, String, f64)> = std::collections::BTreeMap::new();
    for (prov, cod, ok, erro) in linhas_ia {
        let e = ia.entry(prov).or_insert((0.0, 0.0, String::new(), 0.0));
        e.0 += ok;
        e.1 += erro;
        if erro > e.3 {
            e.2 = cod;
            e.3 = erro;
        }
    }
    let mut ia: Vec<_> = ia.into_iter().collect();
    ia.sort_by(|x, y| y.1 .1.total_cmp(&x.1 .1));
    for (prov, (ok, erro, cod, _)) in ia {
        if erro >= 20.0 && ok / (ok + erro) < 0.5 {
            let rotulo = if cod.chars().all(|c| c.is_ascii_digit()) && !cod.is_empty() { format!("HTTP {cod}") } else { cod.clone() };
            a.push(format!("IA: o provedor {prov} falhou {erro:.0} de {:.0} chamadas ({rotulo}: {}); o combo o poe depois dos que respondem",
                           ok + erro, crate::ia::explicar_codigo(&cod)));
        }
    }
    if let Some(x) = mn("remoto.sunshine_ouvindo") {
        if disp == "pc" && x < 1.0 {
            a.push("ALERTA: o Sunshine ficou fora do ar (porta 47989 fechada): o Moonlight nao conecta; `systemctl --user restart app-dev.lizardbyte.app.Sunshine`".to_string());
        }
    }
    if adb_fora > adb_volta {
        a.push(format!("ALERTA: o ADB foi desligado {adb_fora}x e devolvido {adb_volta}x (modo banco): se o PC nao ve o celular, saia do app de banco ou rode `modo-banco.sh devolver`"));
    }
    Ok(a)
}

pub fn escrever(b: &Banco, pasta: &Path, agora: i64) -> rusqlite::Result<Vec<String>> {
    let mut st = b.con.prepare("SELECT DISTINCT disp FROM minuto UNION SELECT DISTINCT disp FROM hora")?;
    let disps: Vec<String> = st.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    let _ = std::fs::create_dir_all(pasta);
    let mut feitos = Vec::new();
    for disp in disps {
        let mut md = String::new();
        let _ = writeln!(md, "# tel-{disp}: telemetria do aparelho \"{disp}\" (gerado {})", hora_local(agora));
        let _ = writeln!(md, "\nColetor univo-telemetria (Rust, invisível). Só números e nomes de app; nada de conteúdo, título, URL ou texto.");
        let _ = writeln!(md, "Uso: responder \"como está o {disp}\", achar o que esquenta/pesa, comparar antes e depois de uma mudança (regra de ouro).\n");
        let al = alertas(b, &disp, agora)?;
        let _ = writeln!(md, "## Alertas e o que aconteceu (últimas 24 h)\n");
        if al.is_empty() {
            let _ = writeln!(md, "- nada fora do normal\n");
        } else {
            for l in &al {
                let _ = writeln!(md, "- {l}");
            }
            let _ = writeln!(md);
        }
        // 09/12/2026: sinais cruzados hora a hora (bateria/calor por rede, Bluetooth x Wi-Fi); src/correlacao.rs
        let cor = crate::correlacao::linhas(&crate::correlacao::horas(b, &disp, agora - 7 * 86_400)?);
        if !cor.is_empty() {
            let _ = writeln!(md, "## Correlações (7 dias, médias por hora)\n");
            for l in &cor {
                let _ = writeln!(md, "- {l}");
            }
            let _ = writeln!(md);
        }
        for (titulo, janela) in [("Últimas 24 h", 86_400), ("Últimos 7 dias", 7 * 86_400)] {
            let linhas = tabela_metricas(b, &disp, agora - janela)?;
            if linhas.is_empty() {
                continue;
            }
            let _ = writeln!(md, "## {titulo}: métricas (média / mín / máx, amostras)\n");
            for (chave, media, mn, mx, n) in linhas {
                let _ = writeln!(md, "- {chave}: {} / {} / {} ({n})", fmt(media), fmt(mn), fmt(mx));
            }
            let mut st = b.con.prepare(
                "SELECT app, SUM(segundos), SUM(toques) FROM uso_app WHERE disp = ?1 AND ts >= ?2
                 GROUP BY app ORDER BY 2 DESC LIMIT 15",
            )?;
            let apps: Vec<(String, f64, i64)> = st
                .query_map(params![disp, agora - janela], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<rusqlite::Result<_>>()?;
            if !apps.is_empty() {
                let _ = writeln!(md, "\n### Apps em primeiro plano ({titulo})\n");
                for (app, seg, toques) in apps {
                    let _ = writeln!(md, "- {app}: {:.0} min{}", seg / 60.0, if toques > 0 { format!(", {toques} toques") } else { String::new() });
                }
            }
            let mut st = b.con.prepare(
                "SELECT tipo, COUNT(*) FROM evento WHERE disp = ?1 AND ts >= ?2 GROUP BY tipo ORDER BY 2 DESC LIMIT 20",
            )?;
            let ev: Vec<(String, i64)> =
                st.query_map(params![disp, agora - janela], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
            if !ev.is_empty() {
                let _ = writeln!(md, "\n### Eventos ({titulo})\n");
                for (tipo, n) in ev {
                    let _ = writeln!(md, "- {tipo}: {n}");
                }
            }
            // scripts (área de trabalho, projetos, tarefas): quantas vezes, tempo e RAM máxima
            let mut st = b.con.prepare(
                "SELECT json_extract(detalhe,'$.script'), json_extract(detalhe,'$.origem'), COUNT(*),
                        AVG(json_extract(detalhe,'$.segundos')), MAX(json_extract(detalhe,'$.ram_max_mb')),
                        SUM(json_extract(detalhe,'$.cpu_s'))
                 FROM evento WHERE disp = ?1 AND ts >= ?2 AND tipo = 'script_fim'
                 GROUP BY 1, 2 ORDER BY 3 DESC LIMIT 15",
            )?;
            let sc: Vec<(String, String, i64, f64, f64, f64)> = st
                .query_map(params![disp, agora - janela], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, Option<f64>>(3)?.unwrap_or(0.0),
                        r.get::<_, Option<f64>>(4)?.unwrap_or(0.0), r.get::<_, Option<f64>>(5)?.unwrap_or(0.0)))
                })?
                .collect::<rusqlite::Result<_>>()?;
            if !sc.is_empty() {
                let _ = writeln!(md, "\n### Scripts ({titulo}; visto de 10 em 10 s: script de menos de 10 s pode não aparecer)\n");
                for (nome, origem, n, seg, ram, cpu) in sc {
                    let _ = writeln!(md, "- {nome} ({origem}): {n}x, média {seg:.0} s, RAM máx {ram:.0} MB, CPU total {cpu:.1} s");
                }
            }
            if janela == 86_400 {
                // conectividade PC <-> celular (29/11/2026): trocas de via, quedas, tempo até voltar e trocas de rede do celular
                let mut st = b.con.prepare(
                    "SELECT tipo, COUNT(*), AVG(json_extract(detalhe, '$.fora_s')), MAX(json_extract(detalhe, '$.fora_s'))
                     FROM evento WHERE disp = ?1 AND ts >= ?2
                     AND tipo IN ('ligacao_mudou','ligacao_caiu','ligacao_voltou','rede_celular') GROUP BY tipo",
                )?;
                let con: Vec<(String, i64, Option<f64>, Option<f64>)> = st
                    .query_map(params![disp, agora - janela], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                    .collect::<rusqlite::Result<_>>()?;
                if !con.is_empty() {
                    let n = |t: &str| con.iter().find(|c| c.0 == t).map(|c| c.1).unwrap_or(0);
                    let volta = con.iter().find(|c| c.0 == "ligacao_voltou");
                    let _ = writeln!(md, "\n### Conectividade PC <-> celular\n");
                    let _ = writeln!(md, "- trocas de via do adb: {}; quedas: {}; voltas: {}{}", n("ligacao_mudou"), n("ligacao_caiu"),
                        n("ligacao_voltou"),
                        volta.and_then(|v| v.2.zip(v.3)).map(|(m, x)| format!(" (fora em média {m:.0} s, no máximo {x:.0} s)")).unwrap_or_default());
                    let _ = writeln!(md, "- trocas da rede principal do celular: {}", n("rede_celular"));
                    let _ = writeln!(md, "- vias (melhor primeiro): cabo > dmz > rede-local > gateway (hotspot/Bluetooth) > tailscale; SSH em 127.0.0.1:8022 e servidor do celular em 127.0.0.1:20129 do PC pelo adb");
                }
                // teclas de volume e brilho do celular (app Botões 2.5, 29/11/2026)
                let mut st = b.con.prepare(
                    "SELECT tipo, COUNT(*) FROM evento WHERE disp = ?1 AND ts >= ?2
                     AND tipo IN ('botoes_brilho_minimo','botoes_lanterna','botoes_brilho_desfeito') GROUP BY tipo",
                )?;
                let bt: Vec<(String, i64)> = st
                    .query_map(params![disp, agora - janela], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<rusqlite::Result<_>>()?;
                if !bt.is_empty() {
                    let n = |t: &str| bt.iter().find(|c| c.0 == t).map(|c| c.1).unwrap_or(0);
                    let _ = writeln!(md, "
### Teclas de volume e brilho (app Botões)
");
                    let _ = writeln!(md, "- brilho mínimo (liga/desliga): {}; lanterna pelo volume: {}; brilho que o sistema mudou e o app desfez: {}",
                        n("botoes_brilho_minimo"), n("botoes_lanterna"), n("botoes_brilho_desfeito"));
                }
                // o que ligou/desligou por último (aparelho, USB, rede, porta do FortiGate)
                let mut st = b.con.prepare(
                    "SELECT ts, tipo, detalhe FROM evento WHERE disp = ?1 AND ts >= ?2 AND tipo IN
                     ('aparelho_ligado','aparelho_desligado','usb_conectado','usb_desconectado','adaptador_mudou',
                      'adaptador_novo','adaptador_sumiu','porta_mudou','conexao_mudou','rotacao_mudou','dmz_conserto',
                      'ligacao_mudou','ligacao_caiu','ligacao_voltou','rede_celular','botoes_brilho_desfeito')
                     ORDER BY ts DESC LIMIT 12",
                )?;
                let ult: Vec<(i64, String, String)> = st
                    .query_map(params![disp, agora - janela], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                    .collect::<rusqlite::Result<_>>()?;
                if !ult.is_empty() {
                    let _ = writeln!(md, "\n### Últimas mudanças de aparelho e conexão\n");
                    for (ts, tipo, det) in ult {
                        let _ = writeln!(md, "- {} {tipo} {det}", hora_local(ts));
                    }
                }
            }
            let _ = writeln!(md);
        }
        let nome = format!("tel-{disp}");
        if std::fs::write(pasta.join(format!("{nome}.md")), md).is_ok() {
            feitos.push(nome);
        }
    }
    // perfis dos apps (01/12/2026): um erro aqui não derruba os tópicos dos aparelhos
    match escrever_apps(b, pasta, agora) {
        Ok(true) => feitos.push("tel-apps".to_string()),
        Ok(false) => {}
        Err(e) => crate::registrar(&format!("resumo tel-apps: {e}")),
    }
    Ok(feitos)
}

// ------------------------------------------------------------------------------------------------------------------
// Perfil de app/jogo/processo e contexto de 1 tela (01/12/2026, pedido do Rafael: o Claude Code e as IAs consultam os
// dados reais ANTES de testar um app ou jogo, em vez de perguntar tudo a ele).
// A correlação é por minuto: o minuto em que o app ficou >= 30 s em frente (tabela uso_app) é cruzado com as métricas
// do mesmo aparelho no mesmo minuto (tabela minuto). Tudo sai do banco local; nada de conteúdo, só números e nomes.
// ------------------------------------------------------------------------------------------------------------------

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

/// Segundos em frente num minuto para o minuto "ser do app" (A12: 60 s por minuto com a tela ligada; PC: amostras de 2 s).
const LIMIAR_FRENTE_S: f64 = 30.0;
/// Métricas cruzadas com o app (as `temp.*` do aparelho entram sozinhas).
const CHAVES_PERFIL: [&str; 14] = [
    "cpu.total_pct", "cpu.nucleo_max_pct", "carga.1min", "gpu.uso_pct", "gpu.mem_dedicada_mb", "ram.disponivel_mb",
    "ram.usada_mb", "swap.usada_mb", "bateria.temp_c", "rede.rx_kbs", "rede.tx_kbs", "disco.leitura_kbs",
    "disco.escrita_kbs", "wifi.rssi_dbm",
];
/// Nomes que não são app (tempo parado e nome escondido pela privacidade).
fn app_de_verdade(app: &str) -> bool {
    // o nome_app do agregador tira os parênteses: "(ocioso)" chega ao banco como "ocioso"
    !app.is_empty() && !matches!(app, "(ocioso)" | "(oculto)" | "ocioso" | "oculto")
}

type Serie = HashMap<i64, (f64, f64)>; // ts do minuto -> (média, máximo)
type Eventos = Vec<(i64, String, serde_json::Value)>;

/// Leitor com cache: o tópico de hora em hora faz 15 perfis sem reler as mesmas séries.
pub struct Dados<'a> {
    b: &'a Banco,
    pub agora: i64,
    pub desde: i64,
    series: HashMap<(String, String), Rc<Serie>>,
    eventos: HashMap<String, Rc<Eventos>>,
    temps: HashMap<String, Rc<Vec<String>>>,
}

impl<'a> Dados<'a> {
    pub fn novo(b: &'a Banco, agora: i64, dias: i64) -> Dados<'a> {
        Dados { b, agora, desde: agora - dias.clamp(1, 90) * 86_400, series: HashMap::new(), eventos: HashMap::new(), temps: HashMap::new() }
    }

    fn serie(&mut self, disp: &str, chave: &str) -> rusqlite::Result<Rc<Serie>> {
        let k = (disp.to_string(), chave.to_string());
        if let Some(s) = self.series.get(&k) {
            return Ok(s.clone());
        }
        // faixa da chave primária (disp, chave, ts): barata mesmo com 90 dias no banco
        let mut st = self.b.con.prepare_cached("SELECT ts, media, maximo FROM minuto WHERE disp = ?1 AND chave = ?2 AND ts >= ?3")?;
        let s: Serie = st
            .query_map(params![disp, chave, self.desde], |r| Ok((r.get::<_, i64>(0)?, (r.get::<_, f64>(1)?, r.get::<_, f64>(2)?))))?
            .collect::<rusqlite::Result<_>>()?;
        let s = Rc::new(s);
        self.series.insert(k, s.clone());
        Ok(s)
    }

    /// Chaves `temp.*` do aparelho, achadas por saltos na chave primária (sem varrer milhões de linhas).
    fn chaves_temp(&mut self, disp: &str) -> rusqlite::Result<Rc<Vec<String>>> {
        if let Some(v) = self.temps.get(disp) {
            return Ok(v.clone());
        }
        let mut v = Vec::new();
        let mut depois = "temp.".to_string();
        let mut st = self.b.con.prepare_cached("SELECT MIN(chave) FROM minuto WHERE disp = ?1 AND chave > ?2 AND chave < 'temp/'")?;
        while let Some(c) = st.query_row(params![disp, depois], |r| r.get::<_, Option<String>>(0))? {
            depois = c.clone();
            v.push(c);
            if v.len() > 40 {
                break;
            }
        }
        let v = Rc::new(v);
        self.temps.insert(disp.to_string(), v.clone());
        Ok(v)
    }

    fn chaves(&mut self, disp: &str) -> rusqlite::Result<Vec<String>> {
        let mut v: Vec<String> = CHAVES_PERFIL.iter().map(|s| s.to_string()).collect();
        v.extend(self.chaves_temp(disp)?.iter().cloned());
        Ok(v)
    }

    fn eventos(&mut self, disp: &str) -> rusqlite::Result<Rc<Eventos>> {
        if let Some(e) = self.eventos.get(disp) {
            return Ok(e.clone());
        }
        let mut st = self.b.con.prepare_cached("SELECT ts, tipo, detalhe FROM evento WHERE disp = ?1 AND ts >= ?2")?;
        let e: Eventos = st
            .query_map(params![disp, self.desde], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?
            .filter_map(|x| x.ok())
            .filter_map(|(ts, t, d)| serde_json::from_str(&d).ok().map(|v| (ts, t, v)))
            .collect();
        let e = Rc::new(e);
        self.eventos.insert(disp.to_string(), e.clone());
        Ok(e)
    }
}

/// Uma métrica do aparelho enquanto o app estava em frente, com a média do aparelho na mesma janela para comparar.
#[derive(Debug, Clone)]
pub struct MetricaApp {
    pub chave: String,
    pub media: f64,
    pub maximo: f64,
    pub minutos: usize,
    pub media_aparelho: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Perfil {
    pub disp: String,
    pub app: String,
    pub dias: i64,
    pub outros_nomes: Vec<String>,
    pub segundos: f64,
    pub dias_com_uso: usize,
    pub minutos_frente: usize,
    pub segundos_por_hora: [f64; 24],
    pub metricas: Vec<MetricaApp>,
    pub toques: i64,
    pub toques_por_tipo: Vec<(String, i64)>,
    pub grade: Vec<(u16, i64)>,
    pub eventos: Vec<(String, i64)>,
    pub vezes_em_frente: i64,
    pub abertura_ms: Option<(f64, f64, usize)>,
    pub falhas: i64,
    pub bateria_pct_h: Option<f64>,
    pub piorou: Vec<String>,
}

fn media_em(serie: &Serie, minutos: &[i64]) -> Option<(f64, f64, usize)> {
    let (mut soma, mut mx, mut n) = (0.0, f64::MIN, 0usize);
    for ts in minutos {
        if let Some((m, x)) = serie.get(ts) {
            soma += m;
            mx = mx.max(*x);
            n += 1;
        }
    }
    (n > 0).then(|| (soma / n as f64, mx, n))
}

/// Bateria gasta por hora em frente (só minutos seguidos, sem carregar). Precisa de 15 min no mínimo.
fn bateria_por_hora(nivel: &Serie, carregando: &Serie, minutos: &[i64]) -> Option<f64> {
    let (mut queda, mut seg) = (0.0, 0.0);
    for par in minutos.windows(2) {
        let (a, b) = (par[0], par[1]);
        if b - a > 180 {
            continue;
        }
        let carrega = |t: i64| carregando.get(&t).map(|c| c.0 > 0.0).unwrap_or(false);
        if let (Some(na), Some(nb)) = (nivel.get(&a), nivel.get(&b)) {
            if !carrega(a) && !carrega(b) {
                queda += (na.0 - nb.0).max(0.0);
                seg += (b - a) as f64;
            }
        }
    }
    (seg >= 900.0).then(|| queda / (seg / 3600.0))
}

fn eh_falha(tipo: &str) -> bool {
    ["crash", "anr", "falha", "travou", "erro", "fechou_sozinho"].iter().any(|p| tipo.contains(p))
}

fn evento_do_app(v: &serde_json::Value, app: &str) -> bool {
    ["app", "pacote", "processo", "script"].iter().any(|k| v.get(*k).and_then(|x| x.as_str()) == Some(app))
}

fn ms_abertura(v: &serde_json::Value) -> Option<f64> {
    ["ms", "abertura_ms", "tempo_ms"].iter().find_map(|k| v.get(*k).and_then(|x| x.as_f64()))
}

/// Direção "ruim" de cada métrica e o quanto ela precisa piorar para virar aviso: (direção, mínimo absoluto, mínimo relativo).
/// `None` = métrica que não tem lado ruim (tráfego de rede, disco).
pub fn limite_piora(chave: &str) -> Option<(f64, f64, f64)> {
    if chave.starts_with("temp.") || chave == "bateria.temp_c" {
        Some((1.0, 2.0, 0.0))
    } else if chave == "ram.disponivel_mb" || chave == "bateria.nivel_pct" {
        Some((-1.0, 50.0, 0.2))
    } else if chave == "wifi.rssi_dbm" {
        Some((-1.0, 5.0, 0.0))
    } else if chave.starts_with("rede.ping.") {
        Some((1.0, 5.0, 0.5))
    } else if chave.ends_with("_pct") && (chave.contains("cpu") || chave.contains("gpu") || chave.contains("mem")) {
        Some((1.0, 5.0, 0.25))
    } else if matches!(chave, "carga.1min" | "ram.usada_mb" | "swap.usada_mb" | "gpu.mem_dedicada_mb") {
        Some((1.0, 0.5, 0.2))
    } else {
        None
    }
}

/// Texto do aviso se `depois` está pior que `antes` além do limite da métrica.
pub fn piorou(chave: &str, antes: f64, depois: f64) -> Option<String> {
    let (dir, abs, rel) = limite_piora(chave)?;
    let pior = dir * (depois - antes);
    (pior >= abs && pior >= rel * antes.abs()).then(|| format!("{chave}: {} -> {}{}", fmt(antes), fmt(depois), unidade(chave)))
}

fn unidade(chave: &str) -> &'static str {
    if chave.ends_with("_c") {
        " °C"
    } else if chave.ends_with("_pct") {
        " %"
    } else if chave.ends_with("_mb") {
        " MB"
    } else if chave.ends_with("_kbs") {
        " kB/s"
    } else if chave.ends_with("_dbm") {
        " dBm"
    } else if chave.ends_with("_ms") || chave.ends_with(".ms") {
        " ms"
    } else {
        ""
    }
}

fn hora_do_dia(ts: i64) -> usize {
    ((ts - 3 * 3600).rem_euclid(86_400) / 3600) as usize
}

/// Apps vistos na janela, com o tempo em frente: (aparelho, app, segundos), do mais usado ao menos usado.
pub fn apps_usados(b: &Banco, desde: i64) -> rusqlite::Result<Vec<(String, String, f64)>> {
    let mut st = b.con.prepare(
        "SELECT disp, app, SUM(segundos) FROM uso_app WHERE ts >= ?1 GROUP BY disp, app ORDER BY 3 DESC",
    )?;
    let v = st
        .query_map(params![desde], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, f64>(2)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(v.into_iter().filter(|x| app_de_verdade(&x.1)).collect())
}

/// Acha o app pelo nome: igual (sem diferenciar maiúsculas) primeiro, senão pedaço do nome. Devolve os candidatos.
pub fn achar_app(b: &Banco, nome: &str, desde: i64, disp: Option<&str>) -> rusqlite::Result<Vec<(String, String, f64)>> {
    let alvo = nome.trim().to_lowercase();
    let todos: Vec<_> = apps_usados(b, desde)?.into_iter().filter(|x| disp.is_none_or(|d| d == x.0)).collect();
    let iguais: Vec<_> = todos.iter().filter(|x| x.1.to_lowercase() == alvo).cloned().collect();
    if !iguais.is_empty() || alvo.is_empty() {
        return Ok(iguais);
    }
    Ok(todos.into_iter().filter(|x| x.1.to_lowercase().contains(&alvo)).collect())
}

/// Monta o perfil de um app num aparelho. A janela é a do `Dados` (padrão 7 dias); "recente" = últimos 2 dias.
pub fn perfil(d: &mut Dados, disp: &str, app: &str) -> rusqlite::Result<Perfil> {
    let dias = ((d.agora - d.desde) / 86_400).max(1);
    let recente = d.agora - if dias >= 4 { 2 } else { 1 } * 86_400;
    let mut p = Perfil { disp: disp.to_string(), app: app.to_string(), dias, ..Default::default() };

    let mut st = d.b.con.prepare_cached("SELECT ts, segundos, toques FROM uso_app WHERE disp = ?1 AND app = ?2 AND ts >= ?3 ORDER BY ts")?;
    let uso: Vec<(i64, f64, i64)> = st
        .query_map(params![disp, app, d.desde], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut dias_vistos = std::collections::BTreeSet::new();
    let mut frente = Vec::new();
    for (ts, seg, toques) in &uso {
        p.segundos += seg;
        p.toques += toques;
        p.segundos_por_hora[hora_do_dia(*ts)] += seg;
        if *seg > 0.0 {
            dias_vistos.insert((ts - 3 * 3600).div_euclid(86_400));
        }
        if *seg >= LIMIAR_FRENTE_S {
            frente.push(*ts);
        }
    }
    p.dias_com_uso = dias_vistos.len();
    p.minutos_frente = frente.len();
    let (antes, depois): (Vec<i64>, Vec<i64>) = frente.iter().partition(|t| **t < recente);

    for chave in d.chaves(disp)? {
        let s = d.serie(disp, &chave)?;
        if s.is_empty() {
            continue;
        }
        if let Some((media, maximo, n)) = media_em(&s, &frente) {
            let media_aparelho = s.values().map(|x| x.0).sum::<f64>() / s.len() as f64;
            p.metricas.push(MetricaApp { chave: chave.clone(), media, maximo, minutos: n, media_aparelho });
        }
        if let (Some(a), Some(b)) = (media_em(&s, &antes), media_em(&s, &depois)) {
            if a.2 >= 10 && b.2 >= 10 {
                if let Some(txt) = piorou(&chave, a.0, b.0) {
                    p.piorou.push(txt);
                }
            }
        }
    }

    let nivel = d.serie(disp, "bateria.nivel_pct")?;
    let carregando = d.serie(disp, "bateria.carregando")?;
    p.bateria_pct_h = bateria_por_hora(&nivel, &carregando, &frente);
    if let (Some(a), Some(b)) = (bateria_por_hora(&nivel, &carregando, &antes), bateria_por_hora(&nivel, &carregando, &depois)) {
        if b - a >= 1.0 && b >= a * 1.2 {
            p.piorou.push(format!("bateria gasta em frente: {a:.1} -> {b:.1} %/h"));
        }
    }

    // toques: mapa de calor da grade 6x12 (dia UTC, como o agregador grava)
    let dia0 = d.desde.div_euclid(86_400);
    let mut st = d.b.con.prepare_cached("SELECT celula, tipo, SUM(n) FROM toque WHERE disp = ?1 AND app = ?2 AND dia >= ?3 GROUP BY celula, tipo")?;
    let mut grade: BTreeMap<u16, i64> = BTreeMap::new();
    let mut tipos: BTreeMap<String, i64> = BTreeMap::new();
    for l in st.query_map(params![disp, app, dia0], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))? {
        let (c, t, n) = l?;
        *grade.entry(c.clamp(0, 71) as u16).or_default() += n;
        *tipos.entry(t).or_default() += n;
    }
    p.grade = grade.into_iter().collect();
    p.toques_por_tipo = tipos.into_iter().collect();

    // eventos que citam o app (app_frente, processo_novo, app_abriu, crash/ANR...)
    let ev = d.eventos(disp)?;
    let mut contagem: BTreeMap<String, i64> = BTreeMap::new();
    let (mut ms, mut falhas_antes, mut falhas_depois) = (Vec::new(), 0i64, 0i64);
    for (ts, tipo, v) in ev.iter() {
        if !evento_do_app(v, app) {
            continue;
        }
        *contagem.entry(tipo.clone()).or_default() += 1;
        if tipo == "app_frente" || tipo == "processo_novo" {
            p.vezes_em_frente += 1;
        }
        if tipo == "app_abriu" {
            if let Some(x) = ms_abertura(v) {
                ms.push((*ts, x));
            }
        }
        if eh_falha(tipo) {
            p.falhas += 1;
            if *ts < recente { falhas_antes += 1 } else { falhas_depois += 1 }
        }
    }
    let mut ev: Vec<(String, i64)> = contagem.into_iter().collect();
    ev.sort_by(|a, b| b.1.cmp(&a.1));
    p.eventos = ev;
    if !ms.is_empty() {
        let soma: f64 = ms.iter().map(|x| x.1).sum();
        let mx = ms.iter().map(|x| x.1).fold(f64::MIN, f64::max);
        p.abertura_ms = Some((soma / ms.len() as f64, mx, ms.len()));
        let med = |v: Vec<f64>| (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64);
        let a = med(ms.iter().filter(|x| x.0 < recente).map(|x| x.1).collect());
        let b = med(ms.iter().filter(|x| x.0 >= recente).map(|x| x.1).collect());
        if let (Some(a), Some(b)) = (a, b) {
            if b >= a * 1.2 && b - a >= 100.0 {
                p.piorou.push(format!("tempo de abertura: {a:.0} -> {b:.0} ms"));
            }
        }
    }
    // falhas por hora em frente: recente contra o resto
    let h_antes = antes.len() as f64 / 60.0;
    let h_depois = depois.len() as f64 / 60.0;
    if falhas_depois > 0 && h_depois >= 0.25 {
        let taxa_d = falhas_depois as f64 / h_depois;
        let taxa_a = if h_antes >= 0.25 { falhas_antes as f64 / h_antes } else { 0.0 };
        if taxa_d > taxa_a * 1.5 {
            p.piorou.push(format!("falhas (crash/ANR) por hora em frente: {taxa_a:.1} -> {taxa_d:.1}"));
        }
    }
    p.metricas.sort_by(|a, b| a.chave.cmp(&b.chave));
    Ok(p)
}

fn regiao(celula: u16) -> String {
    let (lin, col) = (celula / 6, celula % 6);
    let v = if lin < 4 { "topo" } else if lin < 8 { "meio" } else { "base" };
    let h = if col < 2 { "esquerda" } else if col < 4 { "centro" } else { "direita" };
    format!("linha {} col {} ({v}, {h})", lin + 1, col + 1)
}

fn horarios(p: &Perfil) -> String {
    let mut h: Vec<(usize, f64)> = p.segundos_por_hora.iter().copied().enumerate().filter(|x| x.1 > 0.0).collect();
    h.sort_by(|a, b| b.1.total_cmp(&a.1));
    h.iter().take(3).map(|(hora, s)| format!("{hora:02}h ({:.0} min)", s / 60.0)).collect::<Vec<_>>().join(", ")
}

/// Texto curto de uma métrica em frente: "média (máx) e a diferença para a média do aparelho".
fn texto_metrica(m: &MetricaApp) -> String {
    let dif = m.media - m.media_aparelho;
    format!("{}: média {}{u}, máx {}{u} ({}{} contra a média do aparelho, {} min)", m.chave, fmt(m.media), fmt(m.maximo),
        if dif >= 0.0 { "+" } else { "" }, fmt(dif), m.minutos, u = unidade(&m.chave))
}

/// Perfil completo em Markdown (para `univo-tel app <nome>`).
pub fn perfil_md(p: &Perfil) -> String {
    let mut md = String::new();
    let _ = writeln!(md, "# Perfil de {} no {} (últimos {} dias)\n", p.app, p.disp, p.dias);
    if !p.outros_nomes.is_empty() {
        let _ = writeln!(md, "Outros nomes que também casam: {}\n", p.outros_nomes.join(", "));
    }
    let _ = writeln!(md, "## Uso\n");
    let _ = writeln!(md, "- em frente: {:.0} min em {} dia(s) ({:.0} min por dia de uso); minutos com o app dominante: {}",
        p.segundos / 60.0, p.dias_com_uso, if p.dias_com_uso > 0 { p.segundos / 60.0 / p.dias_com_uso as f64 } else { 0.0 }, p.minutos_frente);
    let _ = writeln!(md, "- horários mais usados (Brasília): {}", if p.segundos > 0.0 { horarios(p) } else { "-".into() });
    let _ = writeln!(md, "- vezes que veio para frente/abriu: {}", p.vezes_em_frente);
    match p.abertura_ms {
        Some((m, x, n)) => { let _ = writeln!(md, "- tempo de abertura: média {m:.0} ms, máx {x:.0} ms ({n} medidas)"); }
        None => { let _ = writeln!(md, "- tempo de abertura: sem medida (evento app_abriu ainda não coletado)"); }
    }
    let _ = writeln!(md, "- falhas (crash/ANR/erro): {}", p.falhas);
    if let Some(b) = p.bateria_pct_h {
        let _ = writeln!(md, "- bateria gasta em frente: {b:.1} %/h (sem carregar)");
    }
    let _ = writeln!(md, "\n## Aparelho enquanto o app estava em frente\n");
    if p.metricas.is_empty() {
        let _ = writeln!(md, "- sem minutos com métricas (app com menos de 30 s por minuto em frente, ou aparelho sem coleta)");
    }
    for m in &p.metricas {
        let _ = writeln!(md, "- {}", texto_metrica(m));
    }
    let _ = writeln!(md, "\n## Toques\n");
    let _ = writeln!(md, "- total: {}{}", p.toques,
        if p.toques_por_tipo.is_empty() { String::new() } else {
            format!(" ({})", p.toques_por_tipo.iter().map(|(t, n)| format!("{t} {n}")).collect::<Vec<_>>().join(", "))
        });
    if !p.grade.is_empty() {
        let mut g = p.grade.clone();
        g.sort_by(|a, b| b.1.cmp(&a.1));
        let _ = writeln!(md, "- áreas mais tocadas: {}", g.iter().take(5).map(|(c, n)| format!("{} = {n}", regiao(*c))).collect::<Vec<_>>().join("; "));
        let mx = g[0].1.max(1);
        let _ = writeln!(md, "- mapa (12 linhas x 6 colunas na orientação natural do painel, retrato; 0-9 = intensidade, . = nada):\n\n```");
        let mapa: HashMap<u16, i64> = p.grade.iter().copied().collect();
        for lin in 0..12u16 {
            let linha: String = (0..6u16)
                .map(|col| match mapa.get(&(lin * 6 + col)) {
                    Some(n) if *n > 0 => char::from(b'0' + ((n * 9 + mx - 1) / mx).clamp(1, 9) as u8),
                    _ => '.',
                })
                .collect();
            let _ = writeln!(md, "{linha}");
        }
        let _ = writeln!(md, "```");
    }
    if !p.eventos.is_empty() {
        let _ = writeln!(md, "\n## Eventos que citam o app\n");
        for (t, n) in p.eventos.iter().take(12) {
            let _ = writeln!(md, "- {t}: {n}");
        }
    }
    let _ = writeln!(md, "\n## O que piorou (últimos dias contra o começo da janela)\n");
    if p.piorou.is_empty() {
        let _ = writeln!(md, "- nada acima dos limites (ou poucos dados dos dois lados: precisa de 10 min em frente em cada)");
    }
    for x in &p.piorou {
        let _ = writeln!(md, "- {x}");
    }
    md
}

/// Linha compacta para o tópico tel-apps.md (as IAs pequenas do celular leem isso).
pub fn perfil_curto(p: &Perfil) -> String {
    let mut partes = vec![format!("{:.0} min em {} dia(s)", p.segundos / 60.0, p.dias_com_uso)];
    if p.segundos > 0.0 {
        partes.push(format!("horários {}", horarios(p)));
    }
    for chave in ["cpu.total_pct", "gpu.uso_pct", "ram.disponivel_mb", "bateria.temp_c"] {
        if let Some(m) = p.metricas.iter().find(|m| m.chave == chave) {
            partes.push(format!("{chave} {}{} ({:+.1} vs aparelho)", fmt(m.media), unidade(chave), m.media - m.media_aparelho));
        }
    }
    if let Some(m) = p.metricas.iter().filter(|m| m.chave.starts_with("temp.")).max_by(|a, b| a.maximo.total_cmp(&b.maximo)) {
        partes.push(format!("{} máx {}{}", m.chave, fmt(m.maximo), unidade(&m.chave)));
    }
    if p.toques > 0 {
        partes.push(format!("{} toques", p.toques));
    }
    if let Some((m, _, _)) = p.abertura_ms {
        partes.push(format!("abre em {m:.0} ms"));
    }
    if p.falhas > 0 {
        partes.push(format!("{} falhas", p.falhas));
    }
    if let Some(b) = p.bateria_pct_h {
        partes.push(format!("bateria {b:.1} %/h"));
    }
    if !p.piorou.is_empty() {
        partes.push(format!("PIOROU: {}", p.piorou.join("; ")));
    }
    format!("- {} ({}): {}", p.app, p.disp, partes.join("; "))
}

pub fn perfil_json(p: &Perfil) -> serde_json::Value {
    let r2 = |x: f64| (x * 100.0).round() / 100.0;
    serde_json::json!({
        "disp": p.disp, "app": p.app, "dias": p.dias, "outros_nomes": p.outros_nomes,
        "uso": {"segundos": p.segundos, "dias_com_uso": p.dias_com_uso, "minutos_frente": p.minutos_frente,
                "segundos_por_hora_brasilia": p.segundos_por_hora.to_vec(), "vezes_em_frente": p.vezes_em_frente},
        "metricas_em_frente": p.metricas.iter().map(|m| serde_json::json!({
            "chave": m.chave, "media": r2(m.media), "maximo": r2(m.maximo), "minutos": m.minutos, "media_aparelho": r2(m.media_aparelho)
        })).collect::<Vec<_>>(),
        "toques": {"total": p.toques,
                   "por_tipo": p.toques_por_tipo.iter().map(|(t, n)| (t.clone(), serde_json::json!(n))).collect::<serde_json::Map<_, _>>(),
                   "grade_6x12": p.grade.iter().map(|(c, n)| serde_json::json!({"celula": c, "linha": c / 6, "coluna": c % 6, "n": n})).collect::<Vec<_>>()},
        "eventos": p.eventos.iter().map(|(t, n)| (t.clone(), serde_json::json!(n))).collect::<serde_json::Map<_, _>>(),
        "abertura_ms": p.abertura_ms.map(|(m, x, n)| serde_json::json!({"media": r2(m), "maximo": r2(x), "n": n})),
        "falhas": p.falhas,
        "bateria_pct_por_hora": p.bateria_pct_h.map(r2),
        "piorou": p.piorou,
    })
}

/// Médias de cada métrica do aparelho num intervalo [desde, ate) pela tabela `hora` (barata para 7 dias).
fn medias_hora(b: &Banco, disp: &str, desde: i64, ate: i64) -> rusqlite::Result<HashMap<String, (f64, f64, f64, i64)>> {
    let mut st = b.con.prepare_cached(
        "SELECT chave, SUM(media * n) / SUM(n), MIN(minimo), MAX(maximo), SUM(n) FROM hora
         WHERE disp = ?1 AND ts >= ?2 AND ts < ?3 GROUP BY chave",
    )?;
    let v = st
        .query_map(params![disp, desde, ate], |r| Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(v)
}

/// Resumo de 1 tela dos últimos N dias (padrão 7) para o Claude Code ler antes de agir: aparelhos, anomalias,
/// eventos de atenção, apps mais usados e os piores por calor, RAM e falhas.
pub fn contexto(b: &Banco, agora: i64, dias: i64) -> rusqlite::Result<String> {
    let dias = dias.clamp(2, 90);
    let desde = agora - dias * 86_400;
    let ontem = agora - 86_400;
    let mut md = String::new();
    let _ = writeln!(md, "# Contexto da telemetria (últimos {dias} dias, gerado {})\n", hora_local(agora));
    let _ = writeln!(md, "Dados reais do univo-telemetria (PC, A12, FortiGate). Perfil de um app antes de testar: `univo-tel app <nome> [--dias N] [--json]`.\n");

    let mut st = b.con.prepare("SELECT DISTINCT disp FROM minuto WHERE ts >= ?1 UNION SELECT DISTINCT disp FROM hora WHERE ts >= ?1")?;
    let disps: Vec<String> = st.query_map(params![desde], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    let _ = writeln!(md, "## Aparelhos\n");
    let mut anomalias = Vec::new();
    for disp in &disps {
        let tab = tabela_metricas(b, disp, desde)?;
        let ultimo: Option<i64> = b.con.query_row("SELECT MAX(ts) FROM minuto WHERE disp = ?1", params![disp], |r| r.get(0))?;
        let pega = |c: &str| tab.iter().find(|x| x.0 == c);
        let mut partes = vec![format!("{} métricas", tab.len())];
        if let Some(t) = ultimo {
            partes.push(format!("última amostra {}", hora_local(t)));
        }
        if let Some(x) = pega("cpu.total_pct") {
            partes.push(format!("CPU média {} %, máx {} %", fmt(x.1), fmt(x.3)));
        }
        if let Some(x) = pega("ram.disponivel_mb") {
            partes.push(format!("RAM livre média {} MB, mín {} MB", fmt(x.1), fmt(x.2)));
        }
        if let Some(x) = pega("gpu.uso_pct") {
            partes.push(format!("GPU média {} %", fmt(x.1)));
        }
        if let Some(x) = tab.iter().filter(|x| x.0.starts_with("temp.") || x.0 == "bateria.temp_c").max_by(|a, b| a.3.total_cmp(&b.3)) {
            partes.push(format!("mais quente {} máx {} °C", x.0, fmt(x.3)));
        }
        if let Some(x) = pega("bateria.nivel_pct") {
            partes.push(format!("bateria mín {} %", fmt(x.2)));
        }
        let _ = writeln!(md, "- {disp}: {}", partes.join("; "));
        // anomalias: últimas 24 h contra os dias anteriores da janela
        let novo: HashMap<String, (f64, f64)> = tabela_metricas(b, disp, ontem)?.into_iter().map(|x| (x.0, (x.1, x.3))).collect();
        let velho = medias_hora(b, disp, desde, ontem - ontem.rem_euclid(3600))?;
        let mut chaves: Vec<&String> = novo.keys().collect();
        chaves.sort();
        for chave in chaves {
            let (Some(n), Some(v)) = (novo.get(chave), velho.get(chave)) else { continue };
            if v.3 < 10 {
                continue;
            }
            if let Some(txt) = piorou(chave, v.0, n.0) {
                anomalias.push(format!("{disp} {txt} (média; máx 24 h {})", fmt(n.1)));
            } else if (chave.starts_with("temp.") || chave == "bateria.temp_c") && n.1 >= v.2 + 3.0 {
                anomalias.push(format!("{disp} {chave}: pico {} °C nas 24 h (antes no máx {} °C)", fmt(n.1), fmt(v.2)));
            }
        }
    }
    let _ = writeln!(md, "\n## Anomalias (últimas 24 h contra os dias anteriores)\n");
    if anomalias.is_empty() {
        let _ = writeln!(md, "- nenhuma acima dos limites");
    }
    for a in anomalias.iter().take(15) {
        let _ = writeln!(md, "- {a}");
    }

    // eventos de atenção
    let mut st = b.con.prepare("SELECT disp, tipo, COUNT(*) FROM evento WHERE ts >= ?1 GROUP BY disp, tipo ORDER BY 3 DESC")?;
    let ev: Vec<(String, String, i64)> = st
        .query_map(params![desde], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let atencao: Vec<_> = ev
        .iter()
        .filter(|(_, t, _)| eh_falha(t) || matches!(t.as_str(), "ligacao_caiu" | "dmz_conserto" | "porta_mudou" | "aparelho_desligado"))
        .take(10)
        .collect();
    if !atencao.is_empty() {
        let _ = writeln!(md, "\n## Eventos de atenção ({dias} dias)\n");
        for (d, t, n) in atencao {
            let _ = writeln!(md, "- {d} {t}: {n}");
        }
    }

    // apps: mais usados e piores
    let apps = apps_usados(b, desde)?;
    if !apps.is_empty() {
        let _ = writeln!(md, "\n## Apps mais usados ({dias} dias)\n");
        let _ = writeln!(md, "{}", apps.iter().take(8).map(|(d, a, s)| format!("{a} ({d}) {:.0} min", s / 60.0)).collect::<Vec<_>>().join(" · "));
        let mut dados = Dados::novo(b, agora, dias);
        let mut calor = Vec::new();
        let mut ram = Vec::new();
        let mut falhas = Vec::new();
        for (disp, app, _) in apps.iter().take(30) {
            let p = perfil(&mut dados, disp, app)?;
            if let Some(m) = p.metricas.iter().filter(|m| (m.chave.starts_with("temp.") || m.chave == "bateria.temp_c") && m.minutos >= 5)
                .max_by(|a, b| (a.media - a.media_aparelho).total_cmp(&(b.media - b.media_aparelho)))
            {
                calor.push((m.media - m.media_aparelho, format!("{app} ({disp}) {}: {:+.1} °C (média {} °C)", m.chave, m.media - m.media_aparelho, fmt(m.media))));
            }
            if let Some(m) = p.metricas.iter().find(|m| m.chave == "ram.disponivel_mb" && m.minutos >= 5) {
                ram.push((m.media_aparelho - m.media, format!("{app} ({disp}): RAM livre {} MB ({:+.0} MB vs aparelho)", fmt(m.media), m.media - m.media_aparelho)));
            }
            if p.falhas > 0 {
                falhas.push((p.falhas as f64, format!("{app} ({disp}): {} falhas", p.falhas)));
            }
        }
        for (titulo, mut lista) in [("calor (acima da média do aparelho)", calor), ("RAM (menos livre)", ram), ("falhas (crash/ANR/erro)", falhas)] {
            lista.retain(|x| x.0 > 0.0);
            if lista.is_empty() {
                continue;
            }
            lista.sort_by(|a, b| b.0.total_cmp(&a.0));
            let _ = writeln!(md, "\n### Piores apps por {titulo}\n");
            for (_, t) in lista.iter().take(5) {
                let _ = writeln!(md, "- {t}");
            }
        }
    }
    Ok(md)
}

/// Tópico tel-apps.md: os 15 apps mais usados nos últimos 7 dias, uma linha de perfil cada.
pub fn escrever_apps(b: &Banco, pasta: &Path, agora: i64) -> rusqlite::Result<bool> {
    let apps = apps_usados(b, agora - 7 * 86_400)?;
    if apps.is_empty() {
        return Ok(false);
    }
    let mut dados = Dados::novo(b, agora, 7);
    let mut md = String::new();
    let _ = writeln!(md, "# tel-apps: perfil dos 15 apps mais usados (7 dias; gerado {})\n", hora_local(agora));
    let _ = writeln!(md, "Correlação por minuto: métricas do aparelho nos minutos em que o app ficou em frente (>= 30 s), comparadas com a média do aparelho.");
    let _ = writeln!(md, "Uso: antes de testar um app/jogo, saber quanto ele esquenta, pesa, gasta bateria e se piorou. Perfil completo: `univo-tel app <nome>`.\n");
    for (disp, app, _) in apps.iter().take(15) {
        let p = perfil(&mut dados, disp, app)?;
        let _ = writeln!(md, "{}", perfil_curto(&p));
    }
    Ok(std::fs::write(pasta.join("tel-apps.md"), md).is_ok())
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn alertas_do_celular() {
        let b = Banco::abrir(Path::new(":memory:")).unwrap();
        let agora = 200_000;
        for (k, v) in [("armazenamento.interna_livre_gb", 0.0), ("armazenamento.videos_na_interna", 5.0), ("bateria.nivel_pct", 2.0),
            ("armazenamento.cartao_livre_gb", 93.0)] {
            b.con.execute("INSERT INTO minuto VALUES (?1, 'a12', ?2, 1, ?3, ?3, ?3)", params![agora - 600, k, v]).unwrap();
        }
        for d in ["{\"resultado\":\"nao_reconheceu\"}", "{\"resultado\":\"nao_reconheceu\"}",
                  "{\"resultado\":\"reconheceu\",\"comando\":\"cel_bateria_status\"}"] {
            b.con.execute("INSERT INTO evento VALUES (?1, 'a12', 'faz_frase', ?2)", params![agora - 60, d]).unwrap();
        }
        b.con.execute("INSERT INTO evento VALUES (?1, 'a12', 'sd_gerente', '{\"acao\":\"levou\",\"arquivos\":72,\"mb\":232}')", params![agora - 60]).unwrap();
        b.con.execute("INSERT INTO evento VALUES (?1, 'a12', 'sd_gerente', '{\"acao\":\"levou\",\"arquivos\":3,\"mb\":10}')", params![agora - 30]).unwrap();
        b.con.execute("INSERT INTO evento VALUES (?1, 'a12', 'faz_frase', '{\"resultado\":\"nao_reconheceu\"}')", params![agora - 90_000]).unwrap();
        let a = alertas(&b, "a12", agora).unwrap();
        let txt = a.join("\n");
        assert!(txt.contains("memoria interna chegou a 0.0 GB"), "{txt}");
        assert!(txt.contains("5 video(s) do Open Camera"), "{txt}");
        assert!(txt.contains("bateria chegou a 2.0%"), "{txt}");
        assert!(!txt.contains("cartao SD com"), "{txt}");
        assert!(txt.contains("ENSINAR: 2 frase(s)"), "{txt}");   // a de ontem (fora das 24 h) nao conta
        assert!(txt.contains("levou 75 arquivo(s), 242 MB"), "{txt}");
        let dir = std::env::temp_dir().join("univo-tel-teste-alertas");
        escrever(&b, &dir, agora).unwrap();
        let md = std::fs::read_to_string(dir.join("tel-a12.md")).unwrap();
        assert!(md.find("## Alertas").unwrap() < md.find("## Últimas 24 h").unwrap(), "{md}");
    }

    #[test]
    fn alertas_explicam_o_motivo_e_o_modo_banco() {
        // 08/12/2026 (Rafael: "as telemetrias devem sempre explicar qualquer erro"): "20 ciclos sem rodar" sem o motivo
        // e "modo_banco adb_desligado: 16x" nao explicavam nada.
        let b = Banco::abrir(Path::new(":memory:")).unwrap();
        let agora = 200_000;
        for (i, d) in ["{\"acao\":\"nao_rodou\",\"motivo\":\"tela_acesa_e_em_uso\"}", "{\"acao\":\"nao_rodou\",\"motivo\":\"tela_acesa_e_em_uso\"}",
                       "{\"acao\":\"nao_rodou\",\"motivo\":\"camera_aberta\"}"].iter().enumerate() {
            b.con.execute("INSERT INTO evento VALUES (?1, 'a12', 'sd_gerente', ?2)", params![agora - 60 - i as i64, d]).unwrap();
        }
        for d in ["{\"acao\":\"adb_desligado\",\"app\":\"br.com.next\"}", "{\"acao\":\"adb_desligado\",\"app\":\"br.com.next\"}",
                  "{\"acao\":\"adb_devolvido\"}", "{\"acao\":\"entrou\",\"app\":\"com.mercadopago.wallet\"}"] {
            b.con.execute("INSERT INTO evento VALUES (?1, 'a12', 'modo_banco', ?2)", params![agora - 30, d]).unwrap();
        }
        b.con.execute("INSERT INTO evento VALUES (?1, 'a12', 'cabo_preferido', '{\"acao\":\"wifi_desligado\"}')", params![agora - 20]).unwrap();
        let txt = alertas(&b, "a12", agora).unwrap().join("\n");
        assert!(txt.contains("3 ciclo(s) sem rodar: tela acesa e em uso 2, camera aberta 1"), "{txt}");
        assert!(txt.contains("ADB foi DESLIGADO") && txt.contains("br.com.next 2"), "{txt}");
        assert!(txt.contains("ALERTA: o ADB foi desligado 2x e devolvido 1x"), "{txt}");
        assert!(txt.contains("app de banco/documento") && txt.contains("com.mercadopago.wallet 1"), "{txt}");
        assert!(txt.contains("Wi-Fi foi desligado porque o cabo tinha internet"), "{txt}");
        assert!(!txt.contains("modo_banco adb_desligado: "), "{txt}");
    }

    #[test]
    fn provedor_de_ia_que_falha_aparece_com_o_motivo() {
        // 08/12/2026: nvidia falhou 45 de 45 (403) e cloudflare 85% sem nenhum aviso; groq saudavel nao aparece
        let b = Banco::abrir(Path::new(":memory:")).unwrap();
        let agora = 200_000;
        for (d, ts) in [("{\"prov\":\"nvidia\",\"ok\":0,\"erro\":30,\"codigo\":\"403\"}", 100),
                        ("{\"prov\":\"nvidia\",\"ok\":0,\"erro\":15,\"codigo\":\"403\"}", 50),
                        ("{\"prov\":\"groq\",\"ok\":41,\"erro\":2,\"codigo\":\"429\"}", 50),
                        ("{\"prov\":\"cohere\",\"ok\":0,\"erro\":6,\"codigo\":\"429\"}", 50)] {
            b.con.execute("INSERT INTO evento VALUES (?1, 'pc', 'ia_provedor', ?2)", params![agora - ts, d]).unwrap();
        }
        let txt = alertas(&b, "pc", agora).unwrap().join("\n");
        assert!(txt.contains("IA: o provedor nvidia falhou 45 de 45 chamadas (HTTP 403: acesso negado"), "{txt}");
        assert!(!txt.contains("groq") && !txt.contains("cohere"), "{txt}");
    }

    #[test]
    fn escreve_topico() {
        let b = Banco::abrir(Path::new(":memory:")).unwrap();
        b.con.execute("INSERT INTO minuto VALUES (1000, 'pc', 'cpu.total_pct', 6, 12.5, 3.0, 40.0)", []).unwrap();
        b.con.execute("INSERT INTO uso_app VALUES (1000, 'pc', 'obs64.exe', 600.0, 0)", []).unwrap();
        let dir = std::env::temp_dir().join("univo-tel-teste-resumo");
        let feitos = escrever(&b, &dir, 2000).unwrap();
        assert_eq!(feitos, vec!["tel-pc".to_string(), "tel-apps".to_string()]);
        let txt = std::fs::read_to_string(dir.join("tel-pc.md")).unwrap();
        assert!(txt.contains("cpu.total_pct: 12.5 / 3.0 / 40.0 (6)"), "{txt}");
        assert!(txt.contains("obs64.exe: 10 min"), "{txt}");
    }

    /// Banco sintético: 7 dias; o jogo com.exemplo.jogo no a12 das 20h às 21h (Brasília) todo dia, esquentando mais nos
    /// 2 últimos dias; um app calmo; o PC com um processo; eventos de abertura e crash; toques na base direita.
    fn banco_sintetico(agora: i64) -> Banco {
        let b = Banco::abrir(Path::new(":memory:")).unwrap();
        let tx = b.con.unchecked_transaction().unwrap();
        for dia in 0..7i64 {
            let base = agora - (7 - dia) * 86_400;
            let base = base - base.rem_euclid(86_400) + 23 * 3600; // 23h UTC = 20h em Brasília
            let recente = dia >= 5;
            for m in 0..120i64 {
                let ts = base + m * 60;
                let jogo = m < 60;
                let app = if jogo { "com.exemplo.jogo" } else { "com.exemplo.calmo" };
                tx.execute("INSERT INTO uso_app VALUES (?1, 'a12', ?2, 60.0, ?3)", params![ts, app, if jogo { 2 } else { 0 }]).unwrap();
                let temp = if jogo { if recente { 44.0 } else { 39.0 } } else { 33.0 };
                let nivel = 100.0 - (m as f64) * if jogo { 0.3 } else { 0.1 };
                for (chave, v) in [("bateria.temp_c", temp), ("temp.ap_c", temp + 5.0), ("cpu.total_pct", if jogo { 70.0 } else { 10.0 }),
                    ("ram.disponivel_mb", if jogo { 500.0 } else { 1500.0 }), ("bateria.nivel_pct", nivel), ("bateria.carregando", 0.0)] {
                    tx.execute("INSERT INTO minuto VALUES (?1, 'a12', ?2, 1, ?3, ?3, ?3)", params![ts, chave, v]).unwrap();
                }
                tx.execute("INSERT INTO uso_app VALUES (?1, 'pc', 'firefox.exe', 60.0, 0)", params![ts]).unwrap();
                tx.execute("INSERT INTO minuto VALUES (?1, 'pc', 'cpu.total_pct', 6, 20, 5, 50)", params![ts]).unwrap();
            }
            // hora consolidada (para o contexto): a12 mais quente nas últimas 24 h
            for h in 0..24i64 {
                let ts = agora - (7 - dia) * 86_400 + h * 3600;
                let ts = ts - ts.rem_euclid(3600);
                let v = if dia == 6 { 45.0 } else { 33.0 };
                tx.execute("INSERT OR REPLACE INTO hora VALUES (?1, 'a12', 'bateria.temp_c', 60, ?2, ?2, ?2)", params![ts, v]).unwrap();
            }
            tx.execute("INSERT INTO evento VALUES (?1, 'a12', 'app_abriu', ?2)",
                params![base, format!("{{\"app\":\"com.exemplo.jogo\",\"ms\":{}}}", if recente { 2500 } else { 1200 })]).unwrap();
            tx.execute("INSERT INTO evento VALUES (?1, 'a12', 'app_frente', '{\"app\":\"com.exemplo.jogo\",\"anterior\":\"com.android.launcher\"}')", params![base]).unwrap();
            if recente {
                tx.execute("INSERT INTO evento VALUES (?1, 'a12', 'app_crash', '{\"pacote\":\"com.exemplo.jogo\"}')", params![base + 1800]).unwrap();
            }
            let d = base.div_euclid(86_400);
            tx.execute("INSERT INTO toque VALUES (?1, 'a12', 'com.exemplo.jogo', 71, 'toque', 50)", params![d]).unwrap();
            tx.execute("INSERT INTO toque VALUES (?1, 'a12', 'com.exemplo.jogo', 0, 'deslize', 5)", params![d]).unwrap();
        }
        tx.execute("INSERT INTO uso_app VALUES (?1, 'pc', '(ocioso)', 9999.0, 0)", params![agora - 100]).unwrap();
        tx.execute("INSERT INTO uso_app VALUES (?1, 'pc', 'ocioso', 9999.0, 0)", params![agora - 100]).unwrap();
        tx.commit().unwrap();
        b
    }

    const AGORA: i64 = 1_796_000_000; // 2026-11-29 21:53 em Brasília

    #[test]
    fn perfil_do_jogo() {
        let b = banco_sintetico(AGORA);
        let mut d = Dados::novo(&b, AGORA, 7);
        let p = perfil(&mut d, "a12", "com.exemplo.jogo").unwrap();
        assert_eq!(p.dias_com_uso, 7);
        assert!((p.segundos - 7.0 * 3600.0).abs() < 1.0, "{}", p.segundos);
        assert_eq!(p.segundos_por_hora[20], 7.0 * 3600.0);
        assert_eq!(p.toques, 7 * 60 * 2);
        let t = p.metricas.iter().find(|m| m.chave == "bateria.temp_c").unwrap();
        assert!(t.media > t.media_aparelho + 3.0, "{t:?}");
        let r = p.metricas.iter().find(|m| m.chave == "ram.disponivel_mb").unwrap();
        assert_eq!(r.media, 500.0);
        assert!(p.metricas.iter().any(|m| m.chave == "temp.ap_c"), "temp.* entra sozinha");
        assert_eq!(p.falhas, 2);
        assert_eq!(p.vezes_em_frente, 7);
        let (ms, mx, n) = p.abertura_ms.unwrap();
        assert_eq!((mx, n), (2500.0, 7));
        assert!(ms > 1200.0);
        let bat = p.bateria_pct_h.unwrap();
        assert!((bat - 18.0).abs() < 0.5, "{bat}"); // 0,3 % por minuto
        assert_eq!(p.grade, vec![(0, 35), (71, 350)]);
        let txt = p.piorou.join(" | ");
        assert!(txt.contains("bateria.temp_c: 39.0 -> 44.0"), "{txt}");
        assert!(txt.contains("tempo de abertura"), "{txt}");
        assert!(txt.contains("falhas"), "{txt}");
        assert!(!txt.contains("cpu.total_pct"), "CPU igual não pode aparecer: {txt}");
        let md = perfil_md(&p);
        assert!(md.contains("linha 12 col 6 (base, direita) = 350"), "{md}");
        assert!(md.contains("\n.....9\n```"), "{md}");
        assert!(md.contains("20h (420 min)"), "{md}");
        let j = perfil_json(&p);
        assert_eq!(j["falhas"], 2);
        assert_eq!(j["toques"]["grade_6x12"][1]["linha"], 11);
        assert_eq!(j["eventos"]["app_crash"], 2);
    }

    #[test]
    fn perfil_do_app_calmo_e_do_pc() {
        let b = banco_sintetico(AGORA);
        let mut d = Dados::novo(&b, AGORA, 7);
        let p = perfil(&mut d, "a12", "com.exemplo.calmo").unwrap();
        assert!(p.piorou.is_empty(), "{:?}", p.piorou);
        assert_eq!(p.falhas, 0);
        assert!(p.abertura_ms.is_none());
        let pc = perfil(&mut d, "pc", "firefox.exe").unwrap();
        assert_eq!(pc.minutos_frente, 7 * 120);
        assert_eq!(pc.metricas.len(), 1);
        assert!(pc.bateria_pct_h.is_none());
        assert!(perfil_md(&pc).contains("sem medida"));
    }

    #[test]
    fn acha_app_por_pedaco_e_ignora_ocioso() {
        let b = banco_sintetico(AGORA);
        let desde = AGORA - 7 * 86_400;
        assert_eq!(achar_app(&b, "COM.EXEMPLO.JOGO", desde, None).unwrap().len(), 1);
        let v = achar_app(&b, "exemplo", desde, None).unwrap();
        assert_eq!(v.len(), 2);
        assert!(achar_app(&b, "firefox", desde, Some("a12")).unwrap().is_empty());
        assert!(achar_app(&b, "ocioso", desde, None).unwrap().is_empty());
        assert!(apps_usados(&b, desde).unwrap().iter().all(|x| x.1 != "(ocioso)"));
    }

    #[test]
    fn regras_de_piora() {
        assert!(piorou("temp.cpu_c", 40.0, 43.0).is_some());
        assert!(piorou("temp.cpu_c", 40.0, 41.0).is_none());
        assert!(piorou("ram.disponivel_mb", 1000.0, 700.0).is_some());
        assert!(piorou("ram.disponivel_mb", 1000.0, 1500.0).is_none());
        assert!(piorou("cpu.total_pct", 10.0, 12.0).is_none(), "2 pontos não é piora");
        assert!(piorou("rede.rx_kbs", 1.0, 999.0).is_none(), "tráfego não tem lado ruim");
        let n: Serie = [(0, (100.0, 100.0)), (60, (99.0, 99.0)), (600, (98.0, 98.0)), (660, (97.0, 97.0))].into_iter().collect();
        let c: Serie = HashMap::new();
        assert!(bateria_por_hora(&n, &c, &[0, 60, 600, 660]).is_none(), "menos de 15 min");
    }

    #[test]
    fn contexto_e_topico_apps() {
        let b = banco_sintetico(AGORA);
        let md = contexto(&b, AGORA, 7).unwrap();
        assert!(md.contains("## Aparelhos"), "{md}");
        assert!(md.contains("a12 bateria.temp_c: 33.0 -> 44.5"), "{md}");
        assert!(md.contains("a12 app_crash: 2"), "{md}");
        assert!(md.contains("### Piores apps por calor"), "{md}");
        assert!(md.contains("- com.exemplo.jogo (a12) temp.ap_c: +3.7 °C") || md.contains("- com.exemplo.jogo (a12) bateria.temp_c: +3.7 °C"), "{md}");
        assert!(md.contains("com.exemplo.jogo (a12): 2 falhas"), "{md}");
        assert!(md.lines().count() < 60, "1 tela: {}", md.lines().count());
        let dir = std::env::temp_dir().join("univo-tel-teste-apps");
        let _ = std::fs::create_dir_all(&dir);
        assert!(escrever_apps(&b, &dir, AGORA).unwrap());
        let txt = std::fs::read_to_string(dir.join("tel-apps.md")).unwrap();
        assert!(txt.contains("- com.exemplo.jogo (a12): 420 min em 7 dia(s)"), "{txt}");
        assert!(txt.contains("PIOROU: bateria.temp_c"), "{txt}");
        assert!(txt.contains("- firefox.exe (pc)"), "{txt}");
        assert!(!txt.contains("ocioso"), "{txt}");
        assert!(!txt.contains('@') && !txt.contains("://"), "privacidade");
    }

}
