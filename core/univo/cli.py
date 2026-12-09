"""univo — a IA independente do Rafael (univo-core). Mesmo comando no PC e no Termux.

  univo                         conversa (Ctrl+D ou "sair" encerra)
  univo -p "pedido"             uma pergunta e sai (o que precisar de permissao e recusado)
  univo -m offline              comeca por outro provedor (codigo, rapido, offline...)
  univo --retomar [ARQUIVO]     continua a ultima sessao (ou a indicada; chat-12 = conversa 12 do Univo Chat)
  univo -i "pedido"             conversa que ja comeca com o pedido (o ia do celular usa)
  univo saber importar|construir|buscar "texto"
  univo status | univo sessoes
  univo agenda criar|listar|ver|rodar|pausar|apagar|ligar   tarefas em hora marcada (no lugar do hermes cron)
  univo chat [--sem-abrir]      Univo Chat do PC: pagina local 127.0.0.1:20150 (mesmas sessoes e travas; web.py)
  univo avaliar [-m provedor]   bateria de 8 tarefas reais com conferencia (boletim em memoria/AVALIACOES.md)
"""
import argparse
import json
import pathlib
import sys
import urllib.request

import shutil

from . import config, mcp, modelo, nucleo, saber

AZUL, CINZA, FIM = "\033[38;2;0;120;212m", "\033[90m", "\033[0m"


def _cor(txt, cor):
    return f"{cor}{txt}{FIM}" if sys.stdout.isatty() else txt


TECLADO = None      # terminal.Teclado da conversa interativa (fila de mensagens)
INDICADOR = None    # terminal.Indicador ("univo trabalhando...")


def _pergunta_terminal(texto):
    if TECLADO is not None:
        return TECLADO.perguntar(texto, INDICADOR)
    if not sys.stdin.isatty():
        return False
    try:
        r = input(_cor(f"\n[PERGUNTA] {texto}\n  Autoriza? (s/N) ", AZUL))
    except EOFError:
        return False
    return r.strip().lower() in ("s", "sim", "y")


def _mostrar(tipo, nome, args, prov):
    curto = json.dumps(args, ensure_ascii=False)
    if INDICADOR is not None:
        INDICADOR.saiu_texto("\n")
    print(_cor(f"  > {nome} {curto[:160]}  ({prov})", CINZA), file=sys.stderr)


def status(cfg):
    print(f"univo-core | {'Termux (A12)' if config.TERMUX else 'PC Linux'} | config {config.CONFIG}")
    print(f"saber: {len(list(saber.PASTA.glob('*.md')))} documentos em {saber.PASTA}; indice {saber.BANCO}"
          f" ({'ok' if saber.BANCO.is_file() else 'ainda nao construido'})")
    for p in cfg["provedores"]:
        try:
            req = urllib.request.Request(p["base_url"].rstrip("/") + "/models")
            chave = config.ler_chave(p)
            if chave:
                req.add_header("Authorization", "Bearer " + chave)
            urllib.request.urlopen(req, timeout=4).read(200)
            est = "no ar"
        except Exception as e:  # noqa: BLE001 - so status
            est = f"fora ({type(e).__name__})"
        print(f"  provedor {p['nome']:8} {p['base_url']:32} chave: {'sim' if config.ler_chave(p) else 'nao'}  {est}")
    con = mcp.Conectores(cfg)
    for nome, s in con.servidores.items():
        print(f"  MCP {nome:8} {len(s.ferramentas)} ferramentas  {s.srv['url']}")
    for nome, erro in con.erros.items():
        print(f"  MCP {nome:8} fora ({erro})")
    iso = "bubblewrap (chaves e cofre escondidos)" if (cfg.get("isolar", True) and shutil.which("bwrap") and not config.TERMUX) \
        else "sem isolamento (Termux: so a politica)"
    print(f"  comandos: {iso}")


