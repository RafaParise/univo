#!/usr/bin/env python3
"""memoria - a memoria local do univo-windows: le, busca e guarda o que ele aprende (so texto, so neste PC).
F3 do PLANO (05/11/2026). Mesmo formato do `memoria` do univo-android (topicos .md + indice SQLite FTS5).

  python memoria.py buscar TEXTO [-n 8]       procura em tudo; comece TODA tarefa por aqui
  python memoria.py ler TOPICO                mostra um topico inteiro
  python memoria.py topicos                   lista os topicos, tamanho e data
  python memoria.py lembrar TOPICO "fato"     guarda um fato aprendido (recusa senha, chave, token, e-mail, CPF e aluno)
  python memoria.py esquecer TOPICO "trecho"  tira do aprendido as linhas com o trecho (vao para a lixeira; nada se apaga)
  python memoria.py atualizar                 refaz os topicos gerados: documentos do projeto (doc-*), licoes do Claude,
                                              plano do univo-windows, programas instalados e skills do Hermes (pc-*)
  python memoria.py status                    quantos topicos e trechos, e a ultima atualizacao

Pasta: %LOCALAPPDATA%\\univo-windows\\memoria (fora de git: guarda copia de documentos). Topicos doc-* e pc-* sao
refeitos a cada `atualizar` (o que foi aprendido neles e mantido); os outros sao do que o Univo aprendeu.
A memoria vai junto com as perguntas aos modelos (inclusive os de nuvem do OmniRoute): por isso as recusas.
"""

# parise-linux: caminhos do PC valem no Windows e no Linux (portar-caminhos-py.py, 30/11/2026)
def _CAMINHO_PC(*partes):
    import os as _os
    _raiz = _os.environ.get("PROJETOS_DIR") or (r"C:\Projetos" if _os.name == "nt" else _os.path.expanduser("~/Projetos"))
    if partes and partes[0] == "Android Embeeded" and not _os.environ.get("PROJETOS_DIR") and _os.name == "nt":
        return _os.path.join("C:\\", *partes)
    if partes and partes[0] == "Projetos":
        partes = partes[1:]
    return _os.path.join(_raiz, *partes)

import datetime
import json
import os
import pathlib
import re
import sqlite3
import sys

AQUI = pathlib.Path(__file__).resolve().parent
PROJETO = AQUI.parent
CASA = pathlib.Path(os.environ.get("UNIVO_CASA_MAE", _CAMINHO_PC('Android Embeeded')))
HERMES = pathlib.Path(os.environ.get("LOCALAPPDATA", str(pathlib.Path.home()))) / "hermes"
BASE = pathlib.Path(os.environ.get("MEMORIA_DIR") or
                    pathlib.Path(os.environ.get("LOCALAPPDATA", str(pathlib.Path.home()))) / "univo-windows" / "memoria")
TOPICOS, LIXEIRA, INDICE = BASE / "topicos", BASE / "lixeira", BASE / "indice.db"
RE_TOPICO = re.compile(r"^[a-z0-9][a-z0-9-]{0,40}$")
GERADOS = ("doc-", "pc-")
MAX_FATO, MAX_APRENDIDO = 400, 60
# Os mesmos documentos que a ponte do PC entrega ao univo-android (lista curada da casa-mae, sem dado pessoal).
DOCS_CASA = ["CLAUDE.md"] + ["memoria/%s.md" % n for n in (
    "ESTADO", "DECISOES", "ECOSSISTEMA-IA", "UNIVO-ALINHAMENTO", "LICOES-UNIVO", "PROTOCOLO-IAS", "QWEN-CELULAR",
    "ANTIVIRUS", "ADGUARD-PC", "OBS-ESTUDIO", "VOZ-OFFLINE", "CONTROLES-GAMESIR", "WEBCAM-E-RECUPERACAO",
    "COPIA-E-RESTAURAR", "VPN-SEMPRE-ATIVA", "ESPECIALISTA-A12", "RECEITAS-ANDROID", "RADAR-DESEMPENHO",
    "CONFERENCIA-PEDIDOS", "ACESSO-REMOTO", "TELA-APAGADA", "LINUX-A12", "PLANO-UNIVO",
    "GUIA-SISTEMAS-E-CONTAS", "COFRE-RECUPERACAO", "ROOT-PLANO")]

