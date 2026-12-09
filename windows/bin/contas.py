#!/usr/bin/env python3
"""contas - a prestacao de contas das IAs do Rafael ao Claude Code (13/11/2026).

Toda resposta gerada pelo univo-windows (Hermes), pelo univo-android (Qwen do celular) e pelo OpenCode
(GLM gratis, no PC e no celular) entra num diario local. Nada e dado por aceito sem o Claude Code revisar: ele da o
veredito, escreve a licao e o boletim mostra, com numeros, se cada IA esta melhorando.

  python contas.py coletar [--celular]       traz as respostas novas (Hermes e OpenCode do PC; --celular: Qwen e
                                             OpenCode do A12, pelo termux.ps1 da casa-mae)
  python contas.py resumo [--coletar]        uma linha para o inicio da sessao do Claude Code (o gancho usa esta)
  python contas.py pendentes [-n 20] [--agente hermes|qwen|opencode|univo]   o que falta revisar, agrupado por conversa
  python contas.py ver SESSAO                a conversa inteira (pedido e respostas) de uma sessao do diario
  python contas.py revisar SESSAO ok|erro|parcial [--nota 0-10] [--licao "ERRO: ... | CERTO: ..."] [--para hermes,qwen]
                                             veredito da conversa inteira; a licao vai ao banco, ao arquivo de licoes
                                             de cada agente (que chega a memoria deles) e a busca de licoes
  python contas.py licoes [TEXTO] [-n 10]    busca nas licoes (as IAs consultam antes de agir: `memoria buscar` le o
                                             arquivo de licoes; este comando le o banco direto)
  python contas.py boletim [--semanas 4]     por IA e por semana: respostas, revisadas, % certas, nota media, licoes
  python contas.py arquivar-antigas DIAS     marca como "antes do diario" o que veio antes de DIAS dias (so na 1a carga)

Banco: %LOCALAPPDATA%\\univo-windows\\contas\\contas.db (fora de git: guarda texto das conversas).
Nada aqui apaga conversa de ninguem: so le os bancos e arquivos das IAs (somente leitura).
"""
import argparse
import datetime
import json
import os
import pathlib
import re
import sqlite3
import subprocess
import sys
import time

AQUI = pathlib.Path(__file__).resolve().parent
PROJETO = AQUI.parent
LOCAL = pathlib.Path(os.environ.get("LOCALAPPDATA", str(pathlib.Path.home())))
BASE = pathlib.Path(os.environ.get("CONTAS_DIR") or (LOCAL / "univo-windows" / "contas"))
BANCO = BASE / "contas.db"
HERMES_DB = pathlib.Path(os.environ.get("CONTAS_HERMES_DB") or (LOCAL / "hermes" / "state.db"))
OPENCODE_DB = pathlib.Path(os.environ.get("CONTAS_OPENCODE_DB") or
                           (pathlib.Path.home() / ".local" / "share" / "opencode" / "opencode.db"))
CASA = pathlib.Path(os.environ.get("UNIVO_CASA_MAE", r"C:\Android Embeeded"))
LICOES = {
    "hermes": PROJETO / "memoria" / "LICOES-UNIVO-WINDOWS.md",
    "qwen": CASA / "memoria" / "LICOES-UNIVO.md",
    # 06/12/2026: o univo-core (a IA propria do Rafael) le estas licoes no saber dele (univo saber importar)
    "univo": CASA / "memoria" / "LICOES-UNIVO.md",
}
AGENTES = ("hermes", "qwen", "opencode", "univo")
UNIVO_SESSOES = pathlib.Path(os.environ.get("CONTAS_UNIVO_SESSOES") or
                             (pathlib.Path.home() / ".local" / "share" / "univo-core" / "sessoes"))
LIMITE_PEDIDO, LIMITE_RESPOSTA = 2000, 12000
SEM_JANELA = getattr(subprocess, "CREATE_NO_WINDOW", 0)   # a tarefa agendada nao pisca janela
SEGREDO = re.compile(r"(gh[pousr]_[A-Za-z0-9]{20,}|sk-[A-Za-z0-9]{20,}|AIza[0-9A-Za-z_-]{30,}|nvapi-[A-Za-z0-9_-]{20,}|"
                     r"Bearer\s+[A-Za-z0-9._-]{20,})")