def achar_sessao(nome):
    """--retomar: 'ultima', um caminho ou so o nome da sessao (ex.: chat-12, a conversa do Univo Chat; 08/12/2026)."""
    pasta = config.DADOS / "sessoes"
    if nome == "ultima":
        sess = sorted(pasta.glob("*.jsonl"))
        return sess[-1] if sess else None
    if pathlib.Path(nome).is_file() or "/" in nome:
        return nome
    return pasta / (nome if nome.endswith(".jsonl") else nome + ".jsonl")


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if argv[:1] == ["agenda"]:  # opcoes proprias (-m, --pode-agir): fora do argparse geral
        from . import agenda
        return agenda.comando(argv[1:])
    if argv[:1] == ["chat"]:  # 09/12/2026: Univo Chat do PC (pagina local; web.py)
        from . import web
        return web.comando(argv[1:])
    ap = argparse.ArgumentParser(prog="univo", description="univo-core: a IA independente do Rafael")
    ap.add_argument("-p", "--pedido")
    ap.add_argument("-m", "--modelo")
    ap.add_argument("--retomar", nargs="?", const="ultima")
    ap.add_argument("--sem-mcp", action="store_true", help="nao liga os conectores (ponte, busca na web)")
    ap.add_argument("-i", "--inicial", help="abre a conversa ja com este pedido (como o -i do Qwen Code)")
    ap.add_argument("acao", nargs="*")
    a = ap.parse_args(argv)
    cfg = config.carregar()

    if a.acao[:1] == ["status"]:
        return status(cfg) or 0
    if a.acao[:1] == ["avaliar"]:
        from . import avaliar
        print(f"univo avaliar: 8 tarefas reais (provedor {a.modelo or 'padrao'})...")
        res = avaliar.rodar(a.modelo, a.sem_mcp)
        ok, arq = avaliar.boletim(res, a.modelo)
        print(f"resultado: {ok}/{len(res)}  (boletim em {arq})")
        return 0 if ok == len(res) else 1
    if a.acao[:1] == ["sessoes"]:
        for f in sorted((config.DADOS / "sessoes").glob("*.jsonl"))[-15:]:
            print(f.name)
        return 0
    if a.acao[:1] == ["saber"]:
        sub = a.acao[1] if len(a.acao) > 1 else "buscar"
        if sub == "importar":
            feitos, pulados = saber.importar()
            print(f"importados {len(feitos)}; pulados: {', '.join(pulados) or 'nenhum'}")
            print(f"indice: {saber.construir()} trechos")
        elif sub == "construir":
            print(f"indice: {saber.construir()} trechos")
        else:
            for t, s, tr in saber.buscar(" ".join(a.acao[2:]) or "univo", n=6):
                print(_cor(f"[{t} > {s}]", AZUL) + "\n" + tr + "\n")
        return 0

    arquivo = None
    if a.retomar:
        arquivo = achar_sessao(a.retomar)
    conectores = None if a.sem_mcp else mcp.Conectores(cfg)
    if a.pedido:
        s = nucleo.Sessao(cfg, _pergunta_terminal, _mostrar, a.modelo, arquivo, conectores=conectores)
        try:
            print(s.perguntar(a.pedido))
        except modelo.SemModelo as e:
            print(f"univo: {e}", file=sys.stderr)
            return 1
        return 0

    global TECLADO, INDICADOR
    interativo = sys.stdin.isatty() and sys.stdout.isatty()
    if interativo:
        from . import terminal
        TECLADO = terminal.Teclado()
        INDICADOR = terminal.Indicador(trava=TECLADO.trava)
        import atexit
        atexit.register(TECLADO.restaurar)  # o eco do terminal sempre volta, mesmo saindo no meio do trabalho

    def _escreve(t):
        if INDICADOR is not None:
            INDICADOR.saiu_texto(t)
        sys.stdout.write(t)
        sys.stdout.flush()
    escrever = _escreve if sys.stdout.isatty() else None
    s = nucleo.Sessao(cfg, _pergunta_terminal, _mostrar, a.modelo, arquivo, conectores=conectores, escrever=escrever)
    mcps = ", ".join(conectores.servidores) if conectores and conectores.servidores else "nenhum"
    print(_cor("UNIVO-CORE", AZUL) + _cor(f"  (sair = Ctrl+D)  conectores: {mcps}  sessao: " + s.arquivo.name, CINZA))
    pendente = a.inicial
    while True:
        try:
            if pendente:
                texto, pendente = pendente, None
                print(_cor("\nvoce> ", AZUL) + texto)
            elif TECLADO is not None:
                if TECLADO.pendentes():
                    texto = TECLADO.proxima()   # o que foi digitado durante o trabalho, junto e na ordem
                    if texto is None:
                        raise EOFError
                    print(_cor("\nvoce (da fila)> ", AZUL) + texto.replace("\n", "\n  "))
                else:
                    sys.stdout.write(_cor("\nvoce> ", AZUL))
                    sys.stdout.flush()
                    texto = TECLADO.proxima()
                    if texto is None:
                        raise EOFError
                texto = texto.strip()
            else:
                texto = input(_cor("\nvoce> ", AZUL)).strip()
        except (EOFError, KeyboardInterrupt):
            print()
            return 0
        if texto.lower() in ("sair", "exit", "quit"):
            return 0
        if not texto:
            continue
        try:
            print()
            if TECLADO is not None:
                TECLADO.trabalhando()
                INDICADOR.comecar()
            final = s.perguntar(texto)
            if INDICADOR is not None:
                INDICADOR.parar()
            print() if escrever else print(final)  # com streaming o texto ja apareceu enquanto era escrito
        except modelo.SemModelo as e:
            print(_cor(f"univo: {e}", CINZA))
        except KeyboardInterrupt:
            print(_cor("\n(interrompido)", CINZA))
        finally:
            if TECLADO is not None:
                INDICADOR.parar()
                TECLADO.livre()
