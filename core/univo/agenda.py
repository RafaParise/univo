"""Agenda do univo-core (06/12/2026): tarefas que a IA faz sozinha em hora marcada, no lugar do `hermes cron`.

  univo agenda criar NOME QUANDO "PEDIDO" [-m combo] [--pode-agir]
  univo agenda listar | ver NOME | apagar NOME | pausar NOME | retomar NOME
  univo agenda rodar [NOME]      roda as que venceram (ou so NOME, agora); e o que o relogio chama a cada 5 min
  univo agenda ligar | desligar  relogio do sistema (PC: timer do systemd do usuario; Termux: termux-job-scheduler)

QUANDO: "30m", "2h", "1d" (intervalo) ou "07:30" (todo dia nessa hora, hora local).
Travas (sem ninguem olhando): tudo o que a politica manda PERGUNTAR e recusado; por padrao a tarefa so LE
(--pode-agir libera executar comandos e escrever arquivos pela politica; o que pede pergunta segue recusado). Uma tarefa atrasada roda UMA vez
(sem rajada). Cada resultado vira um arquivo em DADOS/agenda/NOME/ e um aviso na area de notificacoes.
"""
import datetime
import pathlib
import fcntl
import json
import os
import re
import shutil
import subprocess
import sys

from . import config, mcp, modelo, nucleo

ARQ = config.DADOS / "agenda.json"
PASTA = config.DADOS / "agenda"
NOME_OK = re.compile(r"^[a-z0-9][a-z0-9-]{0,39}$")


def _ler():
    try:
        return json.loads(ARQ.read_text(encoding="utf-8"))
    except (FileNotFoundError, ValueError):
        return {}


def _gravar(tarefas):
    ARQ.parent.mkdir(parents=True, exist_ok=True)
    tmp = ARQ.with_suffix(".tmp")
    tmp.write_text(json.dumps(tarefas, ensure_ascii=False, indent=1), encoding="utf-8")
    os.replace(tmp, ARQ)


def entender_quando(quando):
    """'30m' / '2h' / '1d' -> ('intervalo', minutos); '07:30' -> ('diario', '07:30'). Erro = ValueError."""
    q = quando.strip().lower()
    m = re.fullmatch(r"(\d+)\s*(m|min|h|d)", q)
    if m:
        n = int(m.group(1)) * {"m": 1, "min": 1, "h": 60, "d": 1440}[m.group(2)]
        if n < 5:
            raise ValueError("intervalo minimo: 5m")
        return "intervalo", n
    m = re.fullmatch(r"([01]?\d|2[0-3]):([0-5]\d)", q)
    if m:
        return "diario", f"{int(m.group(1)):02d}:{m.group(2)}"
    raise ValueError(f"QUANDO invalido: {quando!r} (use 30m, 2h, 1d ou 07:30)")


def venceu(t, agora):
    """A tarefa deve rodar agora? Atrasada roda uma vez so (a marca 'ultima' passa a ser agora)."""
    if t.get("pausada"):
        return False
    ultima = datetime.datetime.fromisoformat(t["ultima"]) if t.get("ultima") else None
    tipo, valor = entender_quando(t["quando"])
    if tipo == "intervalo":
        return ultima is None or (agora - ultima) >= datetime.timedelta(minutes=valor)
    h, mi = map(int, valor.split(":"))
    alvo = agora.replace(hour=h, minute=mi, second=0, microsecond=0)
    if agora < alvo:
        alvo -= datetime.timedelta(days=1)
    criada = datetime.datetime.fromisoformat(t["criada"])
    return alvo >= criada and (ultima is None or ultima < alvo)


def criar(nome, quando, pedido, combo=None, pode_agir=False):
    if not NOME_OK.match(nome):
        raise ValueError("NOME: minusculas, numeros e hifen (ate 40)")
    entender_quando(quando)
    if not pedido.strip():
        raise ValueError("falta o PEDIDO")
    tarefas = _ler()
    tarefas[nome] = {"quando": quando, "pedido": pedido, "combo": combo, "pode_agir": bool(pode_agir),
                     "criada": datetime.datetime.now().isoformat(timespec="seconds"), "ultima": None,
                     "resultado": None, "pausada": False}
    _gravar(tarefas)
    return tarefas[nome]


def _recusa(texto):  # sem ninguem olhando: o que pediria pergunta vira recusa
    return False