ESQUEMA = """
CREATE TABLE IF NOT EXISTS respostas (
    id INTEGER PRIMARY KEY,
    agente TEXT NOT NULL,              -- hermes | qwen | opencode
    origem TEXT NOT NULL,              -- pc | celular
    sessao TEXT NOT NULL,              -- agente:origem:id da conversa
    chave TEXT NOT NULL UNIQUE,        -- id da mensagem na fonte (nao entra duas vezes)
    quando REAL NOT NULL,
    modelo TEXT DEFAULT '',
    pedido TEXT DEFAULT '',
    resposta TEXT NOT NULL,
    ferramentas INTEGER DEFAULT 0,
    estado TEXT NOT NULL DEFAULT 'pendente',   -- pendente | revisada | antes-do-diario
    veredito TEXT DEFAULT '',          -- ok | erro | parcial
    nota INTEGER,
    revisada_em REAL,
    licao_id INTEGER
);
CREATE INDEX IF NOT EXISTS ix_resp_sessao ON respostas(sessao);
CREATE INDEX IF NOT EXISTS ix_resp_estado ON respostas(estado, agente);
CREATE TABLE IF NOT EXISTS licoes (
    id INTEGER PRIMARY KEY,
    quando REAL NOT NULL,
    agentes TEXT NOT NULL,
    texto TEXT NOT NULL,
    sessao TEXT DEFAULT ''
);
CREATE VIRTUAL TABLE IF NOT EXISTS licoes_busca USING fts5(texto, agentes, content='licoes', content_rowid='id',
    tokenize='unicode61 remove_diacritics 2');
CREATE TABLE IF NOT EXISTS marcas (fonte TEXT PRIMARY KEY, valor TEXT);
"""


def abrir():
    BASE.mkdir(parents=True, exist_ok=True)
    banco = sqlite3.connect(BANCO, timeout=10)
    banco.executescript(ESQUEMA)
    return banco


def limpo(texto, limite):
    """Texto guardado sem segredo (chave e token viram [SEGREDO]) e com tamanho limitado."""
    texto = SEGREDO.sub("[SEGREDO]", texto or "").strip()
    return texto if len(texto) <= limite else texto[:limite] + " [...cortado]"


def marca(banco, fonte, valor=None):
    if valor is None:
        linha = banco.execute("SELECT valor FROM marcas WHERE fonte=?", (fonte,)).fetchone()
        return linha[0] if linha else ""
    banco.execute("INSERT OR REPLACE INTO marcas VALUES (?, ?)", (fonte, str(valor)))


def ferramenta_em_texto(nome, argumentos):
    """O que a IA EXECUTOU tambem presta contas: '[executou run_shell_command] {"command": "cel ..."}'."""
    if not isinstance(argumentos, str):
        argumentos = json.dumps(argumentos, ensure_ascii=False)
    return "[executou %s] %s" % (nome, argumentos[:600])


def guardar(banco, agente, origem, sessao, chave, quando, modelo, pedido, resposta, ferramentas=0):
    if not (resposta or "").strip():
        return 0
    cur = banco.execute(
        "INSERT OR IGNORE INTO respostas (agente, origem, sessao, chave, quando, modelo, pedido, resposta, ferramentas)"
        " VALUES (?,?,?,?,?,?,?,?,?)",
        (agente, origem, "%s:%s:%s" % (agente, origem, sessao), chave, quando, modelo or "",
         limpo(pedido, LIMITE_PEDIDO), limpo(resposta, LIMITE_RESPOSTA), ferramentas))
    return cur.rowcount


# ---------------------------------------------------------------- coleta: Hermes (state.db, somente leitura)
def coletar_hermes(banco):
    if not HERMES_DB.exists():
        return 0
    fonte = sqlite3.connect("file:%s?mode=ro" % HERMES_DB.as_posix(), uri=True, timeout=10)
    ultimo = int(marca(banco, "hermes") or 0)
    modelos = dict(fonte.execute("SELECT id, COALESCE(model,'') FROM sessions"))
    novos, pedido_de = 0, {}
    # o pedido de cada resposta e a ultima mensagem do usuario da mesma sessao (pega tambem as anteriores a marca)
    for sid, conteudo in fonte.execute(
            "SELECT session_id, content FROM messages WHERE role='user' AND id<=? ORDER BY id", (ultimo,)):
        pedido_de[sid] = conteudo or ""
    maior = ultimo
    for mid, sid, papel, conteudo, chamadas, quando in fonte.execute(
            "SELECT id, session_id, role, content, tool_calls, timestamp FROM messages WHERE id>? ORDER BY id",
            (ultimo,)):
        maior = max(maior, mid)
        if papel == "user":
            pedido_de[sid] = conteudo or ""
        elif papel == "assistant":
            lista = []
            if chamadas and chamadas.startswith("["):
                try:
                    lista = json.loads(chamadas)
                except ValueError:
                    lista = []
            feitas = [ferramenta_em_texto((c.get("function") or {}).get("name", "?"),
                                          (c.get("function") or {}).get("arguments", "")) for c in lista
                      if isinstance(c, dict)]
            texto = "\n".join([conteudo or ""] + feitas).strip()
            novos += guardar(banco, "hermes", "pc", sid, "hermes:%d" % mid, quando, modelos.get(sid, ""),
                             pedido_de.get(sid, ""), texto, len(feitas))
    marca(banco, "hermes", maior)
    fonte.close()
    return novos


