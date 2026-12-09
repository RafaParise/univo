"""Testes do bin/projetos.py com projetos falsos em pastas temporarias (nunca os projetos de verdade nem o indice real)."""
import importlib.util
import pathlib
import subprocess

import pytest

SCRIPT = pathlib.Path(__file__).resolve().parent.parent / "bin" / "projetos.py"


def _git(pasta, *args):
    subprocess.run(["git", "-C", str(pasta)] + list(args), check=True, capture_output=True)


@pytest.fixture
def pj(tmp_path, monkeypatch):
    monkeypatch.setenv("PROJETOS_DIR", str(tmp_path / "base"))
    monkeypatch.setenv("PROJETOS_COPIAS", str(tmp_path / "copias"))
    spec = importlib.util.spec_from_file_location("projetos_mw", SCRIPT)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    repo = tmp_path / "jogo"
    (repo / "servidor").mkdir(parents=True)
    (repo / "jogos").mkdir()
    (repo / "CLAUDE.md").write_text("# Regras do jogo\nNunca apagar save.\n", encoding="utf-8")
    (repo / "servidor" / "motor.py").write_text('"""Motor do jogo: liga o Vulkan."""\n\ndef conferir_vulkan():\n    return True\n'
                                                 "SENHA = 'abcdefghijklmnopqrstuvwx'\n# fale com fulano@exemplo.com\n",
                                                 encoding="utf-8")
    (repo / "servidor" / "logo.png").write_bytes(b"\x89PNG\0\0binario")
    (repo / "jogos" / "rom.sfc").write_bytes(b"\0" * 10)
    (repo / ".gitignore").write_text("jogos/\n", encoding="utf-8")
    (repo / "alunos").mkdir()
    (repo / "alunos" / "turma.md").write_text("Notas da turma\n", encoding="utf-8")
    _git(repo, "init", "-q", "-b", "main")
    _git(repo, "-c", "user.email=t@t", "-c", "user.name=t", "add", ".")
    _git(repo, "-c", "user.email=t@t", "-c", "user.name=t", "commit", "-q", "-m", "inicio")
    solta = tmp_path / "solta"
    solta.mkdir()
    (solta / "LEIA-ME.md").write_text("# Kit solto\nUse o combo rapido.\n", encoding="utf-8")
    m.REGISTRO = [
        {"id": "jogo", "nome": "Jogo", "pasta": str(repo), "publico": True, "o_que": "Um jogo de teste.", "comecar": ["CLAUDE.md"],
         "fora": [], "comandos": {"estado": ["git", "status", "--short"]}, "limites": ["Nunca apagar save."]},
        {"id": "solta", "nome": "Solta", "pasta": str(solta), "publico": False, "o_que": "Pasta sem git.", "comecar": ["LEIA-ME.md"],
         "fora": [], "comandos": {}, "limites": ["So ler."]},
    ]
    m.indexar(saida=lambda *_: None)
    m.repo, m.solta = repo, solta
    return m


def test_indexa_so_o_texto_que_o_git_acompanha(pj):
    con = pj._conectar()
    caminhos = {c for (c,) in con.execute("SELECT caminho FROM arquivos WHERE projeto='jogo'")}
    con.close()
    assert caminhos == {"CLAUDE.md", "servidor/motor.py", ".gitignore"}     # sem png, sem rom ignorada, sem pasta de aluno


def test_busca_acha_a_linha_e_o_projeto(pj):
    achados = pj.buscar_dados("conferir vulkan")
    assert achados and achados[0]["projeto"] == "jogo" and achados[0]["caminho"] == "servidor/motor.py"
    assert achados[0]["linha"] == 3                              # a linha exata do def, nao o comeco do pedaco
    assert pj.buscar_dados("combo rapido", "solta")[0]["caminho"] == "LEIA-ME.md"


def test_segredo_e_email_nao_entram_nem_na_busca_nem_na_leitura(pj):
    assert pj.buscar_dados("abcdefghijklmnopqrstuvwx") == []
    assert pj.buscar_dados("fulano exemplo") == []
    texto = pj.ler_dados("jogo", "servidor/motor.py")["texto"]
    assert "abcdefghijklmnopqrstuvwx" not in texto and "fulano@" not in texto
    assert texto.count(pj.RETIRADA) == 2 and "    5  " + pj.RETIRADA in texto   # a numeracao das linhas continua a mesma


