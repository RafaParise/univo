//! univo-tel: linha de comando do coletor (com console). O processo de fundo é o `univo-tel-bg` (sem janela).
//!   univo-tel coletar [--segundos N]   roda o coletor em primeiro plano (N = parar depois de N s; para teste e custo)
//!   univo-tel resumo                   reescreve os tópicos tel-*.md agora
//!   univo-tel status                   quantas linhas, últimas amostras por aparelho e o custo do próprio coletor
//!   univo-tel app <nome> [--dias N] [--disp pc|a12] [--json]
//!                                      perfil de um app/jogo/processo (uso, horários, CPU/RAM/GPU/temperatura em frente,
//!                                      toques, abertura, falhas, bateria por hora, o que piorou) para usar ANTES de testar
//!   univo-tel contexto [--dias N]      resumo de 1 tela (Markdown) dos últimos N dias (padrão 7) para o Claude Code

use std::time::{Duration, Instant};
use univo_tel::{banco::Banco, coleta::agora_s, motor, pasta_dados, pasta_topicos, resumo};

const SERIAL_A12: &str = "SERIAL0001";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("status");
    match cmd {
        "coletar" => {
            let limite = args
                .iter()
                .position(|a| a == "--segundos")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<u64>().ok());
            let inicio = Instant::now();
            let (tx, rx) = std::sync::mpsc::channel();
            let mut fontes = univo_tel::pc::fontes();
            fontes.extend(univo_tel::pc_dispositivos::fontes());
            fontes.push(Box::new(univo_tel::fortigate::FortiGate::default()));
            fontes.extend(univo_tel::android::fontes(SERIAL_A12, Some(tx)));
            motor::rodar(fontes, Some(rx), move || limite.map(|s| inicio.elapsed() >= Duration::from_secs(s)).unwrap_or(false));
        }
        "resumo" => match Banco::abrir(&pasta_dados().join("tel.db")) {
            Ok(b) => match resumo::escrever(&b, &pasta_topicos(), agora_s()) {
                Ok(f) => println!("tópicos: {} em {}", f.join(", "), pasta_topicos().display()),
                Err(e) => eprintln!("resumo: {e}"),
            },
            Err(e) => eprintln!("banco: {e}"),
        },
        "app" => {
            let opcao = |nome: &str| args.iter().position(|a| a == nome).and_then(|i| args.get(i + 1)).cloned();
            let dias = opcao("--dias").and_then(|v| v.parse::<i64>().ok()).unwrap_or(7).clamp(1, 90);
            let disp = opcao("--disp");
            // o nome é o 1º argumento que não é opção nem valor de opção
            let mut nome = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--dias" | "--disp" => i += 2,
                    "--json" => i += 1,
                    a => {
                        nome.get_or_insert(a.to_string());
                        i += 1;
                    }
                }
            }
            let Some(nome) = nome else {
                eprintln!("use: univo-tel app <nome> [--dias N] [--disp pc|a12] [--json]");
                std::process::exit(2);
            };
            let json = args.iter().any(|a| a == "--json");
            std::process::exit(perfil_app(&nome, dias, disp.as_deref(), json));
        }
        "contexto" => {
            let dias = args
                .iter()
                .position(|a| a == "--dias")
                .and_then(|i| args.get(i + 1))
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(7);
            match Banco::abrir(&pasta_dados().join("tel.db")).and_then(|b| resumo::contexto(&b, agora_s(), dias)) {
                Ok(md) => print!("{md}"),
                Err(e) => eprintln!("contexto: {e}"),
            }
        }
        // 06/12/2026: uma linha por aparelho com os alertas das ultimas 24 h (o gancho do Claude Code e o Univo leem)
        "alertas" => match Banco::abrir(&pasta_dados().join("tel.db")) {
            Ok(b) => {
                for disp in ["a12", "pc", "fgt"] {
                    match resumo::alertas(&b, disp, agora_s()) {
                        Ok(a) if !a.is_empty() => println!("{disp}: {}", a.join("; ")),
                        Ok(_) => {}
                        Err(e) => eprintln!("alertas {disp}: {e}"),
                    }
                }
            }
            Err(e) => eprintln!("banco: {e}"),
        },
        "status" => match Banco::abrir(&pasta_dados().join("tel.db")) {
            Ok(b) => {
                let q = |sql: &str| b.con.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap_or(-1);
                println!("banco: {}", pasta_dados().join("tel.db").display());
                println!(
                    "linhas: minuto {} · hora {} · evento {} · uso_app {} · toque {}",
                    q("SELECT COUNT(*) FROM minuto"),
                    q("SELECT COUNT(*) FROM hora"),
                    q("SELECT COUNT(*) FROM evento"),
                    q("SELECT COUNT(*) FROM uso_app"),
                    q("SELECT COUNT(*) FROM toque")
                );
                let mut st = b
                    .con
                    .prepare("SELECT disp, COUNT(DISTINCT chave), MAX(ts) FROM minuto GROUP BY disp")
                    .expect("consulta");
                let linhas = st
                    .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)))
                    .expect("consulta");
                for l in linhas.flatten() {
                    println!("  {}: {} métricas, última em {}", l.0, l.1, univo_tel::coleta::hora_local(l.2));
                }
                for chave in ["tel.cpu_pct", "tel.ram_mb"] {
                    if let Ok((m, x)) = b.con.query_row(
                        "SELECT AVG(media), MAX(maximo) FROM minuto WHERE disp='pc' AND chave=?1",
                        [chave],
                        |r| Ok((r.get::<_, f64>(0)?, r.get::<_, f64>(1)?)),
                    ) {
                        println!("custo do coletor {chave}: média {m:.2}, máx {x:.2}");
                    }
                }
            }
            Err(e) => eprintln!("banco: {e}"),
        },
        _ => eprintln!("use: univo-tel coletar [--segundos N] | resumo | alertas | status | app <nome> [--dias N] [--disp D] [--json] | contexto [--dias N]"),
    }
}

/// `univo-tel app`: acha o app pelo nome (igual ou pedaço) e imprime o perfil. Devolve o código de saída.
fn perfil_app(nome: &str, dias: i64, disp: Option<&str>, json: bool) -> i32 {
    let b = match Banco::abrir(&pasta_dados().join("tel.db")) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("banco: {e}");
            return 1;
        }
    };
    let agora = agora_s();
    let r = (|| -> rusqlite::Result<i32> {
        let candidatos = resumo::achar_app(&b, nome, agora - dias * 86_400, disp)?;
        let Some((d, app, _)) = candidatos.first().cloned() else {
            let mais = resumo::apps_usados(&b, agora - dias * 86_400)?;
            eprintln!("nenhum app com \"{nome}\" nos últimos {dias} dias. Mais usados: {}",
                mais.iter().take(10).map(|x| format!("{} ({})", x.1, x.0)).collect::<Vec<_>>().join(", "));
            return Ok(3);
        };
        let mut dados = resumo::Dados::novo(&b, agora, dias);
        let mut p = resumo::perfil(&mut dados, &d, &app)?;
        p.outros_nomes = candidatos.iter().skip(1).take(8).map(|x| format!("{} ({})", x.1, x.0)).collect();
        if json {
            println!("{}", serde_json::to_string_pretty(&resumo::perfil_json(&p)).unwrap_or_default());
        } else {
            print!("{}", resumo::perfil_md(&p));
        }
        Ok(0)
    })();
    r.unwrap_or_else(|e| {
        eprintln!("perfil: {e}");
        1
    })
}