# ---------------------------------------------------------------- coleta: OpenCode (opencode.db, somente leitura)
def _texto_das_partes(partes):
    textos, ferramentas = [], 0
    for dados in partes:
        try:
            p = json.loads(dados)
        except ValueError:
            continue
        if p.get("type") == "text" and not p.get("synthetic"):
            textos.append(p.get("text", ""))
        elif p.get("type") == "tool":
            ferramentas += 1
            textos.append(ferramenta_em_texto(p.get("tool", "?"), (p.get("state") or {}).get("input", {})))
    return "\n".join(t for t in textos if t).strip(), ferramentas


def coletar_opencode_banco(banco, caminho, origem):
    if not caminho.exists():
        return 0
    fonte = sqlite3.connect("file:%s?mode=ro" % caminho.as_posix(), uri=True, timeout=10)
    ultimo = float(marca(banco, "opencode:" + origem) or 0)
    maior, novos, pedido_de = ultimo, 0, {}
    linhas = fonte.execute("SELECT id, session_id, time_created, data FROM message ORDER BY time_created").fetchall()
    for mid, sid, criado, dados in linhas:
        try:
            m = json.loads(dados)
        except ValueError:
            continue
        partes = [r[0] for r in fonte.execute("SELECT data FROM part WHERE message_id=? ORDER BY time_created", (mid,))]
        texto, ferramentas = _texto_das_partes(partes)
        if m.get("role") == "user":
            pedido_de[sid] = texto
            continue
        if criado <= ultimo:
            continue
        maior = max(maior, criado)
        modelo = "%s/%s" % (m.get("providerID", ""), m.get("modelID", "")) if m.get("modelID") else ""
        novos += guardar(banco, "opencode", origem, sid, "opencode:%s:%s" % (origem, mid), criado / 1000.0, modelo,
                         pedido_de.get(sid, ""), texto, ferramentas)
    marca(banco, "opencode:" + origem, maior)
    fonte.close()
    return novos


# ---------------------------------------------------------------- coleta: Qwen do celular (JSONL das conversas)
def ler_jsonl_qwen(banco, linhas, nome_sessao):
    """Cada linha do chats/*.jsonl do Qwen Code: type user/assistant, message.parts[].text, uuid, timestamp, model."""
    novos, pedido = 0, ""
    for linha in linhas:
        try:
            d = json.loads(linha)
        except ValueError:
            continue
        msg = d.get("message") or {}
        partes = [p for p in msg.get("parts", []) if isinstance(p, dict) and not p.get("thought")]
        textos = [p.get("text", "") for p in partes if "text" in p]
        feitas = [ferramenta_em_texto(p["functionCall"].get("name", "?"), p["functionCall"].get("args", {}))
                  for p in partes if isinstance(p.get("functionCall"), dict)]
        chamadas = len(feitas)
        texto = "\n".join([t for t in textos if t] + feitas).strip()
        if d.get("type") == "user":
            if texto:
                pedido = texto
        elif d.get("type") == "assistant":
            quando = d.get("timestamp", "")
            try:
                segundos = datetime.datetime.fromisoformat(quando.replace("Z", "+00:00")).timestamp()
            except ValueError:
                segundos = time.time()
            novos += guardar(banco, "qwen", "celular", d.get("sessionId") or nome_sessao,
                             "qwen:%s" % d.get("uuid", "%s:%s" % (nome_sessao, quando)), segundos, d.get("model", ""),
                             pedido, texto, chamadas)
    return novos


