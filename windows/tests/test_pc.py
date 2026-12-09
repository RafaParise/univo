"""Testes do bin/pc.py com o Windows FALSO: nenhum PowerShell, winget, powercfg ou janela de verdade e tocado."""
import importlib.util
import json
import os
import pathlib
import time

import pytest

SCRIPT = pathlib.Path(__file__).resolve().parent.parent / "bin" / "pc.py"


class R:
    def __init__(self, rc=0, out=""):
        self.returncode, self.stdout, self.stderr = rc, out, ""


@pytest.fixture
def pc(tmp_path):
    spec = importlib.util.spec_from_file_location("pc", SCRIPT)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    m.ESTADO_DIR = tmp_path / "estado"
    m.chamadas, m.ps_feitos, m.abertos = [], [], []
    m.respostas = {}
    m.plano = ["381b4222-f694-41f0-9685-ff5bb260df2e", "Equilibrado"]

    def roda(cmd, **kw):
        m.chamadas.append(cmd)
        if cmd[:2] == ["powercfg", "/getactivescheme"]:
            return R(0, "GUID do Esquema de Energia: %s  (%s)" % tuple(m.plano))
        if cmd[:2] == ["powercfg", "/setactive"]:
            m.plano = [cmd[2], {v: k for k, v in m.ENERGIA.items()}.get(cmd[2], "Antigo")]
            return R(0)
        if cmd[:2] == ["winget", "show"]:
            return R(0, "Encontrado VLC media player [VideoLAN.VLC]\nVersao: 3.0.21\nEditor: VideoLAN\n")
        return R(0)
    m._roda = roda

    def ps_json(script, dados=None):
        m.ps_feitos.append((script, dados))
        for chave, valor in m.respostas.items():
            if chave in script:
                return valor
        return {"ok": True, "feito": "apertado"}
    m.ps_json = ps_json
    m._abre = m.abertos.append
    return m


LEITURA = {"hwnd": 42, "janela": "Configuracoes", "itens": [
    {"tipo": "ListItem", "nome": "Bluetooth e dispositivos", "ativo": True, "senha": False},
    {"tipo": "Button", "nome": "Desinstalar", "ativo": True, "senha": False},
    {"tipo": "Edit", "nome": "Senha", "ativo": True, "senha": True},
    {"tipo": "Edit", "nome": "Caixa de pesquisa", "ativo": True, "senha": False},
    {"tipo": "Button", "nome": "Bluetooth", "ativo": True, "senha": False}]}


def lido(pc):
    pc.guarda("leitura", LEITURA)


def acoes(pc):
    return [d for s, d in pc.ps_feitos if s is pc.PS_ACAO]


@pytest.mark.parametrize("nome", ["Desinstalar", "Excluir arquivo", "Esvaziar Lixeira", "Sair da conta", "Desligar",
                                  "Reiniciar agora", "Comprar", "Pagar com Pix", "Remover dispositivo", "Uninstall",
                                  "Redefinir este PC", "Restaurar padrões", "Shut down", "Sign out"])
def test_botao_sem_volta_e_perigo(pc, nome):
    assert pc.PERIGO.search(pc.limpo(nome))


@pytest.mark.parametrize("nome", ["Fechar Configurações", "Bluetooth e dispositivos", "Abrir", "Disco removível",
                                  "Minimizar", "Rede e Internet", "Salvar"])
def test_botao_comum_nao_e_perigo(pc, nome):
    assert not pc.PERIGO.search(pc.limpo(nome))


def test_escolhe_pelo_numero_e_pelo_texto_igual_antes_de_contem(pc):
    itens = LEITURA["itens"]
    assert pc.escolhe(itens, "1")[0] == 0
    assert pc.escolhe(itens, "bluetooth")[0] == 4  # igual vence "contem" (o item 1 so contem)
    assert pc.escolhe(itens, "dispositivos")[0] == 0
    assert pc.escolhe(itens, "9") is None and pc.escolhe(itens, "zzz") is None


