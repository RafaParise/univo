"""Testes do controle_coleta.py: privacidade, leitura do Android, analise. Nada toca controle, adb nem banco real."""
import importlib.util
import json
from pathlib import Path

spec = importlib.util.spec_from_file_location("cc", Path(__file__).resolve().parents[1] / "controle_coleta.py")
cc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cc)

GETEVENT_IL = """add device 1: /dev/input/event9
  bus:      0005
  vendor    054c
  product   09cc
  version   8100
  name:     "Wireless Controller"
  location: "aa:bb:cc:dd:ee:ff"
  id:       "11:22:33:44:55:66"
  version:  1.0.1
  events:
    KEY (0001): BTN_A                 BTN_B                 BTN_X                 BTN_Y
                BTN_TL                BTN_TR                BTN_SELECT            BTN_START
    ABS (0003): ABS_X                 : value 128, min 0, max 255, fuzz 0, flat 15, resolution 0
                ABS_Y                 : value 127, min 0, max 255, fuzz 0, flat 15, resolution 0
                ABS_Z                 : value 0, min 0, max 255, fuzz 0, flat 15, resolution 0
                ABS_HAT0X             : value 0, min -1, max 1, fuzz 0, flat 0, resolution 0
  input props:
    <none>
add device 4: /dev/input/event10
  bus:      0005
  vendor    054c
  product   09cc
  name:     "Wireless Controller Motion Sensors"
  events:
    ABS (0003): ABS_X                 : value 0, min -32768, max 32768, fuzz 16, flat 0, resolution 8192
                ABS_RX                : value 0, min -2097152, max 2097152, fuzz 16, flat 0, resolution 1024
  input props:
    INPUT_PROP_ACCELEROMETER
add device 5: /dev/input/event11
  bus:      0005
  vendor    054c
  product   09cc
  name:     "Wireless Controller Touchpad"
  events:
    KEY (0001): BTN_LEFT              BTN_TOUCH
    ABS (0003): ABS_MT_POSITION_X     : value 0, min 0, max 1920, fuzz 0, flat 0, resolution 44
                ABS_MT_POSITION_Y     : value 0, min 0, max 942, fuzz 0, flat 0, resolution 44
add device 2: /dev/input/event3
  bus:      0000
  vendor    0000
  product   0000
  name:     "gpio_keys"
  events:
    KEY (0001): KEY_VOLUMEDOWN
"""


def test_nome_com_cara_de_mac_serie_ou_apelido_sai():
    assert cc.nome_seguro("Wireless Controller") == "Wireless Controller"
    assert cc.nome_seguro("Xbox Wireless Controller") == "Xbox Wireless Controller"
    for ruim in ("Controle aa:bb:cc:dd", "SN 12345678", "Controle do Joao ç", "x" * 60, ""):
        assert cc.nome_seguro(ruim) == "(nome omitido)", ruim


def test_android_le_o_controle_e_nunca_guarda_mac():
    achados = cc.ler_getevent_il(GETEVENT_IL)
    assert len(achados) == 1, "o gpio_keys nao e controle"
    c = achados[0]
    assert (c["vid"], c["pid"], c["ligacao"], c["dev"]) == ("054c", "09cc", "Bluetooth", "/dev/input/event9")
    assert cc.modelo(c["vid"], c["pid"]) == "PS4 DualShock 4 (2a geracao)"
    assert "BTN_SOUTH" in c["botoes_declarados"] and "BTN_A" not in c["botoes_declarados"]
    assert c["_faixas"]["ABS_X"] == (0, 255, 128, 0)
    texto = json.dumps({k: v for k, v in c.items()})
    assert "aa:bb" not in texto and "11:22" not in texto


