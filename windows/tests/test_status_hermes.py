"""Plugin univo-status (18/11/2026): 1a frase do spinner pelo assunto do pedido e giro do catalogo, parando na
resposta, no cancelamento, na ferramenta e no stop(). Roda o plugin de verdade no Python do Hermes instalado
(_checa_status_hermes.py); sem o Hermes nesta maquina, pula. Copias iguais a fonte da casa-mae: status_sync.py.
"""

# parise-linux: caminhos do PC valem no Windows e no Linux (portar-caminhos-py.py, 30/11/2026)
def _CAMINHO_PC(*partes):
    import os as _os
    _raiz = _os.environ.get("PROJETOS_DIR") or (r"C:\Projetos" if _os.name == "nt" else _os.path.expanduser("~/Projetos"))
    if partes and partes[0] == "Android Embeeded" and not _os.environ.get("PROJETOS_DIR") and _os.name == "nt":
        return _os.path.join("C:\\", *partes)
    if partes and partes[0] == "Projetos":
        partes = partes[1:]
    return _os.path.join(_raiz, *partes)

import json
import os
import pathlib
import subprocess
import sys

import pytest

RAIZ = pathlib.Path(__file__).resolve().parent.parent
PLUGIN = RAIZ / "hermes" / "plugins" / "univo-status"
HERMES = pathlib.Path(os.environ.get("LOCALAPPDATA", "")) / "hermes"
PY_HERMES = next(iter(sorted((HERMES / "tools").glob("python-3*/python.exe"))), None) if os.name == "nt" else None
SYNC = pathlib.Path(_CAMINHO_PC('Android Embeeded', 'scripts', 'status_sync.py'))


@pytest.fixture(scope="module")
def resultado():
    if not PY_HERMES or not (HERMES / "hermes-agent").is_dir():
        pytest.skip("Hermes nao instalado nesta maquina")
    p = subprocess.run([str(PY_HERMES), "-I", str(RAIZ / "tests" / "_checa_status_hermes.py"), str(PLUGIN)],
                       capture_output=True, text=True, encoding="utf-8", timeout=180)
    assert p.returncode == 0, p.stderr[-2000:]
    return json.loads(p.stdout.strip().splitlines()[-1])


def test_gancho_oficial_e_nada_entra_no_contexto(resultado):
    assert resultado["ganchos"] == ["pre_llm_call"] and resultado["retorno_gancho"] is None


def test_primeira_frase_reage_ao_assunto_e_depois_gira(resultado):
    assert resultado["primeira"][0] in resultado["erro"]
    assert resultado["segunda"][0] in resultado["rotacao"]


def test_spinner_simples_gira_e_para_no_stop(resultado):
    assert resultado["spinner_trocou"] and resultado["spinner_prefixo"]
    assert not resultado["spinner_thread_viva"] and resultado["spinner_parado"]


def test_tui_gira_e_para_na_resposta_no_cancelamento_e_na_ferramenta(resultado):
    assert resultado["tui_trocas"] >= 3
    assert resultado["tui_parou_na_resposta"] and resultado["tui_parou_no_cancelar"] and resultado["tui_parou_na_ferramenta"]
    assert resultado["threads_giro"] == 0


def test_descarregar_devolve_o_hermes_original(resultado):
    assert resultado["desfeito"]


def test_copias_do_plugin_iguais_a_fonte():
    if not SYNC.is_file():
        pytest.skip("casa-mae ausente")
    p = subprocess.run([sys.executable, str(SYNC), "conferir"], capture_output=True, text=True, encoding="utf-8")
    assert p.returncode == 0, p.stdout + p.stderr
