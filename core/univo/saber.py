"""Saber offline do univo-core: os documentos ficam DENTRO do repositorio (saber/*.md, redigidos) e o indice FTS5 local.

importar  copia (sem dado pessoal) a lista fechada, os documentos de entrada de todos os projetos e as skills do Rafael
construir refaz o indice ~/.local/share/univo-core/saber.db a partir de saber/*.md
buscar    devolve os trechos (uma secao '##' por trecho) mais parecidos com a consulta
"""
import pathlib
import re
import sqlite3

from . import catalogo, config, privacidade

PASTA = config.RAIZ / "saber"
BANCO = config.DADOS / "saber.db"
P = pathlib.Path.home() / "Projetos"
CASA = P / "Android Embeeded"
FONTES = [  # (arquivo de origem, nome no saber). Lista FECHADA: documento novo entra aqui.
    (CASA / "CLAUDE.md", "regras-android-embeeded"),
    *[(CASA / "memoria" / f"{n}.md", n.lower()) for n in (
        "GUIA-SISTEMAS-E-CONTAS", "RECEITAS-ANDROID", "LICOES-UNIVO", "COFRE-RECUPERACAO", "ROOT-PLANO",
        "UNIVO-ALINHAMENTO", "ESPECIALISTA-A12", "COPIA-E-RESTAURAR", "VPN-SEMPRE-ATIVA", "TELA-APAGADA",
        "RADAR-DESEMPENHO", "DISPOSITIVO", "DECISOES", "CONTROLES-GAMESIR", "ACESSO-REMOTO", "LINUX-A12",
        "GUIA-IA-NO-CELULAR", "COFRE-SENHAS", "WHATSAPP-AUTOMACAO", "OMNIROUTE-CELULAR")],  # CHAMADO-TI-MFA fica fora: tem nome e escola (o processo esta no GUIA)
    (CASA / "scripts/celular-kit/persona/UNIVO-PERSONA.md", "persona-univo"),
    (CASA / "scripts/celular-kit/QWEN.md", "manual-univo-celular"),
    (P / "univo-windows/memoria/LICOES-UNIVO-WINDOWS.md", "licoes-univo-windows"),
    (P / "univo-windows/hermes/skills/univo-windows/SKILL.md", "manual-univo-pc"),
    (P / "parise-linux/CLAUDE.md", "regras-pc-linux"),
    (P / "parise-linux/docs/ACESSO-REMOTO-LINUX.md", "acesso-remoto-linux"),
    (P / "Windows 10 Embeeded/docs/PEDIDO-CLONE-KODAK-28-11.md", "ssd-windows-portatil"),
    (P / "univo-core/replica/arquitetura.md", "arquitetura-univo-core"),
    (pathlib.Path.home() / ".claude/CLAUDE.md", "regras-gerais-do-rafael"),
    (P / "kit-ia-professor/LEIA-ME.md", "kit-ia-professor"),
    (P / "kit-ia-professor/POLITICA-DIVISAO-TRABALHO.md", "kit-ia-divisao-de-trabalho"),
    (P / "kit-ia-professor/IAS-GRATIS-CATALOGO.md", "ias-gratis-catalogo"),
    (P / "kit-ia-professor/REPLICA-FREELLMAPI.md", "replica-freellmapi-omniroute"),
    # 09/12/2026 (pedido do Rafael: "todos os repositorios unificados e resumidos em poucos projetos para os bancos da IA")
    (CASA / "memoria/MAPA-PROJETOS.md", "mapa-dos-projetos"),
    (CASA / "memoria/ROTEIRO-UNIFICACAO-E-RELEASES.md", "roteiro-unificacao-e-releases"),
    (CASA / "memoria/publico-root/README.md", "android-root-leia-me"),
    (CASA / "memoria/publico-root/AGENTS.md", "android-root-regras-do-agente"),
    *[(CASA / "memoria/publico-root/docs" / f, "android-root-" + f[3:-3].lower()) for f in (
        "01-ANTES-DO-ROOT.md", "02-PESQUISA-E-DECISAO.md", "03-PROCESSO.md", "04-DEPOIS-DO-ROOT.md",
        "05-O-QUE-DEU-ERRADO.md", "06-VOLTAR-ATRAS.md", "07-FERRAMENTAS-DO-AGENTE.md")],
    (P / "univo-core/vitrine/README.md", "univo-vitrine-leia-me"),
    (P / "Windows 10 Embeeded/vitrine/README.md", "windows-embedded-leia-me"),
    (P / "Windows 10 Embeeded/vitrine/docs/PORTATIL-E-VM.md", "windows-portatil-e-vm"),
    (P / "carro-diag/README.md", "univo-injecao-leia-me"),
]
# 06/12/2026 (pedido do Rafael: "assimilar todos os skills, ferramentas e projetos cabiveis"): alem da lista acima, entram
# os documentos de entrada de CADA projeto do indice dos Univo (univo-windows/bin/projetos.py: campo "comecar") e as skills
# do Rafael (~/.claude/skills, inclusive as sincronizadas do claude.ai desde 06/12). Fora: dado de aluno (ordoc-alunos), o
# proprio univo-core, a lixeira e skill de licenca fechada.
PROJETOS_FORA = {"ordoc-alunos", "univo-core"}
SKILLS = pathlib.Path.home() / ".claude/skills"