PROIBIDO = [
    (re.compile(r"(?i)\b(senha|password|passwd|pin|token|api[_-]?key|secret|bearer)\b\s*[:=]?\s*\S{6,}"), "senha, chave ou token"),
    (re.compile(r"(?i)\b(senha|password|passwd|pin)\b.{0,40}?(?=\S*\d)\S{4,}"), "senha"),
    (re.compile(r"\b(sk-|sk-or-|nvapi-|gsk_|hf_|ghp_|github_pat_|tskey-|AIza|AQ\.)[A-Za-z0-9_\-.]{12,}"), "chave de provedor"),
    (re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----"), "chave privada"),
    (re.compile(r"[\w.+-]+@[\w-]+\.[\w.]+"), "e-mail"),
    (re.compile(r"\b\d{3}\.?\d{3}\.?\d{3}-?\d{2}\b"), "CPF"),
    (re.compile(r"(?i)\bmapao\b|\bmapão\b|\bboletim\b|\bnotas? d[oa]s? alun|\bRA\s*[:=]?\s*\d{6,}"), "dado de aluno"),
]
EMAIL = PROIBIDO[4][0]


def recusa(texto):
    for regra, nome in PROIBIDO:
        if regra.search(texto):
            return nome
    return None


def recusa_chave(texto):
    """Documento que so CITA a palavra senha ou token passa; chave de verdade, nao."""
    return any(regra.search(texto) for regra, nome in PROIBIDO if nome in ("chave de provedor", "chave privada"))


def erro(msg, codigo=2):
    print(msg, file=sys.stderr)
    sys.exit(codigo)


def prepara():
    TOPICOS.mkdir(parents=True, exist_ok=True)
    LIXEIRA.mkdir(exist_ok=True)


def topico_ok(nome):
    if not RE_TOPICO.match(nome or ""):
        erro("Topico invalido: use letras minusculas, numeros e hifen (ex.: obs, wifi, impressora).")
    return nome


# ------------------------------------------------------------------ indice (SQLite FTS5; sem ele, busca simples)
def trechos(texto):
    titulo, buf, saida = "", [], []

    def fecha():
        corpo = "\n".join(buf).strip()
        if corpo:
            saida.append((titulo, corpo))
        buf.clear()

    for linha in texto.splitlines():
        if linha.startswith("#"):
            fecha()
            titulo = linha.lstrip("#").strip()[:120]
            continue
        buf.append(linha)
        if sum(len(x) for x in buf) > 900 and not linha.strip():
            fecha()
    fecha()
    return saida


def abre_indice():
    con = sqlite3.connect(INDICE, timeout=120)
    try:
        con.execute("CREATE VIRTUAL TABLE IF NOT EXISTS t USING fts5(topico, titulo, corpo, tokenize='unicode61 remove_diacritics 2')")
        fts = True
    except sqlite3.OperationalError:
        con.execute("CREATE TABLE IF NOT EXISTS t (topico TEXT, titulo TEXT, corpo TEXT)")
        fts = False
    return con, fts


def reindexa(nomes=None):
    prepara()
    con, _ = abre_indice()
    with con:
        alvos = nomes if nomes is not None else [p.stem for p in TOPICOS.glob("*.md")]
        if nomes is None:
            con.execute("DELETE FROM t")
        for nome in alvos:
            con.execute("DELETE FROM t WHERE topico = ?", (nome,))
            arq = TOPICOS / ("%s.md" % nome)
            if arq.exists():
                con.executemany("INSERT INTO t (topico, titulo, corpo) VALUES (?, ?, ?)",
                                [(nome, ti, co) for ti, co in trechos(arq.read_text(encoding="utf-8", errors="replace"))])
    con.close()


def buscar(texto, n=8):
    palavras = re.findall(r"\w{2,}", texto.lower())
    if not palavras:
        erro("Diga o que procurar: memoria.py buscar obs")
    if not INDICE.exists():
        reindexa()
    con, fts = abre_indice()
    linhas = []
    if fts:
        consulta = " OR ".join('"%s"' % p for p in palavras)
        try:
            linhas = con.execute("SELECT topico, titulo, snippet(t, 2, '[', ']', ' ... ', 24) FROM t WHERE t MATCH ? ORDER BY rank LIMIT ?",
                                 (consulta, n)).fetchall()
        except sqlite3.OperationalError:
            linhas = []
    if not linhas:
        todas = con.execute("SELECT topico, titulo, corpo FROM t").fetchall()
        pontua = sorted(((sum(c.lower().count(p) + ti.lower().count(p) * 3 for p in palavras), to, ti, c) for to, ti, c in todas), reverse=True)
        linhas = [(to, ti, c[:300]) for s, to, ti, c in pontua[:n] if s > 0]
    con.close()
    if not linhas:
        print('Nada sobre "%s" na memoria. Se descobrir, guarde: memoria.py lembrar TOPICO "o que aprendeu"' % texto)
        return 0
    for to, ti, sn in linhas:
        print("- %s%s: %s" % (to, " > " + ti if ti else "", " ".join(sn.split())))
    print("(para ler inteiro: memoria.py ler TOPICO)")
    return 0


def ler(nome):
    topico_ok(nome)
    arq = TOPICOS / ("%s.md" % nome)
    if not arq.exists():
        erro("Nao existe o topico %s (memoria.py topicos)." % nome, 1)
    print(arq.read_text(encoding="utf-8", errors="replace"))
    return 0


def topicos():
    prepara()
    lista = sorted(TOPICOS.glob("*.md"))
    for p in lista:
        st = p.stat()
        print("%-34s %6d bytes  %s" % (p.stem, st.st_size, datetime.datetime.fromtimestamp(st.st_mtime).strftime("%d/%m %H:%M")))
    print("%d topico(s). Os doc-* e pc-* se refazem no atualizar." % len(lista))
    return 0


# ------------------------------------------------------------------ guardar o que aprendeu
def lembrar(nome, fato):
    topico_ok(nome)
    fato = " ".join((fato or "").split())
    if not fato:
        erro('Diga o fato: memoria.py lembrar obs "o filtro de ruido fica no microfone do JBL"')
    if nome.startswith(GERADOS):
        erro("Topicos doc-* e pc-* sao refeitos no atualizar: guarde num nome seu (ex.: o mesmo sem o prefixo).")
    if len(fato) > MAX_FATO:
        erro("Fato longo demais (%d caracteres; maximo %d). Resuma." % (len(fato), MAX_FATO))
    motivo = recusa(fato)
    if motivo:
        erro("Recusado: parece conter %s. A memoria vai aos modelos de nuvem; guarde sem isso." % motivo)
    prepara()
    arq = TOPICOS / ("%s.md" % nome)
    texto = arq.read_text(encoding="utf-8") if arq.exists() else "# %s\n" % nome
    if fato in texto:
        print("Ja estava guardado em %s." % nome)
        return 0
    if "\n## Aprendido\n" not in texto:
        texto = texto.rstrip("\n") + "\n\n## Aprendido\n"
    texto = texto.rstrip("\n") + "\n- %s: %s\n" % (datetime.date.today().isoformat(), fato)
    cab, sep, apr = texto.partition("\n## Aprendido\n")
    linhas = apr.splitlines()
    if len(linhas) > MAX_APRENDIDO:
        with (LIXEIRA / ("%s.md" % nome)).open("a", encoding="utf-8") as f:
            f.write("\n".join(linhas[:-MAX_APRENDIDO]) + "\n")
        texto = cab + sep + "\n".join(linhas[-MAX_APRENDIDO:]) + "\n"
    arq.write_text(texto, encoding="utf-8")
    reindexa([nome])
    print("Guardado em %s." % nome)
    return 0


def esquecer(nome, trecho):
    topico_ok(nome)
    arq = TOPICOS / ("%s.md" % nome)
    if not arq.exists() or not (trecho or "").strip():
        erro("Topico ou trecho nao encontrado.")
    cab, sep, apr = arq.read_text(encoding="utf-8").partition("\n## Aprendido\n")
    if not sep:
        erro("Esse topico nao tem nada aprendido; o resto se refaz no atualizar.")
    fica, sai = [], []
    for linha in apr.splitlines():
        (sai if trecho.lower() in linha.lower() else fica).append(linha)
    if not sai:
        erro("Nenhuma linha aprendida com esse trecho.")
    with (LIXEIRA / ("%s.md" % nome)).open("a", encoding="utf-8") as f:
        f.write("\n".join(sai) + "\n")
    arq.write_text(cab + sep + "\n".join(fica).strip("\n") + "\n", encoding="utf-8")
    reindexa([nome])
    print("%d linha(s) foram para a lixeira." % len(sai))
    return 0


# ------------------------------------------------------------------ atualizar (fontes do PC)
def grava_gerado(nome, titulo, corpo):
    """Refaz a parte de cima e mantem o que o Univo aprendeu no topico."""
    arq = TOPICOS / ("%s.md" % nome)
    aprendido = ""
    if arq.exists():
        _, sep, apr = arq.read_text(encoding="utf-8").partition("\n## Aprendido\n")
        aprendido = (sep + apr) if sep else ""
    arq.write_text("# %s\n(gerado em %s por `memoria.py atualizar`)\n\n%s\n%s" % (
        titulo, datetime.datetime.now().strftime("%Y-%m-%d %H:%M"), corpo.strip(), aprendido), encoding="utf-8")


def nome_doc(caminho):
    base = re.sub(r"[^a-z0-9]+", "-", caminho.stem.lower()).strip("-")[:36]
    return "doc-" + (base or "sem-nome")


def fontes_documentos():
    """[(caminho, origem)] dos documentos que viram doc-*: casa-mae (lista curada) e a memoria deste projeto."""
    saida = [(CASA / d, "casa-mae") for d in DOCS_CASA]
    saida += [(p, "univo-windows") for p in sorted((PROJETO / "memoria").glob("*.md"))]
    return saida


def inventario():
    """Texto com programas instalados e skills do Hermes (so nomes; nada de configuracao nem segredo)."""
    partes = []
    try:
        sys.path.insert(0, str(AQUI))
        import pc  # o mesmo projeto: le o registro do Windows
        progs = pc._programas()
        partes.append("## Programas instalados (%d)\n" % len(progs) +
                      "\n".join("- %s %s%s" % (n, v, " (" + e + ")" if e else "") for n, v, e in progs))
    except Exception as e:  # fora do Windows ou registro ilegivel: segue sem
        partes.append("## Programas instalados\n(nao deu para ler: %s)" % type(e).__name__)
    skills = sorted(p.parent.name for p in (HERMES / "skills").glob("*/SKILL.md")) + \
        sorted(p.parent.name for p in (HERMES / "skills").glob("*/*/SKILL.md"))
    partes.append("## Skills do Hermes (%d)\n" % len(skills) + ", ".join(skills))
    return "\n\n".join(partes)


def atualizar():
    prepara()
    feitos, pulados, vistos = [], [], set()
    for caminho, origem in fontes_documentos():
        if not caminho.is_file():
            pulados.append("%s (nao existe)" % caminho.name)
            continue
        texto = caminho.read_text(encoding="utf-8", errors="replace")
        if recusa_chave(texto):
            pulados.append("%s (tem chave)" % caminho.name)
            continue
        nome = nome_doc(caminho)
        if origem == "univo-windows":
            nome = "doc-mw-" + nome[4:]
        nome = nome[:41]
        vistos.add(nome)
        grava_gerado(nome, "%s (%s)" % (caminho.name, origem), EMAIL.sub("(e-mail)", texto))
        feitos.append(nome)
    grava_gerado("pc-inventario", "Inventario do PC", EMAIL.sub("(e-mail)", inventario()))
    vistos.add("pc-inventario")
    feitos.append("pc-inventario")
    # doc-* de documento que saiu da lista: vai para a lixeira (nada se apaga)
    for p in TOPICOS.glob("doc-*.md"):
        if p.stem not in vistos:
            p.replace(LIXEIRA / p.name)
    reindexa()
    (BASE / "ultima-atualizacao.json").write_text(json.dumps({"quando": datetime.datetime.now().isoformat(timespec="minutes"),
                                                              "topicos": len(feitos)}), encoding="utf-8")
    print("Atualizado: %d topicos (%s...)." % (len(feitos), ", ".join(feitos[:6])))
    if pulados:
        print("Pulados: " + "; ".join(pulados))
    return 0


def status():
    prepara()
    n = len(list(TOPICOS.glob("*.md")))
    trechos_n = 0
    if INDICE.exists():
        con, _ = abre_indice()
        trechos_n = con.execute("SELECT count(*) FROM t").fetchone()[0]
        con.close()
    try:
        u = json.loads((BASE / "ultima-atualizacao.json").read_text(encoding="utf-8"))["quando"]
    except (OSError, ValueError, KeyError):
        u = "nunca (rode: memoria.py atualizar)"
    print("Memoria em %s: %d topicos, %d trechos no indice; ultima atualizacao: %s" % (BASE, n, trechos_n, u))
    return 0


def main(args):
    if not args:
        print(__doc__.strip())
        return 0
    c, resto = args[0], args[1:]
    if c == "buscar":
        n = 8
        if "-n" in resto:
            i = resto.index("-n")
            n = int(resto[i + 1]) if i + 1 < len(resto) and resto[i + 1].isdigit() else 8
            resto = resto[:i] + resto[i + 2:]
        return buscar(" ".join(resto), n)
    if c == "ler" and resto:
        return ler(resto[0])
    if c == "topicos":
        return topicos()
    if c == "lembrar" and len(resto) >= 2:
        return lembrar(resto[0], " ".join(resto[1:]))
    if c == "esquecer" and len(resto) >= 2:
        return esquecer(resto[0], " ".join(resto[1:]))
    if c == "atualizar":
        return atualizar()
    if c == "status":
        return status()
    print(__doc__.strip())
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
