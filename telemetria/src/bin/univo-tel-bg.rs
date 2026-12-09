//! O coletor de fundo: subsistema "windows" = NENHUMA janela abre (pedido do Rafael: totalmente invisível).
//! Roda pela tarefa agendada no logon do usuário (sem administrador). Só uma cópia por vez (trava em arquivo).
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::fs::OpenOptions;
use std::io::Write;

const SERIAL_A12: &str = "SERIAL0001";

fn main() {
    let trava = univo_tel::pasta_dados().join("coletor.pid");
    // cópia já rodando (pid vivo)? sai calado
    if let Ok(t) = std::fs::read_to_string(&trava) {
        if let Ok(pid) = t.trim().parse::<u32>() {
            // sysinfo 0.40: System::new() devolve Result
            if let Ok(mut s) = sysinfo::System::new() {
                s.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[sysinfo::Pid::from_u32(pid)]), true);
                let viva = s.process(sysinfo::Pid::from_u32(pid)).map(|p| p.name().to_string_lossy().contains("univo-tel-bg"));
                if pid != std::process::id() && viva == Some(true) {
                    return;
                }
            }
        }
    }
    if let Ok(mut f) = OpenOptions::new().create(true).write(true).truncate(true).open(&trava) {
        let _ = write!(f, "{}", std::process::id());
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let mut fontes = univo_tel::pc::fontes();
    fontes.extend(univo_tel::pc_dispositivos::fontes());
    fontes.push(Box::new(univo_tel::fortigate::FortiGate::default()));
    fontes.extend(univo_tel::android::fontes(SERIAL_A12, Some(tx)));
    let parar_arq = univo_tel::pasta_dados().join("PARAR");
    univo_tel::motor::rodar(fontes, Some(rx), move || parar_arq.exists());
    let _ = std::fs::remove_file(&trava);
}
