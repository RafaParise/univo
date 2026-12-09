"""Testes do bin/contas.py com bancos falsos (nunca o state.db do Hermes, o opencode.db nem o celular de verdade)."""
import importlib.util
import json
import pathlib
import sqlite3
import time

import pytest

SCRIPT = pathlib.Path(__file__).resolve().parent.parent / "bin" / "contas.py"


def banco_hermes(caminho):
    b = sqlite3.connect(caminho)
    b.executescript("CREATE TABLE sessions (id TEXT PRIMARY KEY, model TEXT);"
                    "CREATE TABLE messages (id INTEGER PRIMARY KEY, session_id TEXT, role TEXT, content TEXT,"
                    " tool_calls TEXT, timestamp REAL);")
    b.execute("INSERT INTO sessions VALUES ('s1', 'codigo')")
    agora = time.time()
    b.executemany("INSERT INTO messages (session_id, role, content, tool_calls, timestamp) VALUES (?,?,?,?,?)", [
        ("s1", "user", "abra o bloco de notas", None, agora),
        ("s1", "assistant", "", json.dumps([{"function": {"name": "terminal", "arguments": "{\"cmd\": \"notepad\"}"}}]),
         agora + 1),
        ("s1", "tool", "ok", None, agora + 2),
        ("s1", "assistant", "Abri o Bloco de Notas. chave " + "sk-" + "ABCDEFGHIJKLMNOPQRSTUVWX", None, agora + 3),
    ])
    b.commit()
    b.close()


@pytest.fixture
def contas(tmp_path, monkeypatch):
    casa = tmp_path / "casa"
    (casa / "memoria").mkdir(parents=True)
    (casa / "memoria" / "LICOES-UNIVO.md").write_text("# Licoes do celular\n", encoding="utf-8")
    hermes = tmp_path / "state.db"
    banco_hermes(hermes)
    monkeypatch.setenv("CONTAS_DIR", str(tmp_path / "contas"))
    monkeypatch.setenv("CONTAS_HERMES_DB", str(hermes))
    monkeypatch.setenv("CONTAS_OPENCODE_DB", str(tmp_path / "nao-existe.db"))
    monkeypatch.setenv("UNIVO_CASA_MAE", str(casa))
    # 08/12/2026: no Linux a coleta lia as sessoes REAIS do univo-core e a caixa real do celular (testes falhavam)
    monkeypatch.setenv("CONTAS_UNIVO_SESSOES", str(tmp_path / "univo-sessoes-nao-existe"))
    monkeypatch.setenv("CAIXA_CELULAR", str(tmp_path / "caixa-nao-existe"))
    spec = importlib.util.spec_from_file_location("contas_teste", SCRIPT)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    licoes_pc = tmp_path / "LICOES-PC.md"
    licoes_pc.write_text("# Licoes do PC\n", encoding="utf-8")
    m.LICOES = {"hermes": licoes_pc, "qwen": casa / "memoria" / "LICOES-UNIVO.md"}
    m.hermes_db = hermes
    return m


def test_coleta_do_hermes_guarda_o_que_executou_e_esconde_segredo(contas):
    banco = contas.abrir()
    assert contas.coletar(banco)["hermes"] == 2
    linhas = banco.execute("SELECT pedido, resposta, ferramentas FROM respostas ORDER BY quando").fetchall()
    assert linhas[0][0] == "abra o bloco de notas"
    assert "[executou terminal]" in linhas[0][1] and linhas[0][2] == 1     # a ferramenta tambem presta contas
    assert "sk-ABCD" not in linhas[1][1] and "[SEGREDO]" in linhas[1][1]
    assert contas.coletar(banco)["hermes"] == 0                             # nada entra duas vezes


def test_qwen_do_celular_com_ferramenta_e_sem_o_pensamento(contas):
    banco = contas.abrir()
    linhas = [json.dumps({"type": "user", "sessionId": "q1", "uuid": "u1", "timestamp": "2026-11-13T17:53:00Z",
                          "message": {"parts": [{"text": "ligar depuracao sem fio"}]}}),
              json.dumps({"type": "assistant", "sessionId": "q1", "uuid": "a1", "timestamp": "2026-11-13T17:53:19Z",
                          "model": "codigo", "message": {"parts": [
                              {"text": "The user wants...", "thought": True},
                              {"functionCall": {"name": "run_shell_command", "args": {"command": "cel depuracao manter"}}}]}}),
              json.dumps({"type": "assistant", "sessionId": "q1", "uuid": "a2", "timestamp": "2026-11-13T17:53:26Z",
                          "message": {"parts": [{"text": "Depuracao ligada."}]}}),
              "linha quebrada"]
    assert contas.ler_jsonl_qwen(banco, linhas, "arquivo") == 2
    texto = " ".join(r[0] for r in banco.execute("SELECT resposta FROM respostas WHERE agente='qwen'"))
    assert "cel depuracao manter" in texto and "The user wants" not in texto