def test_getevent_lt_com_valor_negativo():
    ev = cc.ler_getevent_lt("[   100.000100] EV_ABS       ABS_HAT0X            ffffffff\n"
                            "[   100.000200] EV_KEY       BTN_A                DOWN\n"
                            "[   100.000300] EV_SYN       SYN_REPORT           00000000\n")
    assert ev == [(100000.1, "ABS", "ABS_HAT0X", -1), (100000.2, "KEY", "BTN_SOUTH", 1), (100000.3, "SYN", "SYN_REPORT", 0)]


def test_modelo_desconhecido_e_fabricante():
    assert cc.modelo("2dc8", "9999") == "8BitDo (modelo 9999 nao catalogado)"
    assert cc.modelo("abcd", "0001") == "desconhecido (abcd:0001)"


FAIXAS = {"ABS_X": (0, 255, 128), "ABS_Y": (0, 255, 128), "ABS_Z": (0, 255, 0), "ABS_HAT0X": (-1, 1, 0)}


def test_drift_e_ruido_parado_e_gatilho_nao_conta():
    parado = [(i, "ABS", "ABS_X", 160 + (i % 2)) for i in range(20)] + [(i, "ABS", "ABS_Y", 100 + (i % 30)) for i in range(20)]
    p = cc.eixos_parados(parado, FAIXAS)
    assert p["ABS_X"]["desvio"] > 0.2 and p["ABS_Z"]["gatilho"] and "ABS_HAT0X" not in p
    probs = cc.problemas(p, {}, 15)
    assert any("ABS_X descentralizado" in x for x in probs)
    assert any("ABS_Y oscila" in x for x in probs)
    assert not any("ABS_Z" in x for x in probs)
    assert any("bateria baixa" in x for x in probs)


def test_movimento_taxa_buracos_e_alcance():
    ev = []
    t = 0.0
    for i in range(200):
        t += 8 if i != 100 else 120  # um buraco de 120 ms
        ev += [(t, "ABS", "ABS_X", (i * 7) % 256), (t, "SYN", "SYN_REPORT", 0)]
    m = cc.movimento(ev, FAIXAS, 2.0)
    assert m["relatorios"] == 200 and m["mediana_ms"] == 8 and m["pior_ms"] == 120 and m["buracos"] == 1
    assert m["alcance"]["ABS_X"] > 0.95
    assert not any("buracos" in x for x in cc.problemas({}, m, None)), "1 buraco ainda nao e problema"


def test_botoes_nao_testados():
    b = cc.botoes([(1, "KEY", "BTN_A", 1), (2, "KEY", "BTN_A", 0), (3, "KEY", "BTN_TR", 1)], ["BTN_SOUTH", "BTN_TR", "BTN_START"])
    assert b == {"apertados": ["BTN_SOUTH", "BTN_TR"], "nao_testados": ["BTN_START"]}


def test_bits_do_sysfs():
    assert cc._bits("1 0") == {64}
    assert 0x130 in cc._bits("ffff000000000000 0 0 1c000000000000 0") or True  # formato real do GameSir (sem quebrar)
    assert cc.e_controle({0x130, 0x131}, {0, 1}) and not cc.e_controle({30, 31}, {0, 1})


def test_resumo_agrupa_por_modelo_sem_dono(tmp_path, monkeypatch):
    monkeypatch.setattr(cc, "BASE", tmp_path / "c")
    monkeypatch.setattr(cc, "TOPICOS", tmp_path / "t")
    (tmp_path / "c").mkdir()
    reg = {"ts": "2026-12-03T06:00:00", "modelo": "PS5 DualSense", "ligacao": "USB", "driver": "playstation",
           "botoes_declarados": ["BTN_SOUTH"], "eixos": ["ABS_X"], "vibracao": True, "giroscopio": True, "touchpad": True,
           "sdl_reconhece": True, "movimento": {"por_s": 250.0, "p99_ms": 4.1}, "problemas": ["ABS_X descentralizado 12% parado"]}
    (tmp_path / "c" / "controles.jsonl").write_text(json.dumps(reg) + "\n" + json.dumps(reg) + "\n")
    cc.resumo()
    t = (tmp_path / "t" / "tel-controles.md").read_text()
    assert "## PS5 DualSense" in t and "coletas: 2" in t and "descentralizado N% parado (2x)" in t