def fontes_projetos():
    try:
        import importlib.util
        spec = importlib.util.spec_from_file_location("projetos_univo", P / "univo-windows/bin/projetos.py")
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        registro = mod.REGISTRO
    except Exception:  # noqa: BLE001 - sem o indice (outro aparelho): fica so a lista fechada
        return []
    saida = []
    for proj in registro:
        if proj["id"] in PROJETOS_FORA:
            continue
        pasta = pathlib.Path(proj["pasta"])
        for item in proj.get("comecar", []):
            alvo = pasta / item
            arquivos = sorted(alvo.glob("*.md"))[:15] if alvo.is_dir() else [alvo]
            for arq in arquivos:
                if arq.suffix.lower() == ".md":
                    san = lambda s: re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")  # noqa: E731
                    nome = f"projeto-{san(proj['id'])}--{san(arq.stem)}"  # "--" separa o projeto do documento
                    saida.append((arq, nome))
    return saida


def fontes_skills():
    saida = []
    for arq in sorted(SKILLS.rglob("SKILL.md")):
        partes = arq.relative_to(SKILLS).parts
        if partes[0] == ".trash" or any(x.startswith(".") for x in partes) or catalogo.licenca_fechada(arq):
            continue
        if partes[0] == "synced":  # skills sincronizadas do claude.ai: liberadas pelo Rafael em 06/12/2026 (a copia tira a dependencia da conta)
            nome = re.sub(r"[^a-z0-9]+", "-", "skill-claude-" + partes[-2]).strip("-")
        else:
            nome = re.sub(r"[^a-z0-9]+", "-", "skill-" + "-".join(x for x in dict.fromkeys(partes[:-1]) if x != "skills")).strip("-")
        saida.append((arq, nome))
    return saida


def todas_as_fontes():
    vistos, saida = set(), []
    for origem, nome in (FONTES + fontes_projetos() + fontes_skills() + catalogo.fontes_plugins()
                         + catalogo.fontes_hermes() + catalogo.fontes_agentes()):
        if nome not in vistos:
            vistos.add(nome)
            saida.append((origem, nome))
    return saida


def importar(fontes=None, pasta=None):
    """Copia e redige; documento com dado de aluno ou chave privada nao entra. Devolve (copiados, pulados)."""
    pasta = pathlib.Path(pasta or PASTA)
    pasta.mkdir(parents=True, exist_ok=True)
    feitos, pulados = [], []
    for origem, nome in (fontes or todas_as_fontes()):
        try:
            texto = pathlib.Path(origem).read_text(encoding="utf-8", errors="replace")
        except OSError:
            pulados.append(f"{nome} (nao existe)")
            continue
        if privacidade.tem_dado_de_aluno(texto) or "PRIVATE KEY-----" in texto:
            pulados.append(f"{nome} (dado proibido)")
            continue
        corpo = privacidade.ocultar(texto)
        cab = f"<!-- saber do univo-core: copia redigida de {pathlib.Path(origem).name}; refaca com: univo saber importar -->\n"
        (pasta / f"{nome}.md").write_text(cab + corpo, encoding="utf-8")
        feitos.append(nome)
    if fontes is None:
        feitos += catalogo.catalogo_scripts(pasta)
    if fontes is None:  # importacao completa: copia gerada que saiu da lista sai do saber (so as que tem o cabecalho)
        for velho in pasta.glob("*.md"):
            if velho.stem not in feitos and velho.read_text(encoding="utf-8", errors="replace").startswith("<!-- saber do univo-core"):
                velho.unlink()
    return feitos, pulados


def _trechos(nome, texto):
    secao, linhas = nome, []
    for linha in texto.splitlines():
        m = re.match(r"^#{1,3}\s+(.*)", linha)
        if m and linhas:
            yield secao, "\n".join(linhas).strip()
            linhas = []
        if m:
            secao = m.group(1).strip()[:120]
        linhas.append(linha)
    if linhas:
        yield secao, "\n".join(linhas).strip()


# 09/12/2026 (pedido do Rafael: "telemetrias para as IAs analisarem"): os resumos que o univo-telemetria gera (tel-a12,
# tel-pc, tel-apps, tel-fgt: só números e nomes de app) entram no índice DIRETO do lugar onde nascem, sem cópia no git
# (mudam a cada hora). A busca reconstrói o índice quando algum deles fica mais novo que o banco.
VIVOS = [
    pathlib.Path.home() / ".local/share/univo-windows/memoria/topicos",
    pathlib.Path("/storage/1A2B-3C4D/Android/data/com.termux/files/matrix-memoria/topicos"),
]


def vivos(pastas=None):
    saida = []
    for d in (pastas if pastas is not None else VIVOS):
        try:
            saida += sorted(pathlib.Path(d).glob("tel-*.md"))
        except OSError:
            continue
    return saida