def _avisar(titulo, texto):
    for cmd in (["notify-send", "-a", "univo-core", titulo, texto],
                ["termux-notification", "--title", titulo, "--content", texto]):
        if shutil.which(cmd[0]):
            subprocess.run(cmd, check=False, timeout=20, capture_output=True)
            return


def executar(nome, t, cfg=None, sessao_cls=None):
    """Roda UMA tarefa e devolve (ok, caminho do resultado). Nunca levanta (o relogio segue com as outras)."""
    cfg = cfg or config.carregar()
    agora = datetime.datetime.now()
    pasta = PASTA / nome
    pasta.mkdir(parents=True, exist_ok=True)
    saida = pasta / f"{agora:%Y%m%d-%H%M}.md"
    sessao_cls = sessao_cls or nucleo.Sessao
    try:
        conectores = mcp.Conectores(cfg)
    except Exception:  # noqa: BLE001 - sem conectores a tarefa ainda roda
        conectores = None
    try:
        s = sessao_cls(cfg, _recusa, preferido=t.get("combo"), conectores=conectores,
                       somente_leitura=not t.get("pode_agir"),
                       arquivo=config.DADOS / "sessoes" / f"{agora:%Y%m%d-%H%M%S}-agenda-{nome}.jsonl")
        resposta, ok = s.perguntar(
            "[Tarefa agendada, ninguem esta olhando: o que precisar de confirmacao NAO se faz; diga o que ficou "
            "pendente.]\n" + t["pedido"]), True
    except modelo.SemModelo as e:
        resposta, ok = f"FALHOU: {e}", False
    except Exception as e:  # noqa: BLE001
        resposta, ok = f"FALHOU: {type(e).__name__}: {e}", False
    saida.write_text(f"# {nome} - {agora:%d/%m/%Y %H:%M}\n\nPedido: {t['pedido']}\n\n{resposta}\n", encoding="utf-8")
    _avisar(f"Univo: {nome}" + ("" if ok else " (falhou)"), resposta.strip()[:200])
    return ok, saida


