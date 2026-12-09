#!/usr/bin/env python3
"""servidor.py - modo servidor do PC e do celular, juntos (pedido do Rafael, 02/12/2026). Roda no PC a cada minuto (timer).

  python3 bin/servidor.py status       o que decidiria agora e por que (so le)
  python3 bin/servidor.py ciclo        decide e age: grava o AVAL no celular e pausa/volta os timers pesados do PC
  python3 bin/servidor.py jogo ligar|desligar|status   modo jogo pedido (Univo, 02/12): conta como PC pesado
  python3 bin/servidor.py instalar     cria o timer de usuario univo-servidor (a cada 60 s)   | remover: desfaz

Regras: servidor do celular LIGADO quando o celular responde ao PC (casa: cabo, DMZ, Wi-Fi; ou dados moveis pela Tailscale com o
PC ligado) e ninguem esta jogando, no ARENA, no OBS ou gravando (PC ou celular). O PC so grava o aval; quem liga e desliga e o
modulo univo-sistema do celular, que DESLIGA sozinho se o aval envelhecer (PC desligado = servidor do celular desligado).
Com o PC em uso pesado, os timers de servico pesado do PC (servidor.json) pausam e voltam depois. Nada aqui apaga dado.
"""
import json
import os
import pathlib
import re
import subprocess
import sys
import time

RAIZ = pathlib.Path(__file__).resolve().parent.parent
CONF = json.loads((RAIZ / "servidor.json").read_text(encoding="utf-8"))
ADB_REMOTO = pathlib.Path(os.environ.get("PROJETOS_DIR", pathlib.Path.home() / "Projetos")) / "Android Embeeded" / "scripts" / "adb-remoto.py"
ESTADO = pathlib.Path.home() / ".local" / "state" / "univo-servidor"
AVAL_CEL = "/data/local/tmp/univo-servidor.aval"


def roda(cmd, limite=30):
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, errors="replace", timeout=limite)
        return r.returncode, r.stdout
    except (OSError, subprocess.TimeoutExpired):
        return 99, ""


def processos(raiz="/proc"):
    """(nome, linha de comando) de cada processo; so para casar com a lista de pesados (nada e guardado)."""
    out = []
    for d in pathlib.Path(raiz).iterdir():
        if not d.name.isdigit():
            continue
        try:
            nome = (d / "comm").read_text().strip()
            linha = (d / "cmdline").read_bytes().replace(b"\0", b" ").decode("utf-8", "replace")
        except OSError:
            continue
        out.append((nome, linha))
    return out


def pc_pesado(procs):
    for nome, linha in procs:
        if nome.lower() in CONF["pc_pesados"]:
            return nome
        for rx in CONF["pc_pesados_linha"]:
            if re.search(rx, linha) and "servidor.py" not in linha:
                return rx
    return None


def frente_celular(texto):
    m = re.search(r"(?:mResumedActivity|topResumedActivity)[^\n]*? ([A-Za-z0-9_.]+)/", texto)
    return m.group(1) if m else None


def decide(via, frente, pesado_pc):
    if not via:
        return False, "celular sem conexao com o PC"
    if via == "tailscale":  # 05/12/2026 (Rafael): servidor so na MESMA rede do PC (Wi-Fi, cabo, DMZ); fora dela, desliga
        return False, "celular fora da rede do PC (so pela Tailscale)"
    if pesado_pc:
        return False, f"PC em uso pesado ({pesado_pc})"
    if frente in CONF["cel_pesados"]:
        return False, f"celular em uso pesado ({frente})"
    return True, f"celular pela via {via}"


def via_celular():
    if not ADB_REMOTO.exists():
        return None
    cod, out = roda([sys.executable, str(ADB_REMOTO), "garantir", "--manter-viva"], 60)
    via = out.strip().splitlines()[0].replace("-nova", "") if cod == 0 and out.strip() else None
    return via


def timers(pausar):
    feito = []
    for t in CONF["pc_timers_pausar"]:
        cod, _ = roda(["systemctl", "--user", "is-active", "-q", t])
        ativo = cod == 0
        if pausar and ativo:
            roda(["systemctl", "--user", "stop", t]); feito.append(f"pausado {t}")
        elif not pausar and not ativo and (ESTADO / f"pausado-{t}").exists():
            roda(["systemctl", "--user", "start", t]); feito.append(f"voltou {t}")
        marca = ESTADO / f"pausado-{t}"
        if pausar and ativo:
            marca.touch()
        elif not pausar:
            marca.unlink(missing_ok=True)
    return feito


