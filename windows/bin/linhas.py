#!/usr/bin/env python3
"""linhas - as 3 linhas de trabalho de cada projeto do Rafael (pedido dele, 13/11/2026).

Em todo projeto, novo ou existente, trabalham tres: o Claude Code (o treinador), o univo-windows (Hermes, no PC) e o
univo-android (Qwen, no celular). Cada um tem a SUA linha: o que faz em paralelo, conforme o que sabe e pode, sem
esperar o outro. Juntam-se no mesmo proposito pelas entregas: o Claude revisa tudo (diario contas.py) e ensina (aulas.py).

  python linhas.py listar                 projetos com e sem linhas (os sem linhas o Claude escreve na hora)
  python linhas.py mostrar ID             as 3 linhas de um projeto
  python linhas.py novo ID "nome" PASTA   cria o arquivo de um projeto novo a partir do modelo (o Claude completa)

Os arquivos ficam em linhas\\ID.md (este projeto, privado) e vao para a memoria dos dois Univo como topico
linhas-ID (aulas.py exportar). O registro com os limites de cada projeto continua sendo o do projetos.py.
"""
import pathlib
import sys

AQUI = pathlib.Path(__file__).resolve().parent
PASTA = AQUI.parent / "linhas"
sys.path.insert(0, str(AQUI))

MODELO = """# Linhas de trabalho: {nome} ({id})

Pasta: `{pasta}`. Limites e comandos liberados: `python projetos.py limites {id}`.
As tres linhas andam em paralelo; nenhuma espera a outra. O que uma entrega, o Claude revisa (diario) e vira aula.

## Claude Code (treinador)
- Decisoes, arquitetura, codigo do projeto, seguranca, o que e irreversivel, commits e publicacao.
- Revisa as entregas dos dois Univo e escreve as licoes.

## univo-windows (Hermes, no PC)
- (o Claude completa: o que este projeto precisa que o PC faca sozinho)
- Escreve so na copia de trabalho (`projetos.py trabalhar {id} TAREFA`) e entrega (`projetos.py entregar`).

## univo-android (Qwen, no celular)
- (o Claude completa: o que o celular faz por este projeto)
- Le o projeto pela ponte (`projetos_*`) ou pelos mapas da `memoria`; mudanca vira PEDIDO (`caixa pedido`).

## Quando passar para o Claude Code
Arquitetura, seguranca, irreversivel, conta/senha/aluno, erro repetido ou duvida depois de conferir.
"""


def ids_do_registro():
    try:
        import projetos
        return [(p["id"], p["nome"], str(p["pasta"])) for p in projetos.REGISTRO]
    except Exception:  # noqa: BLE001
        return []


def principal(argv):
    if not argv or argv[0] not in ("listar", "mostrar", "novo"):
        print(__doc__)
        return 2
    PASTA.mkdir(exist_ok=True)
    if argv[0] == "listar":
        conhecidos = {pid for pid, _, _ in ids_do_registro()}
        for pid, nome, pasta in ids_do_registro():
            print("%-22s %-5s %s" % (pid, "ok" if (PASTA / ("%s.md" % pid)).exists() else "FALTA", nome))
        for arq in sorted(PASTA.glob("*.md")):
            if arq.stem not in conhecidos:
                print("%-22s %-5s (fora do registro do projetos.py)" % (arq.stem, "ok"))
    elif argv[0] == "mostrar":
        print((PASTA / ("%s.md" % argv[1])).read_text(encoding="utf-8"))
    elif argv[0] == "novo":
        pid, nome, pasta = argv[1], argv[2], argv[3]
        alvo = PASTA / ("%s.md" % pid)
        if alvo.exists():
            print("ja existe: %s" % alvo)
            return 1
        alvo.write_text(MODELO.format(id=pid, nome=nome, pasta=pasta), encoding="utf-8")
        print("criado: %s (complete as linhas do Hermes e do Qwen)" % alvo)
    return 0


if __name__ == "__main__":
    sys.exit(principal(sys.argv[1:]))