def coletar_celular(banco):
    """Pelo termux.ps1 da casa-mae: as conversas do Qwen mudadas desde a ultima coleta, num tar pela saida do ssh."""
    termux = CASA / "scripts" / "termux.ps1"
    if not termux.exists():
        print("  celular: sem o termux.ps1 em %s" % termux)
        return 0
    desde = marca(banco, "qwen-celular") or "1970-01-01 00:00:00"
    comando = ("cd ~/.qwen/projects 2>/dev/null && find . -name '*.jsonl' -path '*chats*' -newermt '%s' "
               "-print0 | tar --null -cf - -T - 2>/dev/null | base64 -w0" % desde)
    agora = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M:%S")
    try:
        r = subprocess.run(["pwsh", "-NoProfile", "-File", str(termux), "-Comando", comando],
                           stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=300, creationflags=SEM_JANELA)
    except (OSError, subprocess.TimeoutExpired) as erro:
        print("  celular: nao deu para falar com o A12 (%s)" % erro)
        return 0
    if r.returncode != 0:
        print("  celular: termux.ps1 saiu com %d (cabo/rede? veja a casa-mae)" % r.returncode)
        return 0
    import base64
    import io
    import tarfile
    bruto = "".join(l for l in r.stdout.splitlines() if re.fullmatch(r"[A-Za-z0-9+/=]+", l.strip()))
    if not bruto:
        marca(banco, "qwen-celular", agora)
        return 0
    novos = 0
    with tarfile.open(fileobj=io.BytesIO(base64.b64decode(bruto))) as tar:
        for membro in tar.getmembers():
            if membro.isfile():
                conteudo = tar.extractfile(membro).read().decode("utf-8", errors="replace").splitlines()
                novos += ler_jsonl_qwen(banco, conteudo, pathlib.PurePosixPath(membro.name).stem)
    marca(banco, "qwen-celular", agora)
    return novos


# ---------------------------------------------------------------- coleta: univo-core (sessoes .jsonl, PC e celular)
def ler_sessao_univo(banco, linhas, nome, origem):
    """Uma sessao do univo-core: cada resposta final vira uma linha com o pedido; o que ele EXECUTOU entra junto."""
    try:
        base = datetime.datetime.strptime(nome[:15], "%Y%m%d-%H%M%S").timestamp()
    except ValueError:
        base = time.time()
    novos, pedido, feitos = 0, "", []
    for i, linha in enumerate(linhas):
        try:
            m = json.loads(linha)
        except ValueError:
            continue
        papel = m.get("role")
        if papel == "user":
            pedido, feitos = str(m.get("content") or ""), []
        elif papel == "assistant":
            for ch in m.get("tool_calls") or []:
                fn = ch.get("function") or {}
                feitos.append(ferramenta_em_texto(fn.get("name", "?"), fn.get("arguments", "")))
            if not m.get("tool_calls"):
                resposta = "\n".join(feitos + [str(m.get("content") or "")])
                novos += guardar(banco, "univo", origem, nome, "univo:%s:%s:%d" % (origem, nome, i), base + i,
                                 "univo-core", pedido, resposta, len(feitos))
                feitos = []
    return novos


def coletar_univo_pc(banco):
    if not UNIVO_SESSOES.is_dir():
        return 0
    desde = float(marca(banco, "univo-pc") or 0)
    novos, agora = 0, time.time()
    for arq in sorted(UNIVO_SESSOES.glob("*.jsonl")):
        if arq.stat().st_mtime >= desde:
            novos += ler_sessao_univo(banco, arq.read_text(encoding="utf-8", errors="replace").splitlines(), arq.stem, "pc")
    marca(banco, "univo-pc", agora)
    return novos


def coletar_univo_celular(banco):
    """Pelo ssh do Termux (mesmo caminho do Qwen): as sessoes do univo-core mudadas desde a ultima coleta."""
    termux = CASA / "scripts" / "termux.ps1"
    if not termux.exists():
        return 0
    desde = marca(banco, "univo-celular") or "1970-01-01 00:00:00"
    comando = ("cd ~/.local/share/univo-core/sessoes 2>/dev/null && find . -name '*.jsonl' -newermt '%s' "
               "-print0 | tar --null -cf - -T - 2>/dev/null | base64 -w0" % desde)
    agora = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M:%S")
    try:
        r = subprocess.run(["pwsh", "-NoProfile", "-File", str(termux), "-Comando", comando],
                           stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=300, creationflags=SEM_JANELA)
    except (OSError, subprocess.TimeoutExpired):
        return 0
    if r.returncode != 0:
        return 0
    import base64
    import io
    import tarfile
    bruto = "".join(l for l in r.stdout.splitlines() if re.fullmatch(r"[A-Za-z0-9+/=]+", l.strip()))
    novos = 0
    if bruto:
        with tarfile.open(fileobj=io.BytesIO(base64.b64decode(bruto))) as tar:
            for membro in tar.getmembers():
                if membro.isfile():
                    linhas = tar.extractfile(membro).read().decode("utf-8", errors="replace").splitlines()
                    novos += ler_sessao_univo(banco, linhas, pathlib.PurePosixPath(membro.name).stem, "celular")
    marca(banco, "univo-celular", agora)
    return novos