def modo_jogo():
    return (ESTADO / "modo-jogo").exists()


def jogo(acao):
    ESTADO.mkdir(parents=True, exist_ok=True)
    marca = ESTADO / "modo-jogo"
    if acao == "ligar":
        marca.write_text(str(int(time.time())))
        print("Modo jogo LIGADO no PC: telemetria, antivirus e backups pausados; servidor do celular desligado (ate 1 min).")
        return ciclo(True)
    if acao == "desligar":
        marca.unlink(missing_ok=True)
        print("Modo jogo DESLIGADO no PC: os timers voltam no proximo ciclo (ate 1 min).")
        return ciclo(True)
    print("Modo jogo no PC: " + ("LIGADO" if modo_jogo() else "desligado"))
    return 0


def ciclo(agir):
    ESTADO.mkdir(parents=True, exist_ok=True)
    pesado_pc = "modo jogo pedido" if modo_jogo() else pc_pesado(processos())
    via = via_celular()
    frente = None
    if via:
        _, txt = roda(["adb", "shell", "dumpsys activity activities | grep -m2 -E 'mResumedActivity|topResumedActivity'"], 20)
        frente = frente_celular(txt)
    ativo, motivo = decide(via, frente, pesado_pc)
    linha = f"{time.strftime('%Y-%m-%d %H:%M:%S')} servidor {'LIGADO' if ativo else 'PAUSADO'}: {motivo}"
    if agir:
        if via:
            roda(["adb", "shell", f"echo 'ts={int(time.time())} ativo={int(ativo)}' > {AVAL_CEL}"], 20)
        for f in timers(bool(pesado_pc)):
            linha += f" | {f}"
        ant = (ESTADO / "ultimo").read_text() if (ESTADO / "ultimo").exists() else ""
        if ant.split(": ")[0][20:] != linha.split(": ")[0][20:] or "|" in linha:
            with open(ESTADO / "registro.log", "a", encoding="utf-8") as f:
                f.write(linha + "\n")
        (ESTADO / "ultimo").write_text(linha)
    print(linha)
    return 0


UNIDADE = """[Unit]
Description=univo-servidor: decide o modo servidor do PC e do celular (bin/servidor.py ciclo)
[Service]
Type=oneshot
Nice=15
ExecStart=/usr/bin/python3 -B "{script}" ciclo
"""
TIMER = """[Unit]
Description=univo-servidor a cada minuto
[Timer]
OnBootSec=2min
OnUnitActiveSec=60s
[Install]
WantedBy=timers.target
"""


def instalar(remover=False):
    d = pathlib.Path.home() / ".config" / "systemd" / "user"
    if remover:
        roda(["systemctl", "--user", "disable", "--now", "univo-servidor.timer"])
        for n in ("univo-servidor.service", "univo-servidor.timer"):
            (d / n).unlink(missing_ok=True)
        print("timer removido (os timers pausados voltam no proximo uso normal: systemctl --user start <timer>)")
        return 0
    d.mkdir(parents=True, exist_ok=True)
    (d / "univo-servidor.service").write_text(UNIDADE.format(script=pathlib.Path(__file__).resolve()), encoding="utf-8")
    (d / "univo-servidor.timer").write_text(TIMER, encoding="utf-8")
    roda(["systemctl", "--user", "daemon-reload"]); roda(["systemctl", "--user", "enable", "--now", "univo-servidor.timer"])
    print("timer univo-servidor ligado (a cada 60 s)")
    return 0


if __name__ == "__main__":
    a = sys.argv[1:]
    if a == ["status"]:
        sys.exit(ciclo(False))
    if a == ["ciclo"]:
        sys.exit(ciclo(True))
    if len(a) == 2 and a[0] == "jogo" and a[1] in ("ligar", "desligar", "status"):
        sys.exit(jogo(a[1]))
    if a in (["instalar"], ["remover"]):
        sys.exit(instalar(a == ["remover"]))
    print(__doc__)
    sys.exit(2)