def test_tocar_sem_ler_antes_nao_faz_nada(pc):
    assert pc.main(["tocar", "1"]) == 2 and acoes(pc) == []


def test_tocar_recusa_botao_sem_volta(pc, capsys):
    lido(pc)
    assert pc.main(["tocar", "Desinstalar"]) == 3
    assert acoes(pc) == [] and "RECUSADO" in capsys.readouterr().out


def test_tocar_manda_indice_e_nome_para_conferir(pc):
    lido(pc)
    assert pc.main(["tocar", "1"]) == 0
    assert acoes(pc) == [{"hwnd": 42, "indice": 0, "nome": "Bluetooth e dispositivos", "texto": None}]


def test_janela_mudou_nao_aperta(pc, capsys):
    lido(pc)
    pc.respostas["$j = Janela; $i = Itens $j; $k"] = {"ok": False, "motivo": "a janela mudou: leia de novo"}
    assert pc.main(["tocar", "1"]) == 1 and "mudou" in capsys.readouterr().out


def test_digitar_recusa_senha_sem_chamar_o_windows(pc):
    lido(pc)
    assert pc.main(["digitar", "3", "abc"]) == 3 and acoes(pc) == []


def test_texto_vai_como_dado_e_nunca_no_script(pc):
    lido(pc)
    perigoso = "'; Remove-Item C:\\ -Recurse; '"
    assert pc.main(["digitar", "4", perigoso]) == 0
    (script, dados), = [(s, d) for s, d in pc.ps_feitos if s is pc.PS_ACAO]
    assert dados["texto"] == perigoso and perigoso not in script


def test_ler_mascara_email_e_guarda_a_janela(pc, capsys):
    pc.respostas["$j = Janela; $i = Itens $j\nConvertTo"] = {"janela": "Conta de rafa@exemplo.com", "itens": [
        {"tipo": "Button", "nome": "Rafael rafa@exemplo.com", "ativo": True, "senha": False}]}
    pc.respostas["RootElement"] = [{"hwnd": 7, "nome": "Conta de rafa@exemplo.com", "processo": "x"}]
    assert pc.main(["ler", "conta"]) == 0
    saida = capsys.readouterr().out
    assert "@" not in saida and "(e-mail)" in saida
    assert pc.le("leitura")["hwnd"] == 7


def test_tecla_desconhecida_e_recusada(pc):
    lido(pc)
    assert pc.main(["tecla", "alt+f4"]) == 2


def test_tecla_vai_para_a_janela_lida(pc):
    lido(pc)
    pc.respostas["SendKeys]::SendWait($A.tecla)"] = {"ok": True}
    assert pc.main(["tecla", "enter"]) == 0
    assert pc.ps_feitos[-1][1] == {"hwnd": 42, "tecla": "{ENTER}"}


def test_quando_de_passa_para_amanha_se_ja_passou():
    spec = importlib.util.spec_from_file_location("pc2", SCRIPT)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    agora = time.strptime("2026-11-05 17:00", "%Y-%m-%d %H:%M")
    assert m.quando_de("18:30", agora) == "2026-11-05 18:30"
    assert m.quando_de("07:00", agora) == "2026-11-06 07:00"
    assert m.quando_de("25:00", agora) is None and m.quando_de("x", agora) is None


def test_lembrete_simula_sem_aplicar(pc):
    assert pc.main(["lembrete", "07:30", "beber", "agua"]) == 0
    assert pc.ps_feitos == []


def test_lembrete_aplicado_tem_prefixo_e_texto_como_dado(pc):
    assert pc.main(["lembrete", "07:30", "beber", "agua", "--aplicar"]) == 0
    (script, dados), = pc.ps_feitos
    assert dados["nome"].startswith("Univo-lembrete-") and dados["texto"] == "beber agua"
    assert "beber agua" not in script