def coletar(banco, celular=False):
    total = {"hermes": coletar_hermes(banco), "opencode-pc": coletar_opencode_banco(banco, OPENCODE_DB, "pc"),
             "univo-pc": coletar_univo_pc(banco)}
    if celular:
        total["qwen-celular"] = coletar_celular(banco)
        total["univo-celular"] = coletar_univo_celular(banco)
    banco.commit()
    return total


# ---------------------------------------------------------------- revisao, licoes e boletim
def pendentes(banco, n=20, agente=None):
    filtro, args = "estado='pendente'", []
    if agente:
        filtro += " AND agente=?"
        args.append(agente)
    return banco.execute(
        "SELECT sessao, agente, COUNT(*), MIN(quando), MAX(quando), MAX(modelo), "
        "(SELECT pedido FROM respostas r2 WHERE r2.sessao=r.sessao AND r2.pedido<>'' ORDER BY quando LIMIT 1) "
        "FROM respostas r WHERE %s GROUP BY sessao ORDER BY MAX(quando) DESC LIMIT ?" % filtro,
        args + [n]).fetchall()


def revisar(banco, sessao, veredito, nota=None, licao="", para=None):
    if veredito not in ("ok", "erro", "parcial"):
        raise SystemExit("veredito: ok, erro ou parcial")
    if not banco.execute("SELECT 1 FROM respostas WHERE sessao=?", (sessao,)).fetchone():
        raise SystemExit("sessao nao encontrada no diario: %s" % sessao)
    licao_id = None
    if licao:
        if SEGREDO.search(licao):
            raise SystemExit("a licao tem cara de segredo (chave/token): reescreva sem ele")
        agente = sessao.split(":", 1)[0]
        alvos = para or (["hermes", "qwen"] if agente == "opencode" else [agente])
        cur = banco.execute("INSERT INTO licoes (quando, agentes, texto, sessao) VALUES (?,?,?,?)",
                            (time.time(), ",".join(alvos), licao.strip(), sessao))
        licao_id = cur.lastrowid
        banco.execute("INSERT INTO licoes_busca (rowid, texto, agentes) VALUES (?,?,?)",
                      (licao_id, licao.strip(), ",".join(alvos)))
        for alvo in alvos:
            arquivo = LICOES.get(alvo)
            if arquivo and arquivo.parent.exists():
                with open(arquivo, "a", encoding="utf-8") as f:
                    f.write("\n- %s (Claude, diario #%d): %s\n" % (datetime.date.today().strftime("%d/%m/%Y"),
                                                                   licao_id, licao.strip()))
    banco.execute("UPDATE respostas SET estado='revisada', veredito=?, nota=?, revisada_em=?, licao_id=? "
                  "WHERE sessao=? AND estado='pendente'", (veredito, nota, time.time(), licao_id, sessao))
    banco.commit()
    return licao_id


def buscar_licoes(banco, texto="", n=10):
    if texto:
        termos = " OR ".join('"%s"' % t.replace('"', "") for t in texto.split() if t.strip())
        return banco.execute("SELECT l.id, l.agentes, l.texto FROM licoes_busca b JOIN licoes l ON l.id=b.rowid "
                             "WHERE licoes_busca MATCH ? ORDER BY rank LIMIT ?", (termos, n)).fetchall()
    return banco.execute("SELECT id, agentes, texto FROM licoes ORDER BY id DESC LIMIT ?", (n,)).fetchall()


def boletim(banco, semanas=4):
    inicio = time.time() - semanas * 7 * 86400
    return banco.execute(
        # por CONVERSA (a unidade que o Claude avalia): uma conversa longa nao pesa como dezenas
        "SELECT agente, semana, COUNT(*), SUM(revisada), SUM(veredito='ok'), SUM(veredito='erro'), "
        "ROUND(AVG(nota), 1), SUM(licao IS NOT NULL) FROM ("
        " SELECT agente, sessao, strftime('%Y-%W', MAX(quando), 'unixepoch', 'localtime') AS semana,"
        " MIN(estado='revisada') AS revisada, MAX(veredito) AS veredito, MAX(nota) AS nota, MAX(licao_id) AS licao"
        " FROM respostas WHERE quando>=? AND estado<>'antes-do-diario' GROUP BY agente, sessao) "
        "GROUP BY agente, semana ORDER BY agente, semana", (inicio,)).fetchall()


