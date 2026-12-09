//! univo-telemetria: coletor leve e invisível de telemetria do PC e do celular (pedido do Rafael, 29/11/2026).
//!
//! Só NÚMEROS e NOMES de processo/pacote: nunca título de janela, URL, texto digitado, área de transferência ou
//! conteúdo de tela (regras 7 e 8 do Ordoc: dado de aluno nunca vai para IA). Toque no celular vira contagem e mapa
//! de calor por app, e é descartado com o teclado ou a tela de bloqueio abertos (senha/PIN não se reconstroem).
//!
//! Fluxo: cada `Fonte` (pc, android pelo adb...) devolve `Registro`s; o `Agregador` junta por minuto (n, média, mín,
//! máx) e grava uma vez por minuto no SQLite (WAL); `resumo` escreve os tópicos `tel-*.md` que os dois Univo leem.

pub mod agregador;
pub mod android;
pub mod banco;
pub mod coleta;
pub mod correlacao;
pub mod fortigate;
pub mod ia;
pub mod motor;
pub mod pc;
pub mod pc_dispositivos;
pub mod privacidade;
pub mod remoto;
pub mod resumo;
pub mod spool;

use std::path::PathBuf;

/// Pasta dos dados (fora de qualquer repositório git): %LOCALAPPDATA%\univo-telemetria
pub fn pasta_dados() -> PathBuf {
    let base = std::env::var_os("UNIVO_TEL_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("univo-telemetria")))
        .unwrap_or_else(|| PathBuf::from("univo-telemetria"));
    let _ = std::fs::create_dir_all(&base);
    base
}

/// Pasta dos tópicos da memória do univo-windows (o `aulas.py exportar --celular` leva os `tel-*.md` ao celular).
pub fn pasta_topicos() -> PathBuf {
    std::env::var_os("UNIVO_TOPICOS")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .map(|p| PathBuf::from(p).join("univo-windows").join("memoria").join("topicos"))
        })
        .unwrap_or_else(|| PathBuf::from("topicos"))
}

/// Registro de erros do coletor (o processo de fundo não tem console).
pub fn registrar(msg: &str) {
    use std::io::Write;
    // nos testes não escreve no tel.log de verdade (o trocar_alvo dos testes registraria trocas que não aconteceram)
    if cfg!(test) {
        return;
    }
    let caminho = pasta_dados().join("tel.log");
    // arquivo pequeno: passou de 512 KB, recomeça (o histórico que importa está no banco)
    if std::fs::metadata(&caminho).map(|m| m.len() > 512 * 1024).unwrap_or(false) {
        let _ = std::fs::rename(&caminho, pasta_dados().join("tel.1.log"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&caminho) {
        let _ = writeln!(f, "{} {}", coleta::agora_iso(), msg);
    }
}
