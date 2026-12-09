#!/usr/bin/env python3
"""um.py - o PC e o celular como um so: inventario de tudo e paridade (o que tem em um, tem no outro).

  python3 bin/um.py inventario            refaz docs/INVENTARIO.md: cada script de cada projeto, com a 1a linha do que faz
  python3 bin/um.py paridade              confere a matriz paridade.json nos dois aparelhos (so leitura)
  python3 bin/um.py paridade --gravar     o mesmo, e grava o resultado em docs/PARIDADE.md

So le. Inventario usa so o que o git acompanha (sem dado de aluno, jogo, BIOS ou chave). Serial do celular: ANDROID_SERIAL.
"""
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys

RAIZ = pathlib.Path(__file__).resolve().parent.parent
PROJ = pathlib.Path(os.environ.get("PROJETOS_DIR") or pathlib.Path.home() / "Projetos")
EXT = {".py", ".sh", ".ps1", ".cmd", ".bat", ".js", ".rs"}
SEGREDO = re.compile(r"(senha|token|chave|password|secret)\s*[=:]\s*\S+|[\w.+-]+@[\w-]+\.\w+", re.I)


def roda(cmd, cwd=None, limite=30):
    try:
        r = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, errors="replace", timeout=limite)
        return r.returncode, r.stdout
    except (OSError, subprocess.TimeoutExpired) as e:
        return 99, str(e)


def descricao(p):
    """1a linha de texto do cabecalho (docstring ou comentario)."""
    try:
        linhas = p.read_text(encoding="utf-8-sig", errors="replace").splitlines()[:25]
    except OSError:
        return ""
    for l in linhas:
        l = l.strip()
        if l.startswith("#!") or l.lower().startswith(("@echo", "# -*-", "#requires")):
            continue
        l = re.sub(r'^(//!|///|//|/\*+|<#|#+|rem\b|::|r?"""|\'\'\'|\*)\s*', "", l, flags=re.I).strip(' "*')
        if len(l) > 12 and not re.match(r"(import|from|use|const|set|param|\$|def|fn|mod|let|var)\b", l):
            return SEGREDO.sub("[retirado]", l)[:150].replace("|", "/")
    return ""


def e_script(p, rel):
    if p.suffix.lower() in EXT:
        return True
    if p.suffix or not p.is_file():
        return False
    with p.open("rb") as f:
        return f.read(2) == b"#!"


def inventario():
    total, corpo, resumo = 0, [], []
    for d in sorted(PROJ.iterdir()):
        if not (d / ".git").exists() or d.is_symlink():
            continue
        _, s = roda(["git", "-c", "core.quotepath=false", "ls-files"], cwd=d)
        itens = []
        for rel in s.splitlines():
            p = d / rel
            if "MAPAO" in rel.upper() or "/tests/" in "/" + rel or not p.is_file():
                continue
            if e_script(p, rel):
                itens.append(f"| `{rel}` | {descricao(p)} |")
        if itens:
            total += len(itens)
            resumo.append(f"| {d.name} | {len(itens)} |")
            corpo += [f"\n## {d.name}\n", "| Script | O que faz |", "|---|---|", *itens]
    txt = [f"# Inventario de scripts ({total}; gerado por `bin/um.py inventario` em {datetime.date.today():%d/%m/%Y})", "",
           "Nao editar a mao. Testes ficam de fora. O codigo mora em cada projeto; aqui fica so o mapa.", "",
           "| Projeto | Scripts |", "|---|---|", *resumo, *corpo, ""]
    (RAIZ / "docs" / "INVENTARIO.md").write_text("\n".join(txt), encoding="utf-8")
    print(f"{total} scripts de {len(resumo)} projetos em docs/INVENTARIO.md")
    return 0


def confere(onde, cmd):
    if not cmd:
        return "nao se aplica"
    if onde == "pc":
        cod, _ = roda(["bash", "-c", cmd])
    else:
        assert "'" not in cmd, "sem aspas simples no comando do celular"
        cod, _ = roda(["adb", "shell", f"su -c '{cmd}'"])
        if cod == 99:
            return "sem conexao"
    return "ok" if cod == 0 else "FALTA"


def paridade(gravar):
    itens = json.loads((RAIZ / "paridade.json").read_text(encoding="utf-8"))
    cod, s = roda(["adb", "get-state"])
    cel = cod == 0 and "device" in s
    linhas, falta = [], 0
    for i in itens:
        a = confere("pc", i.get("pc"))
        b = confere("cel", i.get("cel")) if cel else "sem conexao"
        falta += (a == "FALTA") + (b == "FALTA")
        linhas.append(f"| {i['nome']} | {a} | {b} | {i.get('nota', '')} |")
        print(f"{i['nome']:<34} PC: {a:<14} celular: {b}")
    print(f"{falta} falta(s).")
    if gravar:
        (RAIZ / "docs" / "PARIDADE.md").write_text("\n".join(
            [f"# Paridade PC e celular (conferida em {datetime.datetime.now():%d/%m/%Y %H:%M} por `bin/um.py paridade --gravar`)", "",
             "| Funcao | PC | Celular | Nota |", "|---|---|---|---|", *linhas, ""]), encoding="utf-8")
    return 1 if falta else 0


if __name__ == "__main__":
    a = sys.argv[1:]
    if a == ["inventario"]:
        sys.exit(inventario())
    if a[:1] == ["paridade"] and a[1:] in ([], ["--gravar"]):
        sys.exit(paridade(bool(a[1:])))
    print(__doc__)
    sys.exit(2)