def _comando(sub_comando):
    """Como chamar este script no sistema em uso (30/11/2026: o caminho C:\\ fixo nao existia no Linux)."""
    python = "python" if os.name == "nt" else "python3"
    return "%s \"%s\" %s" % (python, pathlib.Path(__file__).resolve(), sub_comando)


CAIXA_CELULAR = pathlib.Path(os.environ.get("CAIXA_CELULAR") or
                             (r"C:\Projetos\qwen-celular" if os.name == "nt" else pathlib.Path.home() / "Projetos" / "qwen-celular"))


def entregas_sem_revisao(base=None):
    """08/12/2026 (PEDIDOS-07-12 P6, "instrucoes para o Claude"): o que o Univo do celular mandou pela `caixa` (pedidos
    PEDIDO-* e entregas) e ainda nao tem `retorno/<nome>-revisao.md`. So os NOMES, nada e aberto."""
    base = pathlib.Path(base or CAIXA_CELULAR)
    saida, retorno = base / "saida", base / "retorno"
    if not saida.is_dir():
        return []
    return sorted(a.name for a in saida.glob("*.md") if not (retorno / (a.stem + "-revisao.md")).exists())


def resumo(banco):
    linhas = dict(banco.execute("SELECT agente, COUNT(DISTINCT sessao) FROM respostas WHERE estado='pendente' "
                                "GROUP BY agente").fetchall())
    total = sum(linhas.values())
    pend = entregas_sem_revisao()
    caixa = ""
    if pend:
        pedidos = sum(1 for n in pend if "PEDIDO" in n.upper())
        caixa = (" Caixa do celular: %d entrega(s) sem revisao (%d PEDIDO para o Claude) em %s/saida; revisar e gravar "
                 "retorno/<nome>-revisao.md (memoria/PROTOCOLO-IAS.md)." % (len(pend), pedidos, CAIXA_CELULAR))
    if not total:
        return "Univo: nenhuma conversa das IAs esperando revisao do Claude." + caixa
    partes = ", ".join("%s %d" % (a, linhas[a]) for a in AGENTES if linhas.get(a))
    return ("Univo: %d conversa(s) das IAs esperando a revisao do Claude Code (%s). Revise com a skill "
            "Univo: `%s`." % (total, partes, _comando("pendentes"))) + caixa


# ---------------------------------------------------------------- telemetria do Ordoc (app do professor)
# O Ordoc grava eventos JA HIGIENIZADOS (sem dado de aluno: so nome do evento, ok/erro, tempo e erro mascarado) em
# %APPDATA%/com.ordoc.app/dados/telemetria/eventos-AAAA-MM.jsonl. O Univo so LE: aprende o que falha e quanto
# demora, e o Claude Code revisa. Nada daqui vai para IA online sem passar pela revisao.
_DADOS_APPS = (os.environ.get("APPDATA") if os.name == "nt" else
               os.environ.get("XDG_DATA_HOME") or str(pathlib.Path.home() / ".local" / "share"))
ORDOC_TEL = pathlib.Path(os.environ.get("ORDOC_TELEMETRIA") or
                         (pathlib.Path(_DADOS_APPS or str(pathlib.Path.home())) / "com.ordoc.app" / "dados" / "telemetria"))


def telemetria_ordoc(dias=7):
    corte = (time.time() - dias * 86400) * 1000
    por = {}
    total = erros = 0
    for arq in sorted(ORDOC_TEL.glob("eventos-*.jsonl"))[-2:]:
        for linha in arq.read_text(encoding="utf-8", errors="replace").splitlines():
            try:
                ev = json.loads(linha)
            except ValueError:
                continue
            if ev.get("ms", 0) < corte:
                continue
            e = por.setdefault(ev.get("evento", "?"), {"vezes": 0, "erros": 0, "ultimo_erro": ""})
            e["vezes"] += 1
            total += 1
            if not ev.get("ok", True):
                e["erros"] += 1
                erros += 1
                e["ultimo_erro"] = limpo(ev.get("detalhe", ""), 200)
    return {"dias": dias, "total": total, "erros": erros, "por_evento": por}


def linha_ordoc():
    t = telemetria_ordoc()
    if not t["erros"]:
        return ""
    ruins = sorted((v["erros"], k) for k, v in t["por_evento"].items() if v["erros"])[::-1][:3]
    return ("Ordoc: %d erro(s) em %d evento(s) nos ultimos 7 dias (%s). Veja: `%s`." % (
                t["erros"], t["total"], ", ".join("%s %d" % (k, n) for n, k in ruins), _comando("ordoc")))


