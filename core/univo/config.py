"""Configuracao do univo-core: pastas, plataforma e provedores (a chave nunca fica aqui, so onde ela mora)."""
import json
import os
import pathlib

RAIZ = pathlib.Path(__file__).resolve().parent.parent
TERMUX = "com.termux" in os.environ.get("PREFIX", "")
CONFIG = pathlib.Path(os.environ.get("UNIVO_CONFIG", pathlib.Path.home() / ".config/univo-core/config.json"))
DADOS = pathlib.Path(os.environ.get("UNIVO_DADOS", pathlib.Path.home() / ".local/share/univo-core"))

if TERMUX:  # A12: OmniRoute do PC pelo repasse 20128 (o comando ia liga), chave do kit em ~/.qwen/.env
    PROVEDORES = [
        {"nome": "codigo", "base_url": "http://127.0.0.1:20128/v1", "modelo": "codigo",
         "env_arquivo": "~/.qwen/.env", "chave_var": "OMNIROUTE_API_KEY"},
        {"nome": "rapido", "base_url": "http://127.0.0.1:20128/v1", "modelo": "rapido",
         "env_arquivo": "~/.qwen/.env", "chave_var": "OMNIROUTE_API_KEY"},
        {"nome": "auditoria", "base_url": "http://127.0.0.1:20128/v1", "modelo": "auditoria",
         "env_arquivo": "~/.qwen/.env", "chave_var": "OMNIROUTE_API_KEY"},
    ]
else:  # PC: OmniRoute local; reserva sem internet = llama.cpp (ia-offline servidor)
    PROVEDORES = [
        {"nome": "codigo", "base_url": "http://127.0.0.1:20128/v1", "modelo": "codigo",
         "env_arquivo": "~/.hermes/.env", "chave_var": "OMNIROUTE_KEY_HERMES"},
        {"nome": "rapido", "base_url": "http://127.0.0.1:20128/v1", "modelo": "rapido",
         "env_arquivo": "~/.hermes/.env", "chave_var": "OMNIROUTE_KEY_HERMES"},
        {"nome": "auditoria", "base_url": "http://127.0.0.1:20128/v1", "modelo": "auditoria",
         "env_arquivo": "~/.hermes/.env", "chave_var": "OMNIROUTE_KEY_HERMES"},
        {"nome": "offline", "base_url": "http://127.0.0.1:8081/v1", "modelo": "qwen-coder-7b"},
    ]

def _url_ponte_do_celular():
    """No A12 a ponte do PC tem o endereco que o kit gravou no settings.json do Qwen (Tailscale); sem ele, o repasse local."""
    try:
        d = json.loads((pathlib.Path.home() / ".qwen/settings.json").read_text(encoding="utf-8"))
        return d["mcpServers"]["ponte-pc"]["httpUrl"]
    except (OSError, ValueError, KeyError, TypeError):
        return "http://127.0.0.1:20130/mcp"


# v0.2 (06/12/2026): conectores MCP. Ponte do PC = projeto, kit, caixa e celular; Exa = busca na web gratis, sem chave.
EXA = {"url": "https://mcp.exa.ai/mcp", "confiavel": False, "timeout": 20}
if TERMUX:
    MCP = {"ponte": {"url": _url_ponte_do_celular(), "env_arquivo": "~/.qwen/.env", "token_var": "PONTE_PC_TOKEN", "timeout": 20},
           "exa": EXA}
else:
    MCP = {"ponte": {"url": "http://127.0.0.1:20130/mcp", "token_arquivo": "~/.ponte-pc/token", "timeout": 20}, "exa": EXA}

PADRAO = {"provedores": PROVEDORES, "mcp": MCP, "isolar": True, "passos_max": 30, "timeout_modelo": 300, "timeout_comando": 120,
          "saida_max": 6000}


def _mesclar(cfg, usuario):
    """O config do usuario MUDA o padrao sem congelar: provedor/conector novo do padrao continua aparecendo.
    provedores: por "nome" (o do usuario vence; os dele que nao existem no padrao entram no fim); mcp: por chave."""
    for chave, valor in usuario.items():
        if chave.startswith("_"):
            continue
        if chave == "provedores" and isinstance(valor, list):
            meus = {p.get("nome"): p for p in valor if isinstance(p, dict)}
            base = [dict(p, **meus.pop(p["nome"])) if p["nome"] in meus else p for p in cfg["provedores"]]
            cfg["provedores"] = base + list(meus.values())
        elif chave == "mcp" and isinstance(valor, dict):
            cfg["mcp"] = {**cfg["mcp"], **{k: ({**cfg["mcp"].get(k, {}), **v} if isinstance(v, dict) else v)
                                          for k, v in valor.items()}}
        else:
            cfg[chave] = valor
    return cfg


def carregar():
    """Padrao + o que o usuario mudou em ~/.config/univo-core/config.json (criado vazio no 1o uso; nunca leva chave)."""
    cfg = json.loads(json.dumps(PADRAO))
    if CONFIG.is_file():
        try:
            cfg = _mesclar(cfg, json.loads(CONFIG.read_text(encoding="utf-8")))
        except (OSError, ValueError):
            pass
    else:
        try:
            CONFIG.parent.mkdir(parents=True, exist_ok=True)
            CONFIG.write_text(json.dumps({"_comentario": "So o que voce quer MUDAR do padrao (ex.: passos_max, isolar, "
                                          "um provedor pelo nome). Chave nunca aqui."}, indent=2, ensure_ascii=False),
                              encoding="utf-8")
        except OSError:
            pass
    return cfg


def ler_chave(prov):
    """Le a chave do provedor na hora (variavel de ambiente ou arquivo .env); nunca imprime nem grava."""
    var = prov.get("chave_var")
    if not var:
        return ""
    if os.environ.get(var):
        return os.environ[var]
    arq = pathlib.Path(os.path.expanduser(prov.get("env_arquivo", "")))
    try:
        for linha in arq.read_text(encoding="utf-8").splitlines():
            if linha.strip().startswith(var + "="):
                return linha.split("=", 1)[1].strip().strip('"').strip("'")
    except OSError:
        pass
    return ""