def construir(pasta=None, banco=None, pastas_vivas=None):
    pasta, banco = pathlib.Path(pasta or PASTA), pathlib.Path(banco or BANCO)
    banco.parent.mkdir(parents=True, exist_ok=True)
    tmp = banco.with_suffix(".tmp")
    tmp.unlink(missing_ok=True)
    con = sqlite3.connect(tmp)
    con.execute("CREATE VIRTUAL TABLE trechos USING fts5(topico, secao, texto, tokenize='unicode61 remove_diacritics 2')")
    n = 0
    for arq in sorted(pasta.glob("*.md")):
        for secao, texto in _trechos(arq.stem, arq.read_text(encoding="utf-8", errors="replace")):
            if len(texto) > 20:
                con.execute("INSERT INTO trechos VALUES (?,?,?)", (arq.stem, secao, texto[:8000]))
                n += 1
    vistos = set()
    for arq in vivos(pastas_vivas):
        if arq.name in vistos:  # PC e celular com o mesmo resumo: o primeiro (o mais completo) vale
            continue
        vistos.add(arq.name)
        try:
            corpo = privacidade.ocultar(arq.read_text(encoding="utf-8", errors="replace"))
        except OSError:
            continue
        for secao, texto in _trechos("telemetria-" + arq.stem, corpo):
            if len(texto) > 20:
                con.execute("INSERT INTO trechos VALUES (?,?,?)", ("telemetria-" + arq.stem, secao, texto[:8000]))
                n += 1
    con.commit()
    con.close()
    tmp.replace(banco)
    return n


def buscar(consulta, n=5, banco=None):
    """Busca por palavras (sem acento, qualquer ordem); devolve [(topico, secao, trecho)].

    08/12/2026: o MELHOR achado vem inteiro (ate 3000 caracteres: a receita toda, nao um pedaco de 40 palavras) e um nome
    com hifen (receitas-android, univo-sync) restringe a busca AQUELE documento, ordenada pelas outras palavras (antes
    devolvia os primeiros trechos do documento e ignorava o resto da pergunta)."""
    banco = pathlib.Path(banco or BANCO)
    if not banco.is_file():
        construir(banco=banco)
    elif banco == BANCO:  # resumo de telemetria mais novo que o índice: refaz (custa ~1 s)
        try:
            idade = banco.stat().st_mtime
            if any(a.stat().st_mtime > idade for a in vivos()):
                construir(banco=banco)
        except OSError:
            pass
    nomes = [n for n in re.findall(r"[a-z0-9]+(?:-[a-z0-9]+)+", consulta.lower()) if len(n) > 4]
    resto = consulta.lower()
    for nome in nomes:
        resto = resto.replace(nome, " ")
    termos = [t for t in re.findall(r"\w+", resto) if len(t) > 2]
    if not termos and not nomes:
        return []
    expr = " OR ".join('"%s"' % t for t in termos)
    sel = "SELECT topico, secao, substr(texto, 1, 3000), snippet(trechos, 2, '[', ']', ' ... ', 40) FROM trechos"
    con = sqlite3.connect(banco)
    try:
        linhas = []
        for nome in nomes:
            if termos:
                linhas += con.execute(sel + " WHERE trechos MATCH ? AND topico LIKE ? ORDER BY bm25(trechos, 0.5, 2.0, 1.0)"
                                      " LIMIT ?", (expr, f"%{nome}%", n)).fetchall()
            if not linhas:
                linhas += con.execute(sel.replace("snippet(trechos, 2, '[', ']', ' ... ', 40)", "substr(texto, 1, 600)")
                                      + " WHERE topico LIKE ? ORDER BY (topico NOT LIKE 'projeto-%--claude'),"
                                      " (topico LIKE 'scripts-%'), length(topico) LIMIT ?", (f"%{nome}%", n)).fetchall()
        if not linhas and termos:
            linhas = con.execute(sel + " WHERE trechos MATCH ? ORDER BY bm25(trechos, 0.5, 2.0, 1.0) LIMIT ?",
                                 (expr, n)).fetchall()
    finally:
        con.close()
    # o primeiro inteiro; os outros so o pedaco com as palavras marcadas
    return [(t, sec, inteiro if i == 0 else pedaco) for i, (t, sec, inteiro, pedaco) in enumerate(linhas[:n])]


def skills():
    """[(nome, descricao)] das skills no saber (a descricao vem do cabecalho 'description:' do SKILL.md)."""
    saida = []
    for arq in sorted(list(PASTA.glob("skill-*.md")) + list(PASTA.glob("agente-*.md"))):
        m = re.search(r"(?m)^description:\s*(.+)$", arq.read_text(encoding="utf-8", errors="replace"))
        nome = arq.stem[6:] if arq.stem.startswith("skill-") else arq.stem
        saida.append((nome, (m.group(1).strip().strip('"') if m else "")[:200]))
    return saida


def skill(nome):
    limpo = re.sub(r'[^a-z0-9-]+', '-', nome.lower()).strip('-')
    arq = PASTA / (f"{limpo}.md" if limpo.startswith("agente-") else f"skill-{limpo}.md")
    return arq.read_text(encoding="utf-8", errors="replace") if arq.is_file() else ""
