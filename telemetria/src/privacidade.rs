//! Travas de privacidade aplicadas ANTES de gravar (regras do Rafael: nada de aluno, senha ou conteúdo em telemetria).

/// Nome de app/processo aceitável: curto, sem barra, sem espaço estranho; caminho vira só o nome do arquivo.
/// Nomes que parecem conter dado pessoal (e-mail, número longo) são trocados por "(oculto)".
pub fn nome_app(bruto: &str) -> String {
    let base = bruto.rsplit(['\\', '/']).next().unwrap_or(bruto).trim();
    let limpo: String = base
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ' ' | '+'))
        .take(80)
        .collect();
    let digitos = limpo.chars().filter(|c| c.is_ascii_digit()).count();
    if limpo.is_empty() || bruto.contains('@') || digitos >= 8 {
        "(oculto)".to_string()
    } else {
        limpo
    }
}

/// Chave de métrica: só letras minúsculas, dígitos, ponto e sublinhado.
pub fn chave_valida(chave: &str) -> bool {
    !chave.is_empty()
        && chave.len() <= 64
        && chave.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_')
}

/// Detalhe de evento: só objetos rasos com números, booleanos e textos curtos já passados por `nome_app`.
pub fn detalhe_seguro(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Object(m) => m.len() <= 12
            && m.iter().all(|(k, x)| {
                chave_valida(k)
                    && match x {
                        serde_json::Value::Number(_) | serde_json::Value::Bool(_) | serde_json::Value::Null => true,
                        serde_json::Value::String(s) => s.len() <= 80 && !s.contains('@') && !s.contains("://"),
                        _ => false,
                    }
            }),
        _ => false,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn nomes() {
        assert_eq!(nome_app(r"C:\Program Files\Firefox\firefox.exe"), "firefox.exe");
        assert_eq!(nome_app("com.whatsapp"), "com.whatsapp");
        assert_eq!(nome_app("aluno@escola.sp.gov.br"), "(oculto)");
        assert_eq!(nome_app("12345678901"), "(oculto)");
    }
    #[test]
    fn detalhes() {
        assert!(detalhe_seguro(&serde_json::json!({"processo": "cmd.exe", "pai": "explorer.exe", "pid": 12})));
        assert!(!detalhe_seguro(&serde_json::json!({"url": "https://sed.educacao.sp.gov.br"})));
        assert!(!detalhe_seguro(&serde_json::json!({"titulo": {"x": 1}})));
        assert!(!detalhe_seguro(&serde_json::json!("texto solto")));
    }
}