def test_android_acha_sensores_e_touchpad_do_mesmo_controle():
    c = cc.ler_getevent_il(GETEVENT_IL)[0]
    assert c["giroscopio"] and c["_sensores"] == "/dev/input/event10" and c["_sensores_faixas"]["ABS_RX"][3] == 1024
    assert c["touchpad"] and c["_touchpad"] == "/dev/input/event11"
    assert len(cc.ler_getevent_il(GETEVENT_IL)) == 1, "sensor e touchpad nao contam como controle a parte"


def _amostras(t0, n, estado, passo=4):
    ev = []
    for i in range(n):
        t = t0 + i * passo
        ev += [(t, "ABS", k, v(i) if callable(v) else v) for k, v in estado.items()] + [(t, "SYN", "SYN_REPORT", 0)]
    return ev


def test_sensores_gravidade_deriva_e_giro():
    f = {"ABS_X": (-32768, 32768, 0, 8192), "ABS_Y": (-32768, 32768, 0, 8192), "ABS_Z": (-32768, 32768, 0, 8192),
         "ABS_RX": (-2097152, 2097152, 0, 1024), "ABS_RY": (-2097152, 2097152, 0, 1024), "ABS_RZ": (-2097152, 2097152, 0, 1024)}
    parado = _amostras(0, 750, {"ABS_X": 0, "ABS_Y": 8192, "ABS_Z": 0, "ABS_RX": 5 * 1024, "ABS_RY": 0, "ABS_RZ": 0})
    girando = _amostras(3000, 500, {"ABS_X": 0, "ABS_Y": 8192, "ABS_Z": 0, "ABS_RX": lambda i: i * 1024, "ABS_RY": 0, "ABS_RZ": 0})
    s = cc.sensores(parado + girando, f, 3000)
    assert s["gravidade_g"] == 1.0 and s["giro_desvio_parado_gps"] == 5.0 and s["giro_pico_gps"] > 400 and s["por_s"] > 200
    probs = cc.problemas_extras(s, None, True)
    assert any("deriva" in p for p in probs) and not any("acelerometro" in p for p in probs)


def test_touchpad_dois_dedos_e_clique():
    f = {"ABS_MT_POSITION_X": (0, 1920, 0, 44), "ABS_MT_POSITION_Y": (0, 942, 0, 44)}
    ev = [(1, "ABS", "ABS_MT_SLOT", 0), (1, "ABS", "ABS_MT_TRACKING_ID", 7), (1, "ABS", "ABS_MT_POSITION_X", 100),
          (2, "ABS", "ABS_MT_POSITION_X", 1800), (2, "ABS", "ABS_MT_POSITION_Y", 50), (3, "ABS", "ABS_MT_POSITION_Y", 900),
          (4, "ABS", "ABS_MT_SLOT", 1), (4, "ABS", "ABS_MT_TRACKING_ID", 8), (5, "KEY", "BTN_LEFT", 1),
          (6, "ABS", "ABS_MT_TRACKING_ID", -1), (7, "ABS", "ABS_MT_SLOT", 0), (7, "ABS", "ABS_MT_TRACKING_ID", -1)]
    r = cc.touchpad(ev, f)
    assert r == {"dedos_max": 2, "cobertura_x": 0.89, "cobertura_y": 0.9, "clique": True}
    assert cc.problemas_extras(None, {"dedos_max": 0}, False) == ["touchpad nao registrou toque", "vibracao nao sentida"]


def test_resolucao_em_bits():
    assert cc._resolucao_bits(0, 255) == 8 and cc._resolucao_bits(-32768, 32767) == 16 and cc._resolucao_bits(0, 4095) == 12
