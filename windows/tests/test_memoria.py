"""Testes do bin/memoria.py em pastas temporarias (nunca a memoria real nem a casa-mae de verdade)."""
import importlib.util
import pathlib

import pytest

SCRIPT = pathlib.Path(__file__).resolve().parent.parent / "bin" / "memoria.py"


@pytest.fixture
def mem(tmp_path, monkeypatch):
    casa = tmp_path / "casa"
    (casa / "memoria").mkdir(parents=True)
    (casa / "CLAUDE.md").write_text("# Regras\nO OBS fica no estudio. Fale com rafa@exemplo.com.\n", encoding="utf-8")
    (casa / "memoria" / "ADGUARD-PC.md").write_text("# AdGuard\nO DNS do painel fica em automatico.\n", encoding="utf-8")
    (casa / "memoria" / "ANTIVIRUS.md").write_text("# Antivirus\nchave: " + "nvapi-" + "ABCDEFGHIJKLMNOPQRSTUV\n", encoding="utf-8")
    monkeypatch.setenv("MEMORIA_DIR", str(tmp_path / "mem"))
    monkeypatch.setenv("UNIVO_CASA_MAE", str(casa))
    monkeypatch.setenv("LOCALAPPDATA", str(tmp_path / "local"))
    spec = importlib.util.spec_from_file_location("memoria_mw", SCRIPT)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    m.inventario = lambda: "## Programas instalados (1)\n- OBS Studio 31"
    m.casa = casa
    return m


def test_lembrar_buscar_e_esquecer(mem, capsys):
    assert mem.lembrar("impressora", "a HP da sala usa o driver universal") == 0
    mem.buscar("impressora driver")
    assert "impressora" in capsys.readouterr().out
    assert mem.esquecer("impressora", "driver universal") == 0
    assert "driver universal" not in (mem.TOPICOS / "impressora.md").read_text(encoding="utf-8")
    assert "driver universal" in (mem.LIXEIRA / "impressora.md").read_text(encoding="utf-8")


@pytest.mark.parametrize("fato", ["minha senha: abc12345", "chave sk-or-v1-abcdefghijklmnop", "fale com rafa@exemplo.com",
                                  "CPF 123.456.789-09", "notas dos alunos do 2A"])
def test_recusa_dado_sensivel(mem, fato):
    with pytest.raises(SystemExit):
        mem.lembrar("teste", fato)
    assert not (mem.TOPICOS / "teste.md").exists()


def test_nao_guarda_em_topico_gerado(mem):
    for nome in ("doc-claude", "pc-inventario"):
        with pytest.raises(SystemExit):
            mem.lembrar(nome, "qualquer coisa")


def test_topico_invalido(mem):
    with pytest.raises(SystemExit):
        mem.lembrar("../fora", "x")


def test_atualizar_traz_docs_pula_chave_e_mascara_email(mem):
    assert mem.atualizar() == 0
    nomes = {p.stem for p in mem.TOPICOS.glob("*.md")}
    assert {"doc-claude", "doc-adguard-pc", "pc-inventario"} <= nomes
    assert "doc-antivirus" not in nomes  # tem chave de verdade
    claude = (mem.TOPICOS / "doc-claude.md").read_text(encoding="utf-8")
    assert "rafa@exemplo.com" not in claude and "(e-mail)" in claude


def test_atualizar_mantem_o_aprendido_no_topico_gerado(mem):
    mem.atualizar()
    arq = mem.TOPICOS / "doc-adguard-pc.md"
    arq.write_text(arq.read_text(encoding="utf-8") + "\n## Aprendido\n- 2026-11-05: o Rafael prefere o DNS automatico\n",
                   encoding="utf-8")
    mem.atualizar()
    assert "prefere o DNS automatico" in arq.read_text(encoding="utf-8")


def test_documento_que_saiu_vai_para_a_lixeira(mem):
    mem.atualizar()
    (mem.casa / "memoria" / "ADGUARD-PC.md").unlink()
    mem.atualizar()
    assert not (mem.TOPICOS / "doc-adguard-pc.md").exists()
    assert (mem.LIXEIRA / "doc-adguard-pc.md").exists()


def test_status_e_topicos(mem, capsys):
    mem.atualizar()
    mem.status()
    mem.topicos()
    out = capsys.readouterr().out
    assert "trechos no indice" in out and "pc-inventario" in out