def rodar(so=None, cfg=None, sessao_cls=None, agora=None):
    """Roda as tarefas vencidas (ou so `so`, ja). Trava de arquivo: dois relogios ao mesmo tempo nao duplicam."""
    ARQ.parent.mkdir(parents=True, exist_ok=True)
    with open(ARQ.parent / "agenda.trava", "w") as trava:
        try:
            fcntl.flock(trava, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return []
        feitas = []
        for nome, t in sorted(_ler().items()):
            hora = agora or datetime.datetime.now()
            if so and nome != so:
                continue
            if not so and not venceu(t, hora):
                continue
            ok, saida = executar(nome, t, cfg, sessao_cls)
            tarefas = _ler()  # relida: a tarefa pode ter sido mudada enquanto rodava
            if nome in tarefas:
                tarefas[nome].update(ultima=hora.isoformat(timespec="seconds"), resultado=("ok" if ok else "falhou"))
                _gravar(tarefas)
            feitas.append((nome, ok, saida))
        return feitas


UNIDADE = "univo-agenda"


def ligar():
    univo = shutil.which("univo") or str(config.RAIZ / "bin" / "univo")
    if "com.termux" in os.environ.get("PREFIX", ""):
        if not shutil.which("termux-job-scheduler"):
            return "falta o Termux:API (pkg install termux-api e o app Termux:API)"
        script = config.DADOS / "agenda-relogio.sh"
        script.write_text(f"#!/data/data/com.termux/files/usr/bin/sh\nexec {univo} agenda rodar\n")
        script.chmod(0o700)
        r = subprocess.run(["termux-job-scheduler", "--job-id", "7391", "--period-ms", "900000", "--persisted", "true",
                            "--script", str(script)], capture_output=True, text=True, timeout=30)
        return (r.stdout + r.stderr).strip() or "relogio ligado (a cada 15 min; o Android pode atrasar)"
    pasta = pathlib.Path.home() / ".config/systemd/user"
    pasta.mkdir(parents=True, exist_ok=True)
    (pasta / f"{UNIDADE}.service").write_text(
        f"[Unit]\nDescription=univo-core: tarefas agendadas\n\n[Service]\nType=oneshot\nExecStart={univo} agenda rodar\n"
        "Nice=10\nTimeoutStartSec=1800\n")
    (pasta / f"{UNIDADE}.timer").write_text(
        "[Unit]\nDescription=univo-core: relogio da agenda (5 min)\n\n[Timer]\nOnBootSec=3min\nOnUnitActiveSec=5min\n"
        "Persistent=true\n\n[Install]\nWantedBy=timers.target\n")
    subprocess.run(["systemctl", "--user", "daemon-reload"], check=False)
    r = subprocess.run(["systemctl", "--user", "enable", "--now", f"{UNIDADE}.timer"], capture_output=True, text=True)
    return "relogio ligado (systemctl --user status univo-agenda.timer)" if r.returncode == 0 else r.stderr.strip()


def desligar():
    if "com.termux" in os.environ.get("PREFIX", ""):
        r = subprocess.run(["termux-job-scheduler", "--cancel", "--job-id", "7391"], capture_output=True, text=True)
        return (r.stdout + r.stderr).strip() or "relogio desligado"
    subprocess.run(["systemctl", "--user", "disable", "--now", f"{UNIDADE}.timer"], check=False, capture_output=True)
    return "relogio desligado (as tarefas continuam guardadas; univo agenda ligar volta)"


def comando(args, mostrar=print):
    """`univo agenda ...` -> codigo de saida."""
    sub = args[0] if args else "listar"
    tarefas = _ler()
    if sub == "criar":
        combo, pode = None, False
        resto = []
        it = iter(args[1:])
        for x in it:
            if x in ("-m", "--modelo"):
                combo = next(it, None)
            elif x == "--pode-agir":
                pode = True
            else:
                resto.append(x)
        if len(resto) < 3:
            mostrar('uso: univo agenda criar NOME QUANDO "PEDIDO" [-m combo] [--pode-agir]')
            return 2
        try:
            criar(resto[0], resto[1], " ".join(resto[2:]), combo, pode)
        except ValueError as e:
            mostrar(f"univo agenda: {e}")
            return 2
        mostrar(f"criada: {resto[0]} ({resto[1]})" + ("" if _relogio_ligado() else "  -> falta: univo agenda ligar"))
        return 0
    if sub == "listar":
        if not tarefas:
            mostrar("nenhuma tarefa (univo agenda criar NOME QUANDO \"PEDIDO\")")
        for n, t in sorted(tarefas.items()):
            mostrar(f"{n:20} {t['quando']:6} {'PAUSADA ' if t.get('pausada') else ''}ultima: {t.get('ultima') or '-'} "
                    f"({t.get('resultado') or '-'})  {t['pedido'][:60]}")
        mostrar("relogio: " + ("ligado" if _relogio_ligado() else "DESLIGADO (univo agenda ligar)"))
        return 0
    nome = args[1] if len(args) > 1 else None
    if sub in ("ver", "apagar", "pausar", "retomar") and nome not in tarefas:
        mostrar(f"univo agenda: tarefa desconhecida: {nome}")
        return 2
    if sub == "ver":
        ult = sorted((PASTA / nome).glob("*.md"))
        mostrar(json.dumps(tarefas[nome], ensure_ascii=False, indent=1))
        if ult:
            mostrar(ult[-1].read_text(encoding="utf-8")[:3000])
        return 0
    if sub in ("pausar", "retomar"):
        tarefas[nome]["pausada"] = sub == "pausar"
        _gravar(tarefas)
        mostrar(f"{nome}: {'pausada' if sub == 'pausar' else 'ativa'}")
        return 0
    if sub == "apagar":
        del tarefas[nome]
        _gravar(tarefas)
        mostrar(f"apagada: {nome} (resultados antigos ficam em {PASTA / nome})")
        return 0
    if sub == "rodar":
        if nome and nome not in tarefas:
            mostrar(f"univo agenda: tarefa desconhecida: {nome}")
            return 2
        feitas = rodar(nome)
        for n, ok, saida in feitas:
            mostrar(f"{'OK' if ok else 'FALHOU'} {n} -> {saida}")
        return 0 if all(ok for _, ok, _ in feitas) else 1
    if sub == "ligar":
        mostrar(ligar())
        return 0
    if sub == "desligar":
        mostrar(desligar())
        return 0
    mostrar(__doc__.split("\n\n")[0])
    return 2


def _relogio_ligado():
    if "com.termux" in os.environ.get("PREFIX", ""):
        return (config.DADOS / "agenda-relogio.sh").exists()
    r = subprocess.run(["systemctl", "--user", "is-enabled", f"{UNIDADE}.timer"], capture_output=True, text=True,
                       check=False) if shutil.which("systemctl") else None
    return bool(r and r.stdout.strip() == "enabled")


if __name__ == "__main__":
    sys.exit(comando(sys.argv[1:]))