def linha_telemetria():
    """Uma linha com os numeros reais das ultimas 24 h (univo-telemetria, pedido do Rafael de 29/11/2026: a telemetria
    tambem chega ao Claude Code no inicio de cada sessao). So leitura do tel.db; sem banco, nada."""
    db = pathlib.Path(os.environ.get("LOCALAPPDATA", "")) / "univo-telemetria" / "tel.db"
    if not db.is_file():
        return ""
    try:
        con = sqlite3.connect("file:%s?mode=ro" % db.as_posix(), uri=True, timeout=2)
        desde = int(time.time()) - 86400
        def m(disp, chave, f="AVG(media)"):
            r = con.execute("SELECT %s FROM minuto WHERE disp=? AND chave=? AND ts>=?" % f, (disp, chave, desde)).fetchone()
            return r[0] if r and r[0] is not None else None
        partes = []
        cpu, ram = m("pc", "cpu.total_pct"), m("pc", "ram.disponivel_mb", "MIN(minimo)")
        if cpu is not None:
            partes.append("PC CPU %.0f%% (RAM livre min %.0f MB)" % (cpu, ram or 0))
        bt = m("a12", "bateria.temp_c", "MAX(maximo)")
        if bt is not None:
            partes.append("A12 bateria max %.1f C" % bt)
        fc = m("fgt", "cpu.total_pct")
        if fc is not None:
            partes.append("FortiGate CPU %.0f%%, DMZ ligada %.0f%% do tempo" % (fc, 100 * (m("fgt", "if.dmz.link") or 0)))
        scripts = con.execute("SELECT COUNT(*) FROM evento WHERE disp='pc' AND tipo='script_fim' AND ts>=?", (desde,)).fetchone()[0]
        custo = m("pc", "tel.ram_mb")
        con.close()
        if not partes:
            return ""
        linha = ("Telemetria 24 h: %s; %d script(s) medidos; coletor %.0f MB. Detalhe: topicos tel-pc/tel-a12/tel-fgt.md "
                 "na memoria do univo-windows (topicos) ou `univo-tel status`." % ("; ".join(partes), scripts, custo or 0))
        return linha + alertas_telemetria(db.parent)
    except sqlite3.Error:
        return ""


def alertas_telemetria(pasta):
    """06/12/2026 (telemetria maxima): os alertas das ultimas 24 h (`univo-tel alertas`: interna quase cheia, bateria
    quase zerada, calor, frases que o Univo nao entendeu, gerente do cartao...) entram na mesma linha do inicio da sessao."""
    exe = pathlib.Path(pasta) / "bin" / ("univo-tel.exe" if os.name == "nt" else "univo-tel")
    if not exe.is_file():
        return ""
    try:
        r = subprocess.run([str(exe), "alertas"], capture_output=True, text=True, timeout=10)
    except (OSError, subprocess.SubprocessError):
        return ""
    texto = " | ".join(l.strip() for l in (r.stdout or "").splitlines() if l.strip())
    return ("\nTelemetria, alertas 24 h: " + texto[:900]) if texto else ""