def test_lembrete_apagar_so_tarefa_do_univo(pc):
    assert pc.main(["lembrete-apagar", "OneDrive Update"]) == 2
    assert pc.main(["lembrete-apagar", "Univo-x;calc"]) == 2
    assert pc.ps_feitos == []
    pc.respostas["Unregister-ScheduledTask"] = {"tinha": True}
    assert pc.main(["lembrete-apagar", "Univo-lembrete-20261106-0730"]) == 0


def test_energia_simula_aplica_e_volta(pc):
    assert pc.main(["energia", "economia"]) == 0
    assert not any(c[:2] == ["powercfg", "/setactive"] for c in pc.chamadas)
    assert pc.main(["energia", "economia", "--aplicar"]) == 0
    assert pc.plano[0] == pc.ENERGIA["economia"]
    assert pc.main(["energia", "voltar", "--aplicar"]) == 0
    assert pc.plano[0] == "381b4222-f694-41f0-9685-ff5bb260df2e"


def test_energia_recusada_pelo_windows_avisa(pc, capsys):
    antigo = pc._roda

    def nega(cmd, **kw):
        if cmd[:2] == ["powercfg", "/setactive"]:
            return R(1)
        return antigo(cmd, **kw)
    pc._roda = nega
    assert pc.main(["energia", "desempenho", "--aplicar"]) == 1 and "Nada mudou" in capsys.readouterr().out


def test_instalar_valida_o_id_e_so_usuario(pc):
    assert pc.main(["instalar", "vlc;calc"]) == 2
    assert pc.main(["instalar", "VideoLAN.VLC"]) == 0
    assert not any(c[:2] == ["winget", "install"] for c in pc.chamadas)
    assert pc.main(["instalar", "VideoLAN.VLC", "--aplicar"]) == 0
    (inst,) = [c for c in pc.chamadas if c[:2] == ["winget", "install"]]
    assert "--scope" in inst and inst[inst.index("--scope") + 1] == "user"


def test_abrir_tela_conhecida_e_recusa_desconhecida(pc):
    assert pc.main(["abrir", "bluetooth"]) == 0 and pc.abertos == ["ms-settings:bluetooth"]
    assert pc.main(["abrir", "regedit"]) == 2 and len(pc.abertos) == 1


def test_volume_manda_n_toques(pc):
    pc.ps = lambda s, d=None: pc.ps_feitos.append((s, d)) or (0, "", "")
    assert pc.main(["volume", "mais", "3"]) == 0
    assert pc.ps_feitos[-1][1] == {"n": 3, "c": 175}
    assert pc.main(["volume", "alto"]) == 2


def test_apps_filtra(pc, capsys):
    pc._programas = lambda: [("VLC media player", "3.0", "VideoLAN"), ("OBS Studio", "31", "OBS Project")]
    assert pc.main(["apps", "obs"]) == 0
    out = capsys.readouterr().out
    assert "OBS Studio" in out and "VLC" not in out


def test_limpar_temp_so_mostra(pc, tmp_path, monkeypatch, capsys):
    temp = tmp_path / "temp"
    temp.mkdir()
    velho = temp / "velho.tmp"
    velho.write_bytes(b"x" * 2048)
    antigo = time.time() - 30 * 86400
    os.utime(velho, (antigo, antigo))
    (temp / "novo.tmp").write_text("y")
    monkeypatch.setenv("TEMP", str(temp))
    assert pc.main(["limpar-temp"]) == 0
    assert "1 arquivo(s)" in capsys.readouterr().out and velho.exists()


def test_status_formata(pc, capsys):
    pc.respostas["Win32_OperatingSystem"] = {"cpu": 12, "ram_total": 15.9, "ram_livre": 6.1,
                                             "discos": [{"letra": "C:", "livre": 50.3, "total": 476}], "bateria": None,
                                             "wifi": {"estado": "Up", "velocidade": "2.4 Gbps"}, "tailscale": True,
                                             "pesados": [{"nome": "msedge", "mb": 400}]}
    assert pc.main(["status"]) == 0
    out = capsys.readouterr().out
    assert "conectado, ligacao 2.4 Gbps" in out and "Tailscale: online" in out and "PC de mesa" in out