def test_revisar_grava_licao_no_banco_no_arquivo_e_na_busca(contas, capsys):
    banco = contas.abrir()
    contas.coletar(banco)
    assert "1 conversa" in contas.resumo(banco)
    lid = contas.revisar(banco, "hermes:pc:s1", "parcial", 6, "ERRO: abriu sem conferir | CERTO: confira a janela")
    assert lid == 1
    assert "diario #1" in contas.LICOES["hermes"].read_text(encoding="utf-8")
    assert "nenhuma conversa" in contas.resumo(banco)
    assert contas.buscar_licoes(banco, "conferir janela")[0][0] == 1
    semana = contas.boletim(banco)[0]
    assert semana[0] == "hermes" and semana[2] == 1 and semana[3] == 1 and semana[7] == 1


def test_licao_com_segredo_e_recusada(contas):
    banco = contas.abrir()
    contas.coletar(banco)
    with pytest.raises(SystemExit):
        contas.revisar(banco, "hermes:pc:s1", "erro", 0, "use a chave " + "ghp_" + "ABCDEFGHIJKLMNOPQRSTUVWXYZ")
    with pytest.raises(SystemExit):
        contas.revisar(banco, "hermes:pc:s1", "talvez")
    with pytest.raises(SystemExit):
        contas.revisar(banco, "hermes:pc:nao-existe", "ok")


def test_opencode_vai_para_hermes_e_qwen(contas):
    banco = contas.abrir()
    contas.guardar(banco, "opencode", "pc", "o1", "opencode:pc:m1", time.time(), "x", "pedido", "resposta")
    contas.revisar(banco, "opencode:pc:o1", "erro", 0, "ERRO: agente offline | CERTO: chat offline")
    assert "agente offline" in contas.LICOES["hermes"].read_text(encoding="utf-8")
    assert "agente offline" in contas.LICOES["qwen"].read_text(encoding="utf-8")


def test_arquivar_antigas_tira_do_resumo(contas):
    banco = contas.abrir()
    contas.guardar(banco, "qwen", "celular", "velha", "qwen:v1", time.time() - 10 * 86400, "", "p", "r")
    banco.execute("UPDATE respostas SET estado='antes-do-diario' WHERE quando<?", (time.time() - 86400,))
    assert "nenhuma conversa" in contas.resumo(banco)


def test_alertas_da_telemetria_entram_na_linha_e_somem_sem_coletor(tmp_path):
    import importlib.util, os, stat
    spec = importlib.util.spec_from_file_location("contas_alertas", pathlib.Path(__file__).resolve().parents[1] / "bin" / "contas.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    assert m.alertas_telemetria(tmp_path) == ""
    exe = tmp_path / "bin" / ("univo-tel.exe" if os.name == "nt" else "univo-tel")
    exe.parent.mkdir()
    exe.write_text("#!/bin/sh\necho 'a12: ALERTA: bateria chegou a 2.0%'\necho 'pc: ALERTA: RAM livre do PC chegou a 400 MB'\n")
    exe.chmod(exe.stat().st_mode | stat.S_IEXEC)
    s = m.alertas_telemetria(tmp_path)
    assert "alertas 24 h: a12: ALERTA: bateria chegou a 2.0% | pc: ALERTA" in s


def test_resumo_avisa_entrega_e_pedido_do_celular_sem_revisao(contas, tmp_path):
    """08/12/2026 (P6): o que chegou pela `caixa` sem retorno/<nome>-revisao.md aparece no resumo do comeco de sessao."""
    caixa = tmp_path / "caixa"
    (caixa / "saida").mkdir(parents=True)
    (caixa / "retorno").mkdir()
    (caixa / "saida" / "20261208-0100-feito.md").write_text("x", encoding="utf-8")
    (caixa / "retorno" / "20261208-0100-feito-revisao.md").write_text("x", encoding="utf-8")
    (caixa / "saida" / "20261208-0200-PEDIDO-arena.md").write_text("x", encoding="utf-8")
    assert contas.entregas_sem_revisao(caixa) == ["20261208-0200-PEDIDO-arena.md"]
    contas.CAIXA_CELULAR = caixa
    texto = contas.resumo(contas.abrir())
    assert "1 entrega(s) sem revisao (1 PEDIDO para o Claude)" in texto
    assert contas.entregas_sem_revisao(tmp_path / "nao-existe") == []
