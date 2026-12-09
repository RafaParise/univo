#!/usr/bin/env python3
"""publicar-vitrine.py - monta a vitrine PUBLICA "univo": os Univo (core, windows, telemetria, unificado) num repositorio so.

Fase 5 do roteiro (Android Embeeded/memoria/ROTEIRO-UNIFICACAO-E-RELEASES.md, 09/12/2026). Repositorio novo, SEM o
historico dos privados, so com a lista permitida, as trocas e a varredura da vitrine do android-embedded.

  python3 bin/publicar-vitrine.py              simulacao: o que entraria e a varredura
  python3 bin/publicar-vitrine.py --aplicar    grava em ~/Projetos/univo e faz commit LOCAL

Fica FORA de proposito: saber/ (documentos pessoais redigidos), memoria/, linhas/, caixas de entrada e saida, os
CLAUDE.md (regras pessoais), as skills de terceiros do univo-android (licencas diversas). O kit do celular e o Univo
Chat ja sao publicos no android-embedded. Criar no GitHub e tornar publico: so com o "sim" do Rafael.
"""
import importlib.util
import pathlib
import subprocess
import sys

P = pathlib.Path.home() / "Projetos"
CASA = P / "Android Embeeded"
AQUI = pathlib.Path(__file__).resolve().parent.parent
DESTINO = P / "univo"

# (repositorio, pasta na vitrine, prefixos permitidos)
FONTES = [
    ("univo-core", "core", ["univo/", "bin/", "tests/", "README.md", "LICENSE", "instalar.sh", "replica/arquitetura.md"]),
    ("univo-windows", "windows", ["bin/", "hermes/", "tests/", "README.md", "instalar.ps1", "pedidos/LEIA-ME.md",
                                  ]),  # scripts/salvar.ps1 fica fora: caminho pessoal
    ("univo-telemetria", "telemetria", ["src/", "Cargo.toml", "Cargo.lock", ".cargo/config.toml", "scripts/",
                                        "docs/DESENHO.md", "docs/FORTIGATE-E-SERVIDOR.md", "README.md"]),
    ("univo-unificado", "unificado", ["bin/", "docs/", "tests/", "README.md", "paridade.json", "tema.json"]),
]
FORA = ("/saber/", "memoria/", "CLAUDE.md", "__pycache__", ".pyc")
EXTRA = [("IP_DO_CELULAR", "IP_DO_CELULAR")]
# e-mails INVENTADOS de proposito (testes do mascaramento e nomes de unidade do systemd): nao sao dado de ninguem
FALSOS = ("@escola.br", "@escola.sp.gov.br", "@x.com", "@c.com", "@y.com", "@escola.py", ".service")
TEXTOS = AQUI / "vitrine"   # README.md da vitrine (escrito para o publico)


def _publicar_da_casa():
    spec = importlib.util.spec_from_file_location("publicar", CASA / "scripts" / "publicar.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def lista():
    itens = []
    for repo, pasta, prefixos in FONTES:
        raiz = P / repo
        arquivos = subprocess.run(["git", "ls-files"], cwd=raiz, capture_output=True, text=True, check=True).stdout.split("\n")
        for a in filter(None, arquivos):
            if any(a == p or (p.endswith("/") and a.startswith(p)) for p in prefixos) and not any(f in "/" + a for f in FORA):
                itens.append((raiz / a, f"{pasta}/{a}"))
    for arq in sorted(TEXTOS.rglob("*")):
        if arq.is_file():
            itens.append((arq, str(arq.relative_to(TEXTOS))))
    itens.append((CASA / "memoria" / "publico-root" / "LICENSE", "LICENSE"))
    return itens


def main():
    aplicar = "--aplicar" in sys.argv
    pub = _publicar_da_casa()
    trocas, proibidos = pub.carrega_trocas()
    saida, problemas = [], []
    for origem, rel in lista():
        dados = origem.read_bytes()
        try:
            texto = dados.decode("utf-8")
        except UnicodeDecodeError:
            problemas += [f"{rel}: dado proibido num binario" for p in proibidos if p.encode() in dados]
            saida.append((rel, dados))
            continue
        novo = pub.transforma(texto, trocas + EXTRA)
        problemas += [a for a in pub.achados(rel, novo, proibidos) if not (" e-mail " in a and a.endswith(FALSOS))]
        saida.append((rel, novo.encode("utf-8")))
    print(f"univo: {len(saida)} arquivos")
    if problemas:
        print("RECUSADO:", *problemas[:60], sep="\n  ")
        return 1
    print("Varredura limpa.")
    if not aplicar:
        print("Simulacao. --aplicar grava em", DESTINO, "(commit local).")
        return 0
    DESTINO.mkdir(parents=True, exist_ok=True)
    if not (DESTINO / ".git").is_dir():
        subprocess.run(["git", "init", "-q", "-b", "main"], cwd=DESTINO, check=True)
    nomes = {r for r, _ in saida}
    for velho in DESTINO.rglob("*"):
        if velho.is_file() and ".git" not in velho.relative_to(DESTINO).parts and str(velho.relative_to(DESTINO)) not in nomes:
            velho.unlink()
    for rel, dados in saida:
        alvo = DESTINO / rel
        alvo.parent.mkdir(parents=True, exist_ok=True)
        alvo.write_bytes(dados)
    subprocess.run(["git", "add", "-A"], cwd=DESTINO, check=True)
    r = subprocess.run(["git", "commit", "-q", "-m", "univo: vitrine gerada por univo-core/bin/publicar-vitrine.py"], cwd=DESTINO)
    print("Gravado em", DESTINO, "(commit local)" if r.returncode == 0 else "(nada mudou)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
