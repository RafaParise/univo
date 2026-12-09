#!/usr/bin/env python3
"""aulas - o Claude Code ensina o Univo com o proprio trabalho (pedido do Rafael, 13/11/2026).

Cada sessao do Claude Code, em qualquer projeto e em qualquer conta (os registros moram em ~/.claude/projects, divididos
pelo claude-conta), vira aula: o pedido do Rafael, o que o Claude explicou, cada comando (com a descricao), cada codigo
escrito ou editado e a resposta final. As aulas vao para o banco local das IAs e para a memoria do univo-windows
(PC) e do univo-android (celular, no cartao SD), onde o `memoria buscar` acha sem internet: diante de um pedido
parecido, o Univo segue os passos que o Claude ja usou.

  python aulas.py importar                  le os registros novos do Claude Code (incremental; a 1a vez leva minutos)
  python aulas.py exportar [--celular]      grava um topico claude-<projeto> por projeto na memoria do PC (e do celular)
  python aulas.py buscar TEXTO [-n 8]       procura nas aulas (pedido, explicacao, comando, codigo)
  python aulas.py status                    quantas aulas por projeto e a ultima

Banco: o mesmo do diario (contas.db). O que NUNCA entra: a saida dos comandos (pode ter dado pessoal), e-mail, CPF,
senha, chave e token (viram [OCULTO]), e qualquer trecho que cite planilha de notas de aluno (MAPAO).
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
sys.path.insert(0, str(AQUI))
import contas  # noqa: E402  (mesmo banco e mesmas pastas do diario)

REGISTROS = pathlib.Path(os.environ.get("AULAS_REGISTROS") or (pathlib.Path.home() / ".claude" / "projects"))
MEMORIA_PC = pathlib.Path(os.environ.get("MEMORIA_DIR") or (contas.LOCAL / "univo-windows" / "memoria")) / "topicos"
MEMORIA_CELULAR = "/storage/1A2B-3C4D/Android/data/com.termux/files/matrix-memoria/topicos"
LIMITE_TEXTO, LIMITE_CODIGO = 3000, 2500

OCULTAR = [
    re.compile(r"(?i)\b(senha|password|passwd|token|api[_-]?key|secret|bearer)\b\s*[:=]\s*\S{6,}"),
    # "Senha do Omniroute: xxx" (30/11/2026): ate 40 caracteres entre a palavra e os dois-pontos
    re.compile(r"(?i)\b(senha|password)\b[^\n:=]{1,40}[:=]\s*\S{6,}"),
    # "entre com a senha `xxx`" (achada em 30/11/2026 num topico de 11/2026): senha entre crases, aspas ou negrito
    re.compile(r"(?i)\b(senha|password)\b[^\n`'\"*]{0,40}(`|\*\*|\"|')(?=[^\s`'\"*]*\d)[^\s`'\"*]{6,}(`|\*\*|\"|')"),
    re.compile(r"\b(sk-|sk-or-|nvapi-|gsk_|hf_|ghp_|gho_|github_pat_|tskey-|AIza)[A-Za-z0-9_\-.]{12,}"),
    re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----"),
    re.compile(r"[\w.+-]+@[\w-]+\.[\w.]+"),
    re.compile(r"\b\d{3}\.\d{3}\.\d{3}-\d{2}\b"),
    # 06/12/2026: CPF, RG e celular digitados so com numeros passaram para o Univo. Documento depois da palavra CPF/RG
    # (com ou sem pontos), RG no formato 00.000.000-0/X, 11 digitos seguidos (CPF ou celular) e celular com DDD
    re.compile(r"(?i)\b(cpf|rg)\b\s*(n[º°o.]*)?\s*[:=-]?\s*[\dxX][\d.\-/xX ]{6,16}[\dxX]\b"),
    re.compile(r"\b\d{2}\.\d{3}\.\d{3}-[\dxX]\b"),
    re.compile(r"\b\d{11}\b"),
    re.compile(r"\b\d{9}\b"),  # RG solto (9 digitos), ate dentro de um grep "a|b|c"; custo: numero de 9 digitos some
    re.compile(r"\b\d{2,3}\\\.\d{3}\\\.\d{3}\S*"),  # CPF/RG escrito em regex de busca (com barra de escape)
    re.compile(r"\b9\d{4}-\d{4}\b"),  # celular sem DDD
    re.compile(r"(\(\d{2}\)|\b\d{2})\s?9\d{4}-?\d{4}\b"),
    # 06/12/2026 ~19:50: pedacos de documento/telefone procurados num grep "aaa|bbbbb|ccccc" (3+ numeros unidos por |)
    re.compile(r"\b\d{3,6}(\\?\|\d{3,6}){2,}\b"),
    # chave sem prefixo (a do Cohere, 13/11/2026): 32+ letras e numeros juntos, com maiuscula, minuscula e digito
    re.compile(r"\b(?=[A-Za-z0-9]*[a-z])(?=[A-Za-z0-9]*[A-Z])(?=[A-Za-z0-9]*\d)[A-Za-z0-9]{32,}\b"),
]
# 30/11/2026: regra por formato nao pega "a nova e `xxx`". Os segredos que ESTE PC guarda sao ocultados pelo valor
# exato, lido na hora (nunca copiado para ca). Arquivo de uma linha = o proprio segredo; .env = os valores de chave.
ARQUIVOS_DE_SEGREDO = [pathlib.Path.home() / p for p in (
    ".omniroute/senha-painel.txt", ".omniroute/chave-opencode.txt", ".omniroute/clientes.env", ".hermes/.env")]
NOME_DE_SEGREDO = re.compile(r"(?i)key|token|secret|password|senha")


def segredos_conhecidos():
    achados = set()
    for arq in ARQUIVOS_DE_SEGREDO:
        try:
            linhas = [x.strip() for x in arq.read_text(encoding="utf-8", errors="replace").splitlines()]
        except OSError:
            continue
        for x in linhas:
            if arq.suffix == ".env" or arq.name == ".env":
                nome, igual, valor = x.partition("=")
                if not igual or x.startswith("#") or not NOME_DE_SEGREDO.search(nome):
                    continue
                x = valor.strip().strip("\"'")
            if len(x) >= 8 and " " not in x:
                achados.add(x)
    return sorted(achados, key=len, reverse=True)


def oculta_conhecidos(texto):
    for valor in segredos_conhecidos():
        texto = texto.replace(valor, "[OCULTO]")
    return texto


ALUNO = re.compile(r"(?i)mapao|mapão|notas? d[oa]s? alun")
# 08/12/2026: dado de SAUDE e sensivel (LGPD, art. 5, II). O Rafael contou a condicao da propria visao e ela foi parar
# nas aulas (e no celular). Igual ao aluno: o trecho inteiro fica de fora, e o turno inteiro sai do banco (purgar).
SAUDE = re.compile(r"(?i)monoc[ou]+lar|estr[aá]bi|hipermetrop|astigmat|astgmat|miopi|m[ií]ope|acuidade|campimetr|"
                   r"grau de olho|oftalmolog|laudo m[eé]dic|defici[eê]ncia visual|baixa vis[aã]o|carteirinha de pcd|"
                   r"\bPCD\b|\bCID[- ]?[A-Z]?\d{1,3}\b")
# Sessoes destes projetos NUNCA entram (15/11/2026): o Ordoc lida com escola, protocolos, contracheque e alunos, e a
# memoria gerada aqui vai junto em perguntas a modelos de nuvem. O conhecimento do Ordoc chega ao Univo so pelo
# pacote higienizado (receitas, textos, licoes; ver C:\Projetos\ordoc\docs\desenho-ordoc-ia.md).
PRIVADOS = ("c--projetos-ordoc",)
PRIVADOS_TOPICO = ("claude-ordoc",)  # ordoc, ordoc-alunos-site, ordoc-publico (igual ao prefixo acima)

ESQUEMA = """
CREATE TABLE IF NOT EXISTS aulas (
    id INTEGER PRIMARY KEY,
    chave TEXT NOT NULL UNIQUE,     -- uuid da linha do registro (+ indice do bloco)
    projeto TEXT NOT NULL,          -- pasta do registro (ex.: C--Projetos-arena-console)
    sessao TEXT NOT NULL,
    turno TEXT NOT NULL,            -- uuid do pedido do Rafael que abriu o turno
    quando REAL NOT NULL,
    tipo TEXT NOT NULL,             -- pedido | explicacao | comando | codigo | leitura | ferramenta
    texto TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ix_aulas_turno ON aulas(projeto, turno, quando);
CREATE VIRTUAL TABLE IF NOT EXISTS aulas_busca USING fts5(texto, tipo, projeto, content='aulas', content_rowid='id',
    tokenize='unicode61 remove_diacritics 2');
"""


def abrir():
    banco = contas.abrir()
    banco.executescript(ESQUEMA)
    return banco


def protege(texto, limite):
    texto = texto or ""
    if ALUNO.search(texto) or SAUDE.search(texto):
        return ""
    texto = oculta_conhecidos(texto)
    for regra in OCULTAR:
        texto = regra.sub("[OCULTO]", texto)
    texto = texto.strip()
    return texto if len(texto) <= limite else texto[:limite] + "\n[...cortado]"


def pedido_de_verdade(conteudo):
    """O texto que o Rafael digitou (sem lembretes do sistema, saidas de comando e resumos de compactacao)."""
    if isinstance(conteudo, list):
        if any(isinstance(b, dict) and b.get("type") == "tool_result" for b in conteudo):
            return ""
        conteudo = "\n".join(b.get("text", "") for b in conteudo if isinstance(b, dict) and b.get("type") == "text")
    texto = re.sub(r"<system-reminder>[\s\S]*?</system-reminder>", "", conteudo or "").strip()
    if not texto or texto.startswith(("<command-", "<local-command", "[Request interrupted", "<task-notification",
                                      "This session is being continued", "Caveat:")):
        return ""
    return texto


def passo_da_ferramenta(bloco):
    """(tipo, texto) de uma chamada de ferramenta do Claude: o que ele fez, sem a saida."""
    nome, e = bloco.get("name", "?"), bloco.get("input") or {}
    if nome in ("Bash", "PowerShell"):
        return "comando", "%s: `%s`%s" % (nome, e.get("command", ""), " (%s)" % e["description"] if e.get("description") else "")
    if nome == "Write":
        return "codigo", "Escreveu %s:\n%s" % (e.get("file_path", ""), e.get("content", "")[:LIMITE_CODIGO])
    if nome == "Edit":
        return "codigo", "Editou %s:\n- antes: %s\n- depois: %s" % (e.get("file_path", ""), e.get("old_string", "")[:800],
                                                                  e.get("new_string", "")[:LIMITE_CODIGO])
    if nome in ("Read", "Glob", "Grep"):
        alvo = e.get("file_path") or e.get("pattern") or ""
        return "leitura", "%s %s%s" % (nome, alvo, " em %s" % e["path"] if e.get("path") else "")
    resumo = json.dumps(e, ensure_ascii=False)[:600]
    return "ferramenta", "%s %s" % (nome, resumo)


def importar_arquivo(banco, arquivo, projeto):
    """Le so o que entrou no arquivo desde a ultima vez (marca = bytes ja lidos)."""
    chave_marca = "aulas:" + str(arquivo)
    lido = int(contas.marca(banco, chave_marca) or 0)
    tamanho = arquivo.stat().st_size
    if tamanho <= lido:
        return 0
    novos, turno = 0, contas.marca(banco, "aulas-turno:" + str(arquivo)) or ""
    with open(arquivo, "rb") as f:
        f.seek(lido)
        dados = f.read()
    fim = dados.rfind(b"\n") + 1               # so linhas completas (a sessao pode estar sendo escrita agora)
    for linha in dados[:fim].splitlines():
        try:
            d = json.loads(linha)
        except ValueError:
            continue
        if d.get("isSidechain") or d.get("isMeta") or d.get("isCompactSummary"):
            continue
        msg = d.get("message") or {}
        quando_txt = d.get("timestamp") or ""
        try:
            quando = datetime.datetime.fromisoformat(quando_txt.replace("Z", "+00:00")).timestamp()
        except ValueError:
            quando = time.time()
        uuid, sessao = d.get("uuid", ""), d.get("sessionId", arquivo.stem)
        blocos = []
        if d.get("type") == "user":
            texto = pedido_de_verdade(msg.get("content"))
            if texto:
                turno = uuid
                blocos.append(("pedido", protege(texto, LIMITE_TEXTO)))
        elif d.get("type") == "assistant" and turno:
            for b in msg.get("content") or []:
                if not isinstance(b, dict):
                    continue
                if b.get("type") == "text" and b.get("text", "").strip():
                    blocos.append(("explicacao", protege(b["text"], LIMITE_TEXTO)))
                elif b.get("type") == "tool_use":
                    tipo, texto = passo_da_ferramenta(b)
                    blocos.append((tipo, protege(texto, LIMITE_TEXTO)))
        for i, (tipo, texto) in enumerate(blocos):
            if not texto:
                continue
            cur = banco.execute("INSERT OR IGNORE INTO aulas (chave, projeto, sessao, turno, quando, tipo, texto) "
                                "VALUES (?,?,?,?,?,?,?)", ("%s:%d" % (uuid, i), projeto, sessao, turno, quando, tipo, texto))
            if cur.rowcount:
                banco.execute("INSERT INTO aulas_busca (rowid, texto, tipo, projeto) VALUES (?,?,?,?)",
                              (cur.lastrowid, texto, tipo, projeto))
                novos += 1
    contas.marca(banco, chave_marca, lido + fim)
    contas.marca(banco, "aulas-turno:" + str(arquivo), turno)
    return novos


def purgar(banco):
    """Tira do banco (e do indice de busca) TODO turno em que algum trecho tem dado de saude ou de aluno. Devolve
    quantas linhas sairam. Roda no fim do importar (idempotente)."""
    turnos = {(pr, t) for pr, t, x in banco.execute("SELECT projeto, turno, texto FROM aulas")
              if SAUDE.search(x) or ALUNO.search(x)}
    saiu = 0
    for pr, t in turnos:
        for i, x, tp in banco.execute("SELECT id, texto, tipo FROM aulas WHERE projeto=? AND turno=?", (pr, t)).fetchall():
            banco.execute("INSERT INTO aulas_busca (aulas_busca, rowid, texto, tipo, projeto) VALUES ('delete',?,?,?,?)",
                          (i, x, tp, pr))
            banco.execute("DELETE FROM aulas WHERE id=?", (i,))
            saiu += 1
    banco.commit()
    return saiu


def importar(banco):
    total = 0
    if not REGISTROS.exists():
        return 0
    for pasta in sorted(p for p in REGISTROS.iterdir() if p.is_dir()):
        if "Temp" in pasta.name or pasta.name in ("C--", "C--Windows-System32", "-var-home-RafaParise", "-home-RafaParise") or "-tmp-" in pasta.name:
            continue                           # testes e pastas soltas nao sao aula de projeto
        # 30/11/2026: no Linux a pasta nao comeca com "c--": compara tambem o nome normalizado (o mesmo nos dois sistemas)
        if pasta.name.lower().startswith(PRIVADOS) or nome_do_topico(pasta.name).startswith(PRIVADOS_TOPICO):
            continue                           # projeto com dado de escola/aluno: nunca vira aula nem memoria
        for arquivo in sorted(pasta.glob("*.jsonl")):
            total += importar_arquivo(banco, arquivo, pasta.name)
        banco.commit()
    purgar(banco)  # 08/12/2026: turno com dado de saude/aluno sai inteiro (o filtro por trecho deixava o resto do turno)
    return total


def nome_do_topico(projeto):
    # 30/11/2026: no Linux a pasta e "-var-home-RafaParise--rea-de-trabalho-Projetos-X" (o mesmo X do Windows)
    base = re.sub(r"^(C--|-(var-)?home-[A-Za-z0-9]+-(-rea-de-trabalho-)?)(Projetos-)?(Criador-De-Apps-Pedag-gicos-)?", "",
                  projeto).lower()
    base = re.sub(r"[^a-z0-9-]+", "-", base).strip("-")[:30] or "geral"
    return "claude-" + base


def para_este_sistema(texto):
    """No Linux (30/11/2026), as linhas de trabalho (escritas com C:\\Projetos) saem com os caminhos que existem aqui.
    O repositorio nao muda: o Windows do outro disco usa o mesmo."""
    if os.name == "nt":
        return texto
    def troca(m):
        resto = re.sub(r"[\\/]+", "/", m.group(2))
        return "~/Projetos" + ("/Android Embeeded" if m.group(1) == "Android Embeeded" else "") + resto
    texto = re.sub(r"C:[\\/]+(Projetos|Android Embeeded)((?:[\\/]+[^\\/`'\"\r\n:*?<>|)\]]+)*[\\/]?)", troca, texto)
    return re.sub(r"\bpython (?=\"?~/Projetos|projetos\.py)", "python3 ", texto)


def topicos(banco):
    """{nome do topico: markdown} com as aulas de cada projeto, do turno mais novo ao mais velho."""
    saida = {}
    # 30/11/2026: a pasta do Windows ("C--Projetos-X") e a do Linux ("-var-home-...-Projetos-X") sao o MESMO projeto:
    # sem agrupar, um nome sobrescrevia o outro e as aulas de um dos sistemas sumiam
    grupos = {}
    for (projeto,) in banco.execute("SELECT DISTINCT projeto FROM aulas ORDER BY projeto"):
        grupos.setdefault(nome_do_topico(projeto), []).append(projeto)
    for nome, projetos_do_topico in grupos.items():
        marcas = ",".join("?" * len(projetos_do_topico))
        partes = ["# Como o Claude Code trabalhou em %s (aulas para o Univo)\n" % nome[len("claude-"):],
                  "Cada aula: o pedido do Rafael, como o Claude fez (comandos, leitura, codigo) e o que ele concluiu. "
                  "Diante de um pedido parecido, siga os mesmos passos; o que for arriscado continua sendo do Claude.\n"]
        turnos = banco.execute("SELECT turno, MIN(quando) FROM aulas WHERE projeto IN (%s) GROUP BY turno "
                               "ORDER BY MIN(quando) DESC" % marcas, projetos_do_topico).fetchall()
        for turno, quando in turnos:
            itens = banco.execute("SELECT tipo, texto FROM aulas WHERE projeto IN (%s) AND turno=? ORDER BY quando, id"
                                  % marcas, projetos_do_topico + [turno]).fetchall()
            pedido = next((t for tp, t in itens if tp == "pedido"), "")
            if not pedido:
                continue
            titulo = re.sub(r"\s+", " ", pedido)[:90]
            bloco = ["\n## %s - %s\n" % (time.strftime("%d/%m/%Y", time.localtime(quando)), titulo), "Pedido: %s\n" % pedido]
            passos = [(tp, t) for tp, t in itens if tp in ("comando", "codigo", "leitura", "ferramenta")]
            if passos:
                bloco.append("Como o Claude fez:")
                bloco += ["- [%s] %s" % (tp, t.replace("\n", "\n  ")) for tp, t in passos]
            explicacoes = [t for tp, t in itens if tp == "explicacao"]
            if explicacoes:
                bloco.append("\nO que o Claude concluiu: %s" % explicacoes[-1])
            partes.append("\n".join(bloco))
        saida[nome] = "\n".join(partes) + "\n"
    # as 3 linhas de trabalho de cada projeto (linhas.py) vao junto, como topico linhas-ID
    for arq in sorted((pathlib.Path(__file__).resolve().parent.parent / "linhas").glob("*.md")):
        saida["linhas-" + arq.stem] = para_este_sistema(arq.read_text(encoding="utf-8"))
    return saida


def exportar(banco, celular=False):
    gerados = topicos(banco)
    # 29/11/2026: os tópicos tel-*.md que o coletor univo-telemetria (C:\Projetos\univo-telemetria) escreve de hora em
    # hora nesta mesma pasta vão juntos para o celular (os dois Univo veem a telemetria do PC e do A12)
    for arq in sorted(MEMORIA_PC.glob("tel-*.md")) if MEMORIA_PC.is_dir() else []:
        try:
            gerados.setdefault(arq.stem, arq.read_text(encoding="utf-8")[:60_000])
        except OSError:
            pass
    MEMORIA_PC.mkdir(parents=True, exist_ok=True)
    # 30/11/2026: filtra de novo na saida (o banco guarda o que foi importado antes de uma regra nova)
    for nome in gerados:
        # aulas: todas as regras; linhas e telemetria: so senha e chaves (as 4 primeiras)
        for regra in (OCULTAR if nome.startswith("claude-") else OCULTAR[:4]):
            gerados[nome] = regra.sub("[OCULTO]", gerados[nome])
        gerados[nome] = oculta_conhecidos(gerados[nome])
    for nome, texto in gerados.items():
        (MEMORIA_PC / ("%s.md" % nome)).write_text(texto, encoding="utf-8")
    try:                                       # reindexa so esses topicos na memoria do PC
        import memoria
        memoria.reindexa(list(gerados))
    except Exception as erro:  # noqa: BLE001  (a memoria se reindexa sozinha no proximo uso)
        print("  (indice da memoria do PC fica para o proximo uso: %s)" % erro)
    print("PC: %d topico(s) claude-* e linhas-* em %s" % (len(gerados), MEMORIA_PC))
    if celular:
        termux = contas.CASA / "scripts" / "termux.ps1"
        pasta = contas.BASE / "para-o-celular"
        pasta.mkdir(parents=True, exist_ok=True)
        for velho in pasta.glob("*.md"):
            velho.unlink()
        for nome, texto in gerados.items():
            (pasta / ("%s.md" % nome)).write_text(texto, encoding="utf-8")
        r = subprocess.run(["pwsh", "-NoProfile", "-File", str(termux), "-Copiar", str(pasta), "-Para", "~/"],
                           stdin=subprocess.DEVNULL,
                           capture_output=True, text=True, timeout=900, creationflags=contas.SEM_JANELA)
        if r.returncode != 0:
            print("celular: a copia falhou (%s)" % (r.stdout + r.stderr).strip()[-200:])
            return gerados
        # --auto (29/11/2026): alem de reindexar, o celular puxa da ponte os documentos e mapas dos projetos na hora
        # (antes so a cada 6 h); sem PC ou sem ponte ele segue sem erro
        comando = ("cp ~/para-o-celular/*.md %s/ && rm -rf ~/para-o-celular && memoria atualizar --auto >/dev/null 2>&1; "
                   "memoria status | head -1" % MEMORIA_CELULAR)
        r = subprocess.run(["pwsh", "-NoProfile", "-File", str(termux), "-Comando", comando],
                           stdin=subprocess.DEVNULL,
                           capture_output=True, text=True, timeout=900, creationflags=contas.SEM_JANELA)
        print("celular: %s" % (r.stdout.strip().splitlines() or ["?"])[-1])
    return gerados


def principal(argv=None):
    ap = argparse.ArgumentParser(description="o Claude Code ensina o Univo com o proprio trabalho")
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("importar")
    e = sub.add_parser("exportar"); e.add_argument("--celular", action="store_true")
    b = sub.add_parser("buscar"); b.add_argument("texto"); b.add_argument("-n", type=int, default=8)
    sub.add_parser("status")
    sub.add_parser("purgar")                  # tira do banco os turnos com dado de saude ou de aluno
    s = sub.add_parser("sincronizar")         # o que os ganchos rodam: importar + exportar para o PC, em silencio
    s.add_argument("--so-importar", action="store_true"); s.add_argument("--celular", action="store_true")
    a = ap.parse_args(argv)
    banco = abrir()
    if a.cmd == "sincronizar":
        import contextlib
        import io
        with contextlib.redirect_stdout(io.StringIO()):
            try:
                importar(banco)
                if not a.so_importar:
                    exportar(banco, a.celular)
            except (sqlite3.Error, OSError, subprocess.SubprocessError):
                pass                          # o gancho nunca atrapalha a sessao; a proxima tenta de novo
        return 0
    if a.cmd == "importar":
        t0 = time.time()
        print("aulas novas: %d (%.0f s)" % (importar(banco), time.time() - t0))
    elif a.cmd == "exportar":
        exportar(banco, a.celular)
    elif a.cmd == "purgar":
        print("linhas tiradas (saude/aluno): %d" % purgar(banco))
    elif a.cmd == "buscar":
        termos = " OR ".join('"%s"' % t.replace('"', "") for t in a.texto.split() if t.strip())
        for projeto, tipo, texto in banco.execute(
                "SELECT a.projeto, a.tipo, a.texto FROM aulas_busca b JOIN aulas a ON a.id=b.rowid "
                "WHERE aulas_busca MATCH ? ORDER BY rank LIMIT ?", (termos, a.n)):
            print("[%s | %s] %s\n" % (projeto, tipo, texto[:400]))
    elif a.cmd == "status":
        for projeto, n, turnos, ultimo in banco.execute(
                "SELECT projeto, COUNT(*), COUNT(DISTINCT turno), MAX(quando) FROM aulas GROUP BY projeto ORDER BY 4 DESC"):
            print("%-60s %6d passos  %4d aulas  ultima %s" % (projeto[:60], n, turnos,
                                                              time.strftime("%d/%m %H:%M", time.localtime(ultimo))))
    return 0


if __name__ == "__main__":
    sys.exit(principal())