def principal(argv=None):
    # 24/11: o console do Windows (cp1252) quebrava o `ver` com seta ou emoji na resposta das IAs
    for fluxo in (sys.stdout, sys.stderr):
        try:
            fluxo.reconfigure(encoding="utf-8", errors="replace")
        except (AttributeError, ValueError):
            pass
    ap = argparse.ArgumentParser(description="prestacao de contas das IAs ao Claude Code")
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("coletar"); c.add_argument("--celular", action="store_true")
    r = sub.add_parser("resumo"); r.add_argument("--coletar", action="store_true")
    p = sub.add_parser("pendentes"); p.add_argument("-n", type=int, default=20); p.add_argument("--agente")
    v = sub.add_parser("ver"); v.add_argument("sessao")
    rv = sub.add_parser("revisar"); rv.add_argument("sessao"); rv.add_argument("veredito")
    rv.add_argument("--nota", type=int); rv.add_argument("--licao", default=""); rv.add_argument("--para")
    li = sub.add_parser("licoes"); li.add_argument("texto", nargs="?", default=""); li.add_argument("-n", type=int, default=10)
    b = sub.add_parser("boletim"); b.add_argument("--semanas", type=int, default=4)
    aa = sub.add_parser("arquivar-antigas"); aa.add_argument("dias", type=float)
    o = sub.add_parser("ordoc"); o.add_argument("--dias", type=int, default=7)
    sub.add_parser("ciclo")       # a tarefa agendada: conversas do celular para o diario e aulas do Claude para o celular
    a = ap.parse_args(argv)
    banco = abrir()
    if a.cmd == "ciclo":
        registro = BASE / "ciclo.log"
        with open(registro, "a", encoding="utf-8") as log:
            import contextlib
            with contextlib.redirect_stdout(log):
                print("--- %s" % time.strftime("%d/%m/%Y %H:%M"))
                try:
                    print("diario:", coletar(banco, celular=True))
                    # 29/11/2026, pedido do Rafael: "o que atualiza no PC atualiza no Android sempre". O indice e os
                    # mapas dos projetos (que a ponte leva ao celular como pc-projeto-*) se refazem a cada ciclo.
                    try:
                        import projetos
                        projetos.indexar(saida=lambda *_: None)
                        print("projetos: indice e mapas refeitos")
                    except Exception as erro:  # noqa: BLE001  (o ciclo segue; o indice refaz no proximo)
                        print("projetos: indexar falhou (%s)" % erro)
                    import aulas
                    aulas.exportar(aulas.abrir(), celular=True)
                except Exception as erro:  # noqa: BLE001  (celular fora de alcance: tenta de novo na proxima)
                    print("parou: %s" % erro)
        return 0
    if a.cmd == "coletar":
        print("novas respostas no diario:", coletar(banco, a.celular))
    elif a.cmd == "resumo":
        if a.coletar:
            try:
                coletar(banco)
            except sqlite3.Error as erro:            # banco da IA ocupado: o resumo sai assim mesmo
                print("(coleta adiada: %s)" % erro)
        print(resumo(banco))
        extra = linha_ordoc()
        if extra:
            print(extra)
        tel = linha_telemetria()
        if tel:
            print(tel)
    elif a.cmd == "ordoc":
        t = telemetria_ordoc(a.dias)
        print("Ordoc, ultimos %d dias: %d evento(s), %d erro(s)" % (t["dias"], t["total"], t["erros"]))
        for nome, v in sorted(t["por_evento"].items()):
            print("  %-34s %4d vez(es) %3d erro(s)  %s" % (nome, v["vezes"], v["erros"], v["ultimo_erro"]))
    elif a.cmd == "pendentes":
        for sessao, agente, quantas, ini, fim, modelo, pedido in pendentes(banco, a.n, a.agente):
            print("%s  %s  %d resposta(s)  %s  %s\n    pedido: %s" % (
                time.strftime("%d/%m %H:%M", time.localtime(fim)), sessao, quantas, agente, modelo or "-",
                (pedido or "-").replace("\n", " ")[:160]))
    elif a.cmd == "ver":
        for quando, pedido, resposta, ferramentas, estado in banco.execute(
                "SELECT quando, pedido, resposta, ferramentas, estado FROM respostas WHERE sessao=? ORDER BY quando",
                (a.sessao,)):
            print("--- %s (%s, %d ferramenta(s))\n> %s\n%s" % (time.strftime("%d/%m %H:%M:%S", time.localtime(quando)),
                                                              estado, ferramentas, pedido[:300], resposta))
    elif a.cmd == "revisar":
        nota = a.nota if a.nota is None or 0 <= a.nota <= 10 else None
        lid = revisar(banco, a.sessao, a.veredito, nota, a.licao, a.para.split(",") if a.para else None)
        print("revisada%s." % (" (licao #%d gravada)" % lid if lid else ""))
    elif a.cmd == "licoes":
        for lid, agentes, texto in buscar_licoes(banco, a.texto, a.n):
            print("#%d [%s] %s" % (lid, agentes, texto))
    elif a.cmd == "boletim":
        print("%-9s %-8s %8s %9s %6s %5s %5s %7s" % ("ia", "semana", "conversas", "revisadas", "certas", "erros",
                                                   "nota", "licoes"))
        for agente, semana, n, rev, ok, erro, nota, lic in boletim(banco, a.semanas):
            certas = "%d%%" % round(100 * ok / rev) if rev else "-"
            print("%-9s %-8s %8d %9d %6s %5d %5s %7d" % (agente, semana, n, rev or 0, certas, erro or 0,
                                                       nota if nota is not None else "-", lic or 0))
    elif a.cmd == "arquivar-antigas":
        corte = time.time() - a.dias * 86400
        n = banco.execute("UPDATE respostas SET estado='antes-do-diario' WHERE estado='pendente' AND quando<?",
                          (corte,)).rowcount
        banco.commit()
        print("%d resposta(s) de antes do diario marcadas (nao entram no boletim)." % n)
    return 0


if __name__ == "__main__":
    sys.exit(principal())
