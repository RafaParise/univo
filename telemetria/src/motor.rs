//! O laço do coletor: chama cada fonte no seu intervalo, recebe registros de threads (toques do celular) por canal,
//! grava uma vez por minuto e, a cada hora, consolida e reescreve os tópicos `tel-*.md`.

use crate::agregador::Agregador;
use crate::banco::Banco;
use crate::coleta::{agora_s, Fonte, Registro};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

pub fn rodar(mut fontes: Vec<Box<dyn Fonte>>, canal: Option<Receiver<Registro>>, parar: impl Fn() -> bool) {
    let caminho = crate::pasta_dados().join("tel.db");
    let mut banco = match Banco::abrir(&caminho) {
        Ok(b) => b,
        Err(e) => {
            crate::registrar(&format!("não abriu o banco {}: {e}", caminho.display()));
            return;
        }
    };
    crate::registrar(&format!("coletor iniciado com {} fonte(s)", fontes.len()));
    let mut ag = Agregador::default();
    let mut proximas: Vec<Instant> = fontes.iter().map(|_| Instant::now()).collect();
    let mut minuto_atual = agora_s() / 60;
    let mut hora_atual = agora_s() / 3600;
    // 1º resumo 2 min depois de ligar (o ciclo de 2 h do Univo leva os tópicos ao celular sem esperar a hora virar)
    let mut primeiro_resumo = Some(Instant::now() + Duration::from_secs(120));
    let mut buf = Vec::with_capacity(256);
    let mut erros_seguidos = vec![0u32; fontes.len()];
    while !parar() {
        let agora = Instant::now();
        for (i, f) in fontes.iter_mut().enumerate() {
            if agora < proximas[i] {
                continue;
            }
            buf.clear();
            match f.coletar(&mut buf) {
                Ok(()) => erros_seguidos[i] = 0,
                Err(e) => {
                    erros_seguidos[i] += 1;
                    // não encher o log: 1ª falha, depois 1 a cada 60 (ex.: celular fora do cabo)
                    if erros_seguidos[i] == 1 || erros_seguidos[i] % 60 == 0 {
                        crate::registrar(&format!("{}: {e} ({}x)", f.nome(), erros_seguidos[i]));
                    }
                }
            }
            let ts = agora_s();
            for r in buf.drain(..) {
                ag.receber(r, ts);
            }
            // fonte que falha seguido espera mais (até 10x o intervalo), sem desistir
            let fator = erros_seguidos[i].clamp(1, 10);
            proximas[i] = agora + f.intervalo() * fator;
        }
        if let Some(rx) = &canal {
            while let Ok(r) = rx.try_recv() {
                ag.receber(r, agora_s());
            }
        }
        let s = agora_s();
        if s / 60 != minuto_atual {
            if !ag.vazio() {
                if let Err(e) = ag.gravar(&mut banco, minuto_atual * 60) {
                    crate::registrar(&format!("gravar: {e}"));
                }
            }
            minuto_atual = s / 60;
        }
        if primeiro_resumo.is_some_and(|t| Instant::now() >= t) {
            primeiro_resumo = None;
            if let Err(e) = crate::resumo::escrever(&banco, &crate::pasta_topicos(), s) {
                crate::registrar(&format!("resumo: {e}"));
            }
        }
        if s / 3600 != hora_atual {
            hora_atual = s / 3600;
            if let Err(e) = banco.manutencao(s) {
                crate::registrar(&format!("manutenção: {e}"));
            }
            if let Err(e) = crate::resumo::escrever(&banco, &crate::pasta_topicos(), s) {
                crate::registrar(&format!("resumo: {e}"));
            }
        }
        let espera = proximas.iter().min().map(|p| p.saturating_duration_since(Instant::now())).unwrap_or(Duration::from_secs(1));
        std::thread::sleep(espera.clamp(Duration::from_millis(200), Duration::from_secs(1)));
    }
    let _ = ag.gravar(&mut banco, minuto_atual * 60);
    crate::registrar("coletor parado");
}