def test_comando_desconhecido(pc):
    assert pc.main(["formatar", "C:"]) == 2


# ---------------------------------------------------------------- F4: rotinas
def test_gatilhos(pc):
    assert pc.gatilho(["diario", "7:05"])[:3] == ("diario", "07:05", None)
    assert pc.gatilho(["semanal", "sexta", "18h30"])[:3] == ("semanal", "18:30", "Friday")
    assert pc.gatilho(["entrar"])[0] == "entrar"
    assert pc.gatilho(["diario", "25:00"]) is None and pc.gatilho(["semanal", "xyz", "10:00"]) is None and pc.gatilho([]) is None


def test_rotina_simula_e_aplica_com_dados_separados(pc):
    assert pc.main(["rotina", "bomdia", "diario", "07:00", "abrir", "wifi"]) == 0
    assert pc.ps_feitos == []
    assert pc.main(["rotina", "bomdia", "diario", "07:00", "abrir", "wifi", "--aplicar"]) == 0
    (script, dados), = pc.ps_feitos
    assert dados["nome"] == "Univo-rotina-bomdia" and dados["alvo"] == "ms-settings:network-wifi" and dados["tipo"] == "diario"
    assert "network-wifi" not in script, "o alvo vai como dado, nunca no texto do script"


def test_rotina_lembrete_semanal_e_endereco(pc):
    assert pc.main(["rotina", "backup", "semanal", "sex", "18:00", "lembrete", "fazer", "o", "backup", "--aplicar"]) == 0
    assert pc.ps_feitos[-1][1]["texto"] == "fazer o backup" and pc.ps_feitos[-1][1]["dia"] == "Friday"
    assert pc.main(["rotina", "sala", "entrar", "abrir", "https://saladofuturo.educacao.sp.gov.br", "--aplicar"]) == 0
    assert pc.ps_feitos[-1][1]["alvo"].startswith("https://")


@pytest.mark.parametrize("args", [
    ["rotina", "x;calc", "diario", "07:00", "abrir", "wifi"],
    ["rotina", "ok", "diario", "07:00", "rodar", "calc"],
    ["rotina", "ok", "diario", "07:00", "abrir", "cmd /c del"],
    ["rotina", "ok", "diario", "07:00", "abrir", "http://inseguro.com"],
    ["rotina", "ok", "diario", "07:00", "abrir", "https://x.com/\"&calc"],
    ["rotina", "ok", "quando", "abrir", "wifi"],
    ["rotina", "ok"],
])
def test_rotina_recusa_o_que_nao_e_da_lista(pc, args):
    assert pc.main(args + ["--aplicar"]) == 2
    assert pc.ps_feitos == []


def test_rotina_apagar_aceita_o_nome_curto_e_so_univo(pc):
    pc.respostas["Unregister-ScheduledTask"] = {"tinha": True}
    assert pc.main(["rotina-apagar", "bomdia"]) == 0
    assert pc.ps_feitos[-1][1]["nome"] == "Univo-rotina-bomdia"
    assert pc.main(["rotina-apagar", "x;y"]) == 2


def test_texto_do_lembrete_e_dado_nunca_codigo(pc):
    # 09/12/2026 (revisao de seguranca): aspas curvas escapavam do Replace("'", "''") e o texto virava codigo
    for ps in (pc.PS_LEMBRETE, pc.PS_ROTINA):
        assert "Replace(\"'\"" not in ps
        usos = [l for l in ps.splitlines() if "$A.texto" in l]
        assert usos and all(l.rstrip().split("#")[0].rstrip().endswith("-Value $A.texto") for l in usos), usos
        assert "Get-Content -Raw" in ps
