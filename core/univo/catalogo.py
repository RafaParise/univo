"""Fontes extras do saber (06/12/2026, pedido do Rafael: "todas as ferramentas, skills, plugins e scripts do Claude e do
Hermes"): skills dos plugins do Claude Code, skills do Hermes, agentes do Claude e o catalogo dos scripts.

Fora: skill de licenca FECHADA (LICENSE.txt com "All rights reserved" ou "license: Proprietary"; detectado sozinho) e as
internas do claude-mem (so servem a ele). As de documentos da Anthropic sao Apache-2.0 e entram. Skills de
terceiros mantem a licenca delas: revisar antes de publicar o repositorio. Do script entra so o CABECALHO (uso, o que faz,
desfazer), nunca o codigo.
"""
import os
import pathlib
import re

from . import privacidade

HOME = pathlib.Path.home()
P = HOME / "Projetos"
CASA = P / "Android Embeeded"
PLUGINS = HOME / ".claude/plugins/cache"
PLUGINS_FORA = {"thedotmack"}  # claude-mem: so serve a ele mesmo
HERMES = HOME / ".hermes/skills"
AGENTES = HOME / ".claude/agents"
PASTAS_SCRIPTS = [
    ("android-embeeded", CASA / "scripts"), ("android-root", CASA / "scripts/root"),
    ("celular-kit", CASA / "scripts/celular-kit/bin"), ("parise-linux", P / "parise-linux/scripts"),
    ("univo-windows", P / "univo-windows/bin"), ("univo-sync", P / "univo-sync/scripts"),
    ("kit-ia-professor", P / "kit-ia-professor"), ("comandos-do-pc", HOME / ".local/bin"),
]
EXTENSOES = (".py", ".sh", ".ps1", ".cmd", ".bat")
COMENTARIO = ("#", "//", "REM ", "rem ", "::", "<#", '"""', "'''")


def _san(s):
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")


def licenca_fechada(skill_md):
    """True se a skill tem licenca fechada (nao entra no saber, regra revisada em 06/12/2026)."""
    lic = skill_md.parent / "LICENSE.txt"
    try:
        if lic.is_file() and "all rights reserved" in lic.read_text(encoding="utf-8", errors="replace")[:600].lower():
            return True
        cab = skill_md.read_text(encoding="utf-8", errors="replace")[:1500].lower()
    except OSError:
        return True
    return "license: proprietary" in cab


def fontes_plugins():
    melhores = {}
    for arq in PLUGINS.glob("*/*/*/skills/*/SKILL.md"):
        merc, plugin = arq.relative_to(PLUGINS).parts[:2]
        if merc in PLUGINS_FORA or licenca_fechada(arq):
            continue
        nome = "skill-plugin-" + _san(f"{plugin}-{arq.parent.name}")
        if nome not in melhores or arq.stat().st_mtime > melhores[nome].stat().st_mtime:
            melhores[nome] = arq  # a versao mais nova do mesmo plugin
    return [(a, n) for n, a in sorted(melhores.items())]


def fontes_hermes():
    saida = []
    for a in sorted(HERMES.rglob("SKILL.md")):
        partes = a.relative_to(HERMES).parts[:-1]
        if partes and not any(x.startswith(".") for x in partes) and not licenca_fechada(a):
            saida.append((a, "skill-hermes-" + _san("-".join(partes))))
    return saida


def fontes_agentes():
    return [(a, "agente-" + _san(a.stem)) for a in sorted(AGENTES.glob("*.md"))]


def cabecalho(arq, maximo=8):
    """As primeiras linhas de comentario do script (depois do #!), juntas e cortadas; nunca o codigo."""
    saida = []
    try:
        with arq.open(encoding="utf-8", errors="replace") as f:
            for i, linha in enumerate(f):
                s = linha.strip()
                if i == 0 and s.startswith("#!"):
                    continue
                if s.startswith(COMENTARIO):
                    texto = s.lstrip("#/:<").strip().strip("\"'").strip()
                    if texto.lower().startswith(("-*-", "coding", "requires")):
                        continue
                    if texto:
                        saida.append(texto)
                elif s and saida:
                    break
                elif i > 6:
                    break
                if len(saida) >= maximo:
                    break
    except OSError:
        return ""
    return " ".join(saida)[:600]


def catalogo_scripts(pasta_saida):
    """Gera saber/scripts-<projeto>.md (nome + cabecalho de cada script). Devolve os nomes gerados."""
    feitos = []
    for proj, pasta in PASTAS_SCRIPTS:
        if not pasta.is_dir():
            continue
        itens = []
        for arq in sorted(pasta.iterdir()):
            executavel = not arq.suffix and os.access(arq, os.X_OK)
            if not arq.is_file() or not (arq.suffix in EXTENSOES or executavel):
                continue
            if ".antes" in arq.name or arq.name.startswith(("RB_", ".")) or ".bak" in arq.name:
                continue
            itens.append(f"- `{arq.name}`: {privacidade.ocultar(cabecalho(arq)) or '(sem cabecalho)'}")
        if itens:
            nome = f"scripts-{proj}"
            (pathlib.Path(pasta_saida) / f"{nome}.md").write_text(
                f"<!-- saber do univo-core: catalogo gerado dos scripts de {pasta}; refaca com: univo saber importar -->\n"
                f"# Scripts: {proj}\nPasta: `{pasta}`. Rode em SIMULACAO primeiro (sem flag); `--aplicar`/`--remover` executam.\n\n"
                + "\n".join(itens) + "\n", encoding="utf-8")
            feitos.append(nome)
    return feitos
