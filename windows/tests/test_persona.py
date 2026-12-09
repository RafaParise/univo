"""SOUL.md do Hermes: a persona do Univo vem da fonte única da casa-mãe (C:\\Android Embeeded, scripts/persona.py).

Mudou a persona? Edite C:\\Android Embeeded\\scripts\\celular-kit\\persona\\UNIVO-PERSONA.md e rode
`python "C:\\Android Embeeded\\scripts\\persona.py" sincronizar` (atualiza o celular e este SOUL.md juntos).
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

import importlib.util
import pathlib

import pytest

SOUL = pathlib.Path(__file__).resolve().parent.parent / "hermes" / "SOUL.md"
CASA = next((p for p in (pathlib.Path(_CAMINHO_PC('Android Embeeded')), pathlib.Path("/mnt/c/Android Embeeded"))
             if (p / "scripts" / "persona.py").is_file()), None)


def test_soul_tem_um_bloco_so_da_persona_e_a_identidade_do_pc_fora_dele():
    t = SOUL.read_text(encoding="utf-8")
    assert t.count("UNIVO-PERSONA:INICIO") == 1 and t.count("UNIVO-PERSONA:FIM") == 1
    assert "Nunca se\napresente como Hermes" in t or "Nunca se apresente como Hermes" in t
    for regra in ("Zero bajulação", "Sinceridade cirúrgica", "preguiça intelectual", "Orientação acima de conforto"):
        assert regra in t
    assert "**Desculpas e críticas" not in t, "a regra antiga ficou dentro da persona comum (regra 1)"


@pytest.mark.skipif(CASA is None, reason="a casa-mãe (C:\\Android Embeeded) não está nesta máquina")
def test_soul_igual_a_fonte_da_casa_mae():
    assert CASA
    spec = importlib.util.spec_from_file_location("persona_univo", CASA / "scripts" / "persona.py")
    assert spec and spec.loader
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    t = SOUL.read_text(encoding="utf-8")
    assert mod.bloco_completo() in t.replace("\r\n", "\n"), "rode: python \"C:\\Android Embeeded\\scripts\\persona.py\" sincronizar"
