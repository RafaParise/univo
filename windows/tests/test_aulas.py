"""Testes do bin/aulas.py com registros falsos (nunca as sessoes de verdade do Claude Code nem o celular)."""
import importlib.util
import json
import pathlib
import sys

import pytest

BIN = pathlib.Path(__file__).resolve().parent.parent / "bin"


def linha(tipo, uuid, conteudo, quando="2026-11-13T15:00:00Z", **extra):
    d = {"type": tipo, "uuid": uuid, "sessionId": "s1", "timestamp": quando, "message": {"content": conteudo}}
    d.update(extra)
    return json.dumps(d, ensure_ascii=False)


@pytest.fixture
def aulas(tmp_path, monkeypatch):
    monkeypatch.setenv("CONTAS_DIR", str(tmp_path / "contas"))
    monkeypatch.setenv("CONTAS_HERMES_DB", str(tmp_path / "nao-existe.db"))
    monkeypatch.setenv("CONTAS_OPENCODE_DB", str(tmp_path / "nao-existe2.db"))
    monkeypatch.setenv("AULAS_REGISTROS", str(tmp_path / "projects"))
    monkeypatch.setenv("MEMORIA_DIR", str(tmp_path / "memoria"))
    sys.modules.pop("contas", None)                # o aulas.py importa o contas pelo nome: carrega com as pastas falsas
    spec = importlib.util.spec_from_file_location("aulas_teste", BIN / "aulas.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    yield m
    sys.modules.pop("contas", None)


def test_protege_esconde_segredo_email_e_descarta_dado_de_aluno(aulas):
    assert "[OCULTO]" in aulas.protege("chave sk-ABCDEFGHIJKLMNOPQRST", 100)
    assert "@" not in aulas.protege("mande para fulano@escola.sp.gov.br", 100)
    assert aulas.protege("abra o MAPAO_2C.xlsx", 100) == ""
    assert aulas.protege("x" * 50, 10).endswith("[...cortado]")


def test_pedido_de_verdade_ignora_lembrete_saida_e_resumo(aulas):
    assert aulas.pedido_de_verdade("<system-reminder>oi</system-reminder>arrume o teste") == "arrume o teste"
    assert aulas.pedido_de_verdade([{"type": "tool_result", "content": "saida"}]) == ""
    assert aulas.pedido_de_verdade("This session is being continued from...") == ""


def test_passo_da_ferramenta_guarda_o_que_fez_sem_a_saida(aulas):
    tipo, texto = aulas.passo_da_ferramenta({"name": "Bash", "input": {"command": "git status", "description": "estado"}})
    assert tipo == "comando" and "git status" in texto and "estado" in texto
    tipo, texto = aulas.passo_da_ferramenta({"name": "Edit", "input": {"file_path": "a.py", "old_string": "x", "new_string": "y"}})
    assert tipo == "codigo" and "a.py" in texto


def test_importa_so_o_novo_e_exporta_topico_com_as_linhas(aulas, tmp_path, monkeypatch):
    pasta = tmp_path / "projects" / "C--Projetos-exemplo"
    pasta.mkdir(parents=True)
    arq = pasta / "s1.jsonl"
    arq.write_text("\n".join([
        linha("user", "u1", "rode os testes"),
        linha("assistant", "a1", [{"type": "tool_use", "name": "Bash", "input": {"command": "pytest -q"}},
                                  {"type": "text", "text": "Os 10 testes passaram."}]),
        linha("assistant", "a2", [{"type": "text", "text": "rascunho do agente"}], isSidechain=True),
    ]) + "\n", encoding="utf-8")
    banco = aulas.abrir()
    assert aulas.importar(banco) == 3                 # pedido, comando e explicacao (o subagente fica de fora)
    assert aulas.importar(banco) == 0                 # nada entra duas vezes
    with open(arq, "a", encoding="utf-8") as f:
        f.write(linha("user", "u2", "agora o commit") + "\n")
    assert aulas.importar(banco) == 1                 # so o que entrou depois
    linhas = tmp_path / "linhas"
    linhas.mkdir()
    (linhas / "exemplo.md").write_text("# Linhas de trabalho: exemplo\n", encoding="utf-8")
    monkeypatch.setattr(aulas, "__file__", str(tmp_path / "bin" / "aulas.py"))
    topicos = aulas.topicos(banco)
    assert "claude-exemplo" in topicos and "pytest -q" in topicos["claude-exemplo"]
    assert topicos["linhas-exemplo"].startswith("# Linhas de trabalho")


# 30/11/2026: formatos de senha que passavam e o mesmo projeto nos dois sistemas
def test_cpf_rg_e_telefone_sem_formatacao_sao_ocultados(aulas):
    """06/12/2026: o Rafael digitou CPF, RG e celular so com numeros e passaram para o Univo (numeros inventados aqui)."""
    p = aulas.protege
    for texto, segredo in [("4 - CPF: 12345678909 RG: 123456789 - 5", "12345678909"),
                           ("4 - CPF: 12345678909 RG: 123456789 - 5", "123456789"),
                           ("cpf 123.456.789-09", "123.456.789-09"),
                           ("- RG: 12.345.678-9", "12.345.678-9"),
                           ("RG 12.345.678-X", "12.345.678-X"),
                           ("5 - 11987654321 (Mesmo numero)", "11987654321"),
                           ("Telefone/WhatsApp: (11) 98765-4321", "98765-4321"),
                           ("ligue 11 98765-4321", "98765-4321"),
                           ('grep -E "12345678909|123456789|11987654321"', "123456789"),
                           # 06/12 ~19:50: so PEDACOS dos numeros num grep (numeros inventados)
                           ('grep -n -E "321|98123|87654" arquivo.md', "98123"),
                           # 06/12: escrito em regex de busca (com barra de escape) e celular sem DDD
                           (r'grep -E "123\.456\.789|12\.345\.678-9|98765-4321"', r"123\.456\.789"),
                           (r'grep -E "123\.456\.789|12\.345\.678-9|98765-4321"', r"12\.345\.678"),
                           (r'grep -E "123\.456\.789|12\.345\.678-9|98765-4321"', "98765-4321")]:
        assert segredo not in p(texto, 300), texto
    # o que NAO e dado pessoal continua: telefone fixo publico de orgao e numeros curtos
    assert "(13) 3569-2719" in p("NIT (13) 3569-2719", 300)
    assert "versao 2026" in p("versao 2026", 300)
    assert "192.168.100.20" in p("ip 192.168.100.20", 300)  # IP de rede local nao e documento


def test_senha_entre_crases_e_com_texto_antes_dos_dois_pontos_e_ocultada():
    import aulas
    for texto in ("entre com a senha `Ab12cd34ef`", "Senha do Omniroute: Ab12cd34ef"):
        for regra in aulas.OCULTAR:
            texto = regra.sub("[OCULTO]", texto)
        assert "Ab12cd34ef" not in texto


def test_windows_e_linux_viram_o_mesmo_topico():
    import aulas
    nomes = {aulas.nome_do_topico(p) for p in ("C--Projetos-Windows-10-Embeeded",
                                              "-var-home-RafaParise--rea-de-trabalho-Projetos-Windows-10-Embeeded")}
    assert nomes == {"claude-windows-10-embeeded"}


def test_segredo_guardado_no_pc_e_ocultado_em_qualquer_frase(tmp_path, monkeypatch):
    import aulas
    unico = tmp_path / "senha-painel.txt"
    unico.write_text("Zx9fakeValor77\n", encoding="utf-8")
    env = tmp_path / "x.env"
    env.write_text("# c\nAPI_KEY='valorDeChave123'\nURL=http://exemplo.local/abc\n", encoding="utf-8")
    monkeypatch.setattr(aulas, "ARQUIVOS_DE_SEGREDO", [unico, env, tmp_path / "nao-existe"])
    texto = aulas.oculta_conhecidos("a nova e `Zx9fakeValor77`; valorDeChave123; http://exemplo.local/abc")
    assert "Zx9fake" not in texto and "valorDeChave123" not in texto and "exemplo.local/abc" in texto


def test_dado_de_saude_nao_vira_aula_e_o_turno_inteiro_sai(aulas):
    """08/12/2026: a condicao da visao do Rafael foi parar nas aulas e no celular (LGPD: dado sensivel)."""
    assert aulas.protege("tenho visao monocular e estrabismo", 100) == ""
    assert aulas.protege("grau de olho 2,50", 100) == ""
    assert aulas.protege("o laudo precisa da acuidade e da campimetria", 100) == ""
    assert aulas.protege("arrume o icone do Mercado Pago", 100) != ""
    banco = aulas.abrir()
    for i, (turno, texto) in enumerate((("t1", "pedido sobre a carteirinha de PCD"), ("t1", "resposta sem palavra"),
                                        ("t2", "icone novo do ARENA"))):
        cur = banco.execute("INSERT INTO aulas (chave, projeto, sessao, turno, quando, tipo, texto) VALUES (?,?,?,?,?,?,?)",
                            ("k%d" % i, "p", "s", turno, 1.0, "pedido", texto))
        banco.execute("INSERT INTO aulas_busca (rowid, texto, tipo, projeto) VALUES (?,?,?,?)", (cur.lastrowid, texto, "pedido", "p"))
    banco.commit()
    assert aulas.purgar(banco) == 2
    assert [r[0] for r in banco.execute("SELECT texto FROM aulas")] == ["icone novo do ARENA"]
    assert banco.execute("SELECT COUNT(*) FROM aulas_busca WHERE aulas_busca MATCH 'carteirinha'").fetchone()[0] == 0