@pytest.mark.parametrize("caminho", ["../fora.md", "C:/Windows/win.ini", "/etc/passwd", "servidor/logo.png", "jogos/rom.sfc",
                                     "alunos/turma.md", "nao/existe.md"])
def test_leitura_recusa_o_que_nao_e_do_projeto(pj, caminho):
    with pytest.raises(SystemExit):
        pj.ler_dados("jogo", caminho)


def test_leitura_em_fatias(pj):
    d = pj.ler_dados("jogo", "servidor/motor.py", 3, 4)
    assert (d["inicio"], d["fim"]) == (3, 4) and "def conferir_vulkan" in d["texto"]


def test_mapa_tem_limites_regras_e_arquivos(pj):
    mapa = pj.mapa_dados("jogo")
    assert "PUBLICO" in mapa and "Nunca apagar save." in mapa and "Regras do jogo" in mapa
    assert "motor.py (6 linhas): Motor do jogo: liga o Vulkan." in mapa
    assert "git push" in mapa                                    # os limites comuns entram em todo mapa
    assert (pj.MAPAS / "INDICE.md").read_text(encoding="utf-8").count("| jogo |") == 1


def test_reindexar_tira_o_que_saiu_e_pega_o_que_mudou(pj):
    (pj.repo / "servidor" / "motor.py").write_text("def ligar_turbo():\n    pass\n", encoding="utf-8")
    pj.indexar("jogo", saida=lambda *_: None)
    assert pj.buscar_dados("ligar turbo")[0]["caminho"] == "servidor/motor.py"
    assert pj.buscar_dados("conferir vulkan", "jogo") == []


def test_rodar_so_o_comando_liberado(pj):
    with pytest.raises(SystemExit):
        pj.rodar("jogo", "apagar")
    with pytest.raises(SystemExit):
        pj.rodar("solta", "estado")
    assert pj.rodar("jogo", "estado") == 0


def test_copia_de_trabalho_simula_cria_e_entrega(pj, capsys):
    assert pj.trabalhar("jogo", "turbo") == 0 and not (pj.COPIAS / "jogo-turbo").exists()      # sem --aplicar so simula
    with pytest.raises(SystemExit):
        pj.trabalhar("jogo", "Nome Ruim", True)
    with pytest.raises(SystemExit):
        pj.trabalhar("solta", "turbo", True)                                                    # sem git: so ler
    assert pj.trabalhar("jogo", "turbo", True) == 0
    copia = pj.COPIAS / "jogo-turbo"
    (copia / "novo.md").write_text("ideia\n", encoding="utf-8")
    with pytest.raises(SystemExit):
        pj.entregar("jogo-turbo")                                                               # sem commit nao entrega
    _git(copia, "-c", "user.email=t@t", "-c", "user.name=t", "add", "novo.md")
    _git(copia, "-c", "user.email=t@t", "-c", "user.name=t", "commit", "-q", "-m", "ideia nova")
    pj.PEDIDOS = pj.COPIAS.parent / "pedidos"
    assert pj.entregar("jogo-turbo") == 0
    pedido = next(pj.PEDIDOS.glob("*-revisar-jogo-turbo.md")).read_text(encoding="utf-8")
    assert "ideia nova" in pedido and "Univo/turbo" in pedido
    assert not (pj.repo / "novo.md").exists()                                                   # o projeto nao mudou
    assert pj.rodar("jogo", "estado", "jogo-turbo") == 0


def test_busca_refaz_o_indice_velho_sozinha(pj):
    (pj.repo / "servidor" / "novo.py").write_text("def recurso_recente():\n    pass\n", encoding="utf-8")
    subprocess.run(["git", "-C", str(pj.repo), "add", "servidor/novo.py"], check=True, capture_output=True)
    assert pj.buscar_dados("recurso recente") == []                       # indice de agora: nao refaz
    con = pj._conectar()
    con.execute("UPDATE feito SET quando='2000-01-01 00:00'")
    con.commit()
    con.close()
    assert pj.buscar_dados("recurso recente")[0]["caminho"] == "servidor/novo.py"

