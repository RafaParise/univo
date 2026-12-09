#!/usr/bin/env python3
"""controle-coleta - coleta completa de dados de um controle de jogo (pedido do Rafael, 03/12/2026).

Para o ARENA e os outros projetos: os alunos trazem os controles (PS3, PS4, PS5, Switch, Xbox, GameSir, 8BitDo, genericos),
o Rafael liga e o coletor mede tudo que um jogo precisa saber. O que sai vai para o banco offline dos Univo e para o topico
`tel-controles.md` (as IAs e o Claude Code leem).

  controle-coleta listar                 controles ligados agora: no PC (cabo ou receptor 2.4 GHz) e no A12 (Bluetooth)
  controle-coleta coletar [N]            sessao guiada no controle N da lista (padrao: o primeiro): parado, movimento, botoes
  controle-coleta coletar N --auto       sem perguntas (so identidade e o que chegar em 20 s)
  controle-coleta resumo                 refaz o topico tel-controles.md a partir das coletas

Onde liga: o PC NAO tem Bluetooth (medido em 03/12: sem /sys/class/bluetooth). Controle por Bluetooth = parear no A12
(Configuracoes > Conexoes > Bluetooth); o coletor le o celular pelo adb (getevent, so leitura). Cabo ou receptor = no PC.

O que mede: modelo (pela tabela de fabricante/produto), driver, ligacao (USB ou Bluetooth), botoes e eixos declarados,
vibracao, giroscopio, touchpad, bateria, se a SDL (Proton/Steam) o reconhece como controle; PARADO (5 s): desvio e ruido
de cada analogico (drift); MOVIMENTO (10 s): relatorios por segundo, intervalo (mediana, p99, pior), buracos de mais de
50 ms (pacote perdido), alcance de cada eixo; BOTOES (15 s): quais funcionaram.

Privacidade (regras do univo-telemetria): nunca MAC, numero de serie, `uniq`/`id`/`location` do Bluetooth, nome dado ao
aparelho nem nada do aluno. O nome HID so entra se parecer nome de modelo; senao vira "(nome omitido)". As coletas
sao numeradas, sem dono. Arquivos: ~/.local/share/univo-telemetria/controles/controles.jsonl e o topico.
"""
import fcntl
import glob
import json
import os
import re
import select
import statistics
import struct
import subprocess
import sys
import time
from pathlib import Path

BASE = Path(os.environ.get("UNIVO_TEL_DIR", Path.home() / ".local/share/univo-telemetria")) / "controles"
TOPICOS = Path(os.environ.get("UNIVO_TOPICOS", Path.home() / ".local/share/univo-windows/memoria/topicos"))
SERIAL_A12 = os.environ.get("ANDROID_SERIAL", "192.168.1.46:5555")
BURACO_MS = 50

# fabricante:produto -> modelo [Provavel: IDs publicos do kernel Linux (hid-ids.h, xpad.c) e do SDL; conferir os novos]
MODELOS = {
    ("054c", "0268"): "PS3 DualShock 3", ("054c", "05c4"): "PS4 DualShock 4 (1a geracao)",
    ("054c", "09cc"): "PS4 DualShock 4 (2a geracao)", ("054c", "0ba0"): "PS4 adaptador sem fio",
    ("054c", "0ce6"): "PS5 DualSense", ("054c", "0df2"): "PS5 DualSense Edge",
    ("057e", "2009"): "Switch Pro Controller (ou compativel em modo Switch, ex.: GameSir)", ("057e", "2006"): "Switch Joy-Con (esquerdo)",
    ("057e", "2007"): "Switch Joy-Con (direito)", ("057e", "2017"): "Switch controle SNES",
    ("045e", "028e"): "Xbox 360 (com fio ou compativel)", ("045e", "0719"): "Xbox 360 receptor sem fio",
    ("045e", "02d1"): "Xbox One", ("045e", "02dd"): "Xbox One", ("045e", "02ea"): "Xbox One S",
    ("045e", "02fd"): "Xbox One S (Bluetooth)", ("045e", "0b12"): "Xbox Series X|S", ("045e", "0b13"): "Xbox Series X|S (Bluetooth)",
    ("045e", "0b00"): "Xbox Elite 2", ("045e", "0b05"): "Xbox Elite 2 (Bluetooth)", ("045e", "0b22"): "Xbox Elite 2 (Bluetooth)",
    ("3537", "1041"): "GameSir T4 Nova Lite (receptor 2.4 GHz, modo HID)",
    ("0079", "0006"): "Generico DragonRise (USB)", ("0810", "0001"): "Generico (Personal Communication Systems)",
    ("2563", "0575"): "Generico ZhiXu (clone de PS3)",
}
FABRICANTES = {"054c": "Sony", "057e": "Nintendo", "045e": "Microsoft", "3537": "GameSir", "2dc8": "8BitDo",
               "0079": "DragonRise (generico)", "0f0d": "HORI", "0e6f": "PDP", "24c6": "PowerA", "046d": "Logitech",
               "1532": "Razer", "28de": "Valve (Steam)", "20d6": "PowerA/BDA", "0810": "generico", "2563": "generico"}

ABS_NOMES = {0: "ABS_X", 1: "ABS_Y", 2: "ABS_Z", 3: "ABS_RX", 4: "ABS_RY", 5: "ABS_RZ", 6: "ABS_THROTTLE", 7: "ABS_RUDDER",
             8: "ABS_WHEEL", 9: "ABS_GAS", 10: "ABS_BRAKE", 16: "ABS_HAT0X", 17: "ABS_HAT0Y",
             0x2f: "ABS_MT_SLOT", 0x35: "ABS_MT_POSITION_X", 0x36: "ABS_MT_POSITION_Y", 0x39: "ABS_MT_TRACKING_ID"}
BTN_NOMES = {0x130: "BTN_SOUTH", 0x131: "BTN_EAST", 0x132: "BTN_C", 0x133: "BTN_NORTH", 0x134: "BTN_WEST", 0x135: "BTN_Z",
             0x136: "BTN_TL", 0x137: "BTN_TR", 0x138: "BTN_TL2", 0x139: "BTN_TR2", 0x13a: "BTN_SELECT", 0x13b: "BTN_START",
             0x13c: "BTN_MODE", 0x13d: "BTN_THUMBL", 0x13e: "BTN_THUMBR", 0x220: "BTN_DPAD_UP", 0x221: "BTN_DPAD_DOWN",
             0x222: "BTN_DPAD_LEFT", 0x223: "BTN_DPAD_RIGHT", 0x110: "BTN_LEFT", 0x14a: "BTN_TOUCH"}
# o Android (getevent -l) usa os nomes antigos; aqui tudo vira o nome novo
APELIDOS = {"BTN_A": "BTN_SOUTH", "BTN_B": "BTN_EAST", "BTN_X": "BTN_NORTH", "BTN_Y": "BTN_WEST", "BTN_GAMEPAD": "BTN_SOUTH"}
HATS = {"ABS_HAT0X", "ABS_HAT0Y", "ABS_HAT1X", "ABS_HAT1Y", "ABS_MT_SLOT", "ABS_MT_POSITION_X", "ABS_MT_POSITION_Y",
        "ABS_MT_TRACKING_ID"}

EV = struct.Struct("llHHi")
EV_SYN, EV_KEY, EV_ABS = 0, 1, 3


# ---------------------------------------------------------------- privacidade e identidade
def nome_seguro(nome):
    """O nome HID so entra se parecer nome de modelo (nada com cara de MAC, serie ou apelido)."""
    nome = (nome or "").strip().strip('"')
    if not nome or len(nome) > 48 or re.search(r"([0-9a-fA-F]{2}[:-]){2,}|[0-9a-fA-F]{8,}|\d{6,}", nome):
        return "(nome omitido)"
    if not re.fullmatch(r"[A-Za-z0-9 ()&+._/|-]+", nome):
        return "(nome omitido)"
    return nome


def modelo(vid, pid):
    vid, pid = (vid or "").lower(), (pid or "").lower()
    if (vid, pid) in MODELOS:
        return MODELOS[(vid, pid)]
    fab = FABRICANTES.get(vid)
    return f"{fab} (modelo {pid} nao catalogado)" if fab else f"desconhecido ({vid}:{pid})"


def nome_botao(n):
    n = APELIDOS.get(n, n)
    return n


# ---------------------------------------------------------------- analise (igual para PC e A12)
def eixos_parados(eventos, faixas):
    """Repouso: por eixo, media, desvio e faixa percorrida (todas normalizadas pela faixa do eixo). eventos: (t, tipo, nome, valor)."""
    valores = {}
    for _t, tipo, nome, v in eventos:
        if tipo == "ABS":
            valores.setdefault(nome, []).append(v)
    saida = {}
    for nome, f in faixas.items():
        mn, mx, atual = f[:3]
        if nome in HATS or mx <= mn:
            continue
        vs = valores.get(nome) or [atual]
        meio, meia = (mn + mx) / 2, (mx - mn) / 2
        media = statistics.fmean(vs)
        saida[nome] = {"desvio": round((media - meio) / meia, 3), "ruido": round((max(vs) - min(vs)) / (mx - mn), 3),
                       "gatilho": (media - mn) / (mx - mn) < 0.15 or (mx - media) / (mx - mn) < 0.15}
    return saida


def movimento(eventos, faixas, duracao):
    """Taxa e regularidade dos relatorios com eixo mexendo, mais o alcance de cada eixo."""
    tempos, mexeu = [], False
    vistos = {}
    for t, tipo, nome, v in eventos:
        if tipo == "ABS":
            mexeu = True
            a = vistos.setdefault(nome, [v, v])
            a[0], a[1] = min(a[0], v), max(a[1], v)
        elif tipo == "SYN" and mexeu:
            tempos.append(t)
            mexeu = False
    r = {"relatorios": len(tempos)}
    if len(tempos) >= 10:
        inter = [b - a for a, b in zip(tempos, tempos[1:])]
        o = sorted(inter)
        r.update({"por_s": round(len(tempos) / duracao, 1), "mediana_ms": round(statistics.median(inter), 2),
                  "p99_ms": round(o[min(len(o) - 1, int(len(o) * 0.99))], 2), "pior_ms": round(max(inter), 1),
                  "buracos": sum(1 for x in inter if x > BURACO_MS)})
    alcance = {}
    for nome, f in faixas.items():
        mn, mx = f[:2]
        if nome in vistos and mx > mn and nome not in HATS:
            lo, hi = vistos[nome]
            alcance[nome] = round((hi - lo) / (mx - mn), 3)
    r["alcance"] = alcance
    return r


def botoes(eventos, declarados):
    apertados = sorted({nome_botao(n) for _t, tipo, n, v in eventos if tipo == "KEY" and v == 1})
    return {"apertados": apertados, "nao_testados": sorted(set(declarados) - set(apertados))}


def problemas(parado, mov, bat):
    p = []
    for nome, e in parado.items():
        if e["gatilho"]:
            continue
        if abs(e["desvio"]) > 0.10:
            p.append(f"{nome} descentralizado {abs(e['desvio']) * 100:.0f}% parado (drift: zona morta maior ou limpeza)")
        if e["ruido"] > 0.06:
            p.append(f"{nome} oscila {e['ruido'] * 100:.0f}% parado (ruido)")
    for nome, a in (mov or {}).get("alcance", {}).items():
        if nome in parado and not parado[nome]["gatilho"] and 0.2 < a < 0.85:
            p.append(f"{nome} so alcancou {a * 100:.0f}% do curso")
    if (mov or {}).get("buracos", 0) >= 3:
        p.append(f"{mov['buracos']} buracos de mais de {BURACO_MS} ms (perda no radio, Bluetooth ou cabo)")
    if (mov or {}).get("p99_ms", 0) > 30:
        p.append(f"intervalo irregular (p99 {mov['p99_ms']} ms)")
    if bat is not None and bat < 20:
        p.append(f"bateria baixa ({bat}%)")
    return p


# ---------------------------------------------------------------- PC (evdev)
def _bits(texto):
    """Bitmap do sysfs (palavras em hexa, a mais significativa primeiro) -> conjunto de numeros."""
    bits, pos = set(), 0
    for palavra in reversed(texto.split()):
        n = int(palavra, 16)
        for i in range(64):
            if n >> i & 1:
                bits.add(pos + i)
        pos += 64
    return bits


def _ler(p, padrao=""):
    try:
        return Path(p).read_text().strip()
    except OSError:
        return padrao


def _absinfo(fd, codigo):
    """(min, max, valor atual, resolucao). Resolucao: unidades por g (acelerometro), por grau/s (giroscopio), por mm (touchpad)."""
    buf = bytearray(24)
    fcntl.ioctl(fd, 0x80184540 + codigo, buf)
    valor, mn, mx, _fuzz, _flat, res = struct.unpack_from("iiiiii", buf)
    return mn, mx, valor, res


def e_controle(keys, abs_):
    gamepad = any(0x130 <= k <= 0x13e for k in keys) or any(0x120 <= k <= 0x12f for k in keys)
    return gamepad and bool(abs_ & {0, 1})


PROP_ACELEROMETRO, ABS_MT_X = 6, 0x35
BOTOES_PADRAO = set(range(0x130, 0x13f)) | set(range(0x220, 0x224))
EXTRAS = {0x2c0: "paddle/extra 1", 0x2c1: "paddle/extra 2", 0x2c2: "paddle/extra 3", 0x2c3: "paddle/extra 4",
          0x2c4: "extra 5", 0x2c5: "extra 6", 0x2c6: "extra 7", 0x2c7: "extra 8", 0x13f: "extra (0x13f)",
          0xa7: "gravar/captura (KEY_RECORD)", 0x248: "microfone (KEY_MICMUTE)", 0x8b: "menu (KEY_MENU)", 0x9e: "voltar (KEY_BACK)",
          0xac: "home (KEY_HOMEPAGE)", 0x2c8: "extra 9"}


def _hid_pai(real):
    m = re.search(r"^(.*?/[0-9A-F]{4}:[0-9A-F]{4}:[0-9A-F]{4}\.[0-9A-F]{4})/", real)
    return m.group(1) if m else None


def _resolucao_bits(mn, mx):
    return max(1, (mx - mn).bit_length()) if mx > mn else 0


def irmaos_pc(pai):
    """Os outros aparelhos do MESMO controle: sensores de movimento, touchpad, luzes, bateria, som."""
    sens = touch = None
    for d in glob.glob(f"{pai}/input/input*/event*"):
        props = _bits(_ler(Path(d).parent / "properties", "0"))
        abs_ = _bits(_ler(Path(d).parent / "capabilities/abs", "0"))
        nome = _ler(Path(d).parent / "name")
        if PROP_ACELEROMETRO in props or "Motion Sensors" in nome or nome.endswith("IMU"):
            sens = f"/dev/input/{os.path.basename(d)}"
        elif ABS_MT_X in abs_ or "Touchpad" in nome:
            touch = f"/dev/input/{os.path.basename(d)}"
    leds = sorted({re.sub(r"^input\d+:|^[0-9A-F:.]+:", "", os.path.basename(x)) for x in glob.glob(f"{pai}/leds/*") + glob.glob(f"{pai}/input/input*/input*::*")})
    bat = estado_bat = None
    for ps in glob.glob(f"{pai}/power_supply/*"):
        cap = _ler(f"{ps}/capacity")
        bat = int(cap) if cap.isdigit() else bat
        estado_bat = _ler(f"{ps}/status") or estado_bat
    usb = re.match(r"^(.*/usb\d+/[\d.-]+)/", pai + "/")
    som = False
    if usb:
        som = bool(glob.glob(f"{usb.group(1)}/*/sound/card*"))
    return {"sensores_dev": sens, "touchpad_dev": touch, "luzes": leds, "bateria_pct": bat, "bateria_estado": estado_bat,
            "som_no_controle": som}


def controles_pc():
    achados = []
    for d in sorted(glob.glob("/sys/class/input/event*"), key=lambda x: int(re.sub(r"\D", "", x) or 0)):
        dev = Path(d) / "device"
        real = os.path.realpath(dev)
        if "/devices/virtual/" in real:
            continue  # Sunshine, Steam, controle-perfil e outros controles de mentira
        keys, abs_ = _bits(_ler(dev / "capabilities/key", "0")), _bits(_ler(dev / "capabilities/abs", "0"))
        if not e_controle(keys, abs_):
            continue
        pai = _hid_pai(real + "/")
        ir = irmaos_pc(pai) if pai else {"sensores_dev": None, "touchpad_dev": None, "luzes": [], "bateria_pct": None,
                                         "bateria_estado": None, "som_no_controle": False}
        driver = os.path.basename(os.path.realpath(dev / "device/driver")) if (dev / "device/driver").exists() else "?"
        bus = _ler(dev / "id/bustype")
        ff = _bits(_ler(dev / "capabilities/ff", "0"))
        achados.append({
            "origem": "pc", "dev": f"/dev/input/{os.path.basename(d)}",
            "vid": _ler(dev / "id/vendor"), "pid": _ler(dev / "id/product"), "ligacao": {"0003": "USB", "0005": "Bluetooth"}.get(bus, bus),
            "nome_hid": nome_seguro(_ler(dev / "name")), "driver": driver,
            "botoes_declarados": sorted(BTN_NOMES.get(k, f"BTN_0x{k:x}") for k in keys if 0x100 <= k < 0x300),
            "botoes_extras": sorted(EXTRAS.get(k, f"0x{k:x}") for k in keys if k not in BOTOES_PADRAO and (0x100 <= k < 0x300 or k in EXTRAS)),
            "eixos": sorted(ABS_NOMES.get(a, f"ABS_{a}") for a in abs_),
            "vibracao": 0x50 in ff, "vibracao_efeitos": len(ff & set(range(0x50, 0x5b))),
            "giroscopio": ir["sensores_dev"] is not None, "touchpad": ir["touchpad_dev"] is not None,
            "luzes": ir["luzes"], "som_no_controle": ir["som_no_controle"],
            "bateria_pct": ir["bateria_pct"], "bateria_estado": ir["bateria_estado"],
            "_abs_codigos": sorted(abs_), "_sensores": ir["sensores_dev"], "_touchpad": ir["touchpad_dev"]})
    return achados


def faixas_dev(caminho):
    """{nome do eixo: (min, max, atual, resolucao)} de qualquer evdev."""
    abs_ = _bits(_ler(f"/sys/class/input/{os.path.basename(caminho)}/device/capabilities/abs", "0"))
    fd = os.open(caminho, os.O_RDONLY | os.O_NONBLOCK)
    try:
        return {ABS_NOMES.get(a, f"ABS_{a}"): _absinfo(fd, a) for a in abs_}
    finally:
        os.close(fd)


def faixas_pc(c):
    return faixas_dev(c["dev"])


def gravar_dev(caminho, segundos):
    fd = os.open(caminho, os.O_RDONLY | os.O_NONBLOCK)
    eventos, fim = [], time.monotonic() + segundos
    try:
        while time.monotonic() < fim:
            if not select.select([fd], [], [], 0.3)[0]:
                continue
            try:
                dados = os.read(fd, EV.size * 128)
            except BlockingIOError:
                continue
            for i in range(0, len(dados) - EV.size + 1, EV.size):
                s, us, tipo, cod, val = EV.unpack_from(dados, i)
                t = s * 1000 + us / 1000
                if tipo == EV_ABS:
                    eventos.append((t, "ABS", ABS_NOMES.get(cod, f"ABS_{cod}"), val))
                elif tipo == EV_KEY:
                    eventos.append((t, "KEY", BTN_NOMES.get(cod, f"BTN_0x{cod:x}"), val))
                elif tipo == EV_SYN and cod == 0:
                    eventos.append((t, "SYN", "SYN_REPORT", 0))
    finally:
        os.close(fd)
    return eventos


def gravar_pc(c, segundos):
    return gravar_dev(c["dev"], segundos)


def vibrar_pc(c, forte, fraco, ms):
    """Toca um efeito de vibracao (FF_RUMBLE) e apaga. True = o controle aceitou o efeito."""
    fd = os.open(c["dev"], os.O_RDWR | os.O_NONBLOCK)
    try:
        ef = bytearray(struct.pack("HhHHHHH2xHH28x", 0x50, -1, 0, 0, 0, ms, 0, forte, fraco))
        fcntl.ioctl(fd, 0x40304580, ef)  # EVIOCSFF
        ident = struct.unpack_from("h", ef, 2)[0]
        os.write(fd, EV.pack(0, 0, 0x15, ident, 1))  # EV_FF: toca
        time.sleep(ms / 1000 + 0.15)
        fcntl.ioctl(fd, 0x40044581, ident)  # EVIOCRMFF
        return True
    except OSError:
        return False
    finally:
        os.close(fd)


# ---------------------------------------------------------------- analise dos recursos extras
def sensores(eventos, faixas, duracao_parado_ms):
    """Acelerometro (ABS_X/Y/Z, resolucao = unidades por g) e giroscopio (ABS_RX/RY/RZ, unidades por grau/s).
    Os primeiros `duracao_parado_ms` sao com o controle parado na mesa; o resto, girando."""
    if not eventos:
        return {"amostras": 0}
    t0 = eventos[0][0]
    estado, parado, mexendo, tempos = {}, [], [], []
    for t, tipo, nome, v in eventos:
        if tipo == "ABS":
            estado[nome] = v
        elif tipo == "SYN":
            tempos.append(t)
            (parado if t - t0 < duracao_parado_ms else mexendo).append(dict(estado))
    def un(nome):
        r = faixas.get(nome, (0, 0, 0, 0))[3]
        return r if r else None
    r = {"amostras": len(tempos), "por_s": round(len(tempos) / max(0.001, (tempos[-1] - tempos[0]) / 1000), 1) if len(tempos) > 1 else 0}
    acc = [n for n in ("ABS_X", "ABS_Y", "ABS_Z") if un(n)]
    gir = [n for n in ("ABS_RX", "ABS_RY", "ABS_RZ") if un(n)]
    if parado and len(acc) == 3:
        g = [sum((s.get(n, 0) / un(n)) ** 2 for n in acc) ** 0.5 for s in parado]
        r["gravidade_g"] = round(statistics.fmean(g), 3)
    if parado and gir:
        r["giro_desvio_parado_gps"] = round(max(abs(statistics.fmean([s.get(n, 0) for s in parado])) / un(n) for n in gir), 2)
    if mexendo and gir:
        r["giro_pico_gps"] = round(max(abs(s.get(n, 0)) / un(n) for s in mexendo for n in gir), 1)
    return r


def touchpad(eventos, faixas):
    """Dedos ao mesmo tempo, quanto da area foi coberta e se o clique funcionou."""
    ativos, max_dedos, slot = set(), 0, 0
    xs, ys, clique = [], [], False
    for _t, tipo, nome, v in eventos:
        if tipo == "ABS" and nome == "ABS_MT_SLOT":
            slot = v
        elif tipo == "ABS" and nome == "ABS_MT_TRACKING_ID":
            (ativos.discard(slot) if v < 0 else ativos.add(slot))
            max_dedos = max(max_dedos, len(ativos))
        elif tipo == "ABS" and nome == "ABS_MT_POSITION_X":
            xs.append(v)
        elif tipo == "ABS" and nome == "ABS_MT_POSITION_Y":
            ys.append(v)
        elif tipo == "KEY" and nome == "BTN_LEFT" and v == 1:
            clique = True
    def cob(vs, nome):
        mn, mx = faixas.get(nome, (0, 0, 0, 0))[:2]
        return round((max(vs) - min(vs)) / (mx - mn), 2) if vs and mx > mn else 0
    return {"dedos_max": max_dedos, "cobertura_x": cob(xs, "ABS_MT_POSITION_X"), "cobertura_y": cob(ys, "ABS_MT_POSITION_Y"), "clique": clique}


def problemas_extras(sens, touch, vib_sentiu):
    p = []
    if sens and "gravidade_g" in sens and abs(sens["gravidade_g"] - 1) > 0.15:
        p.append(f"acelerometro mede {sens['gravidade_g']} g parado (esperado ~1 g)")
    if sens and sens.get("giro_desvio_parado_gps", 0) > 3:
        p.append(f"giroscopio deriva {sens['giro_desvio_parado_gps']} graus/s parado (descalibrado)")
    if sens and sens.get("amostras", 0) and sens.get("giro_pico_gps", 999) < 30:
        p.append("giroscopio quase nao reagiu ao girar")
    if touch and touch.get("dedos_max", 0) == 0:
        p.append("touchpad nao registrou toque")
    if vib_sentiu is False:
        p.append("vibracao nao sentida")
    return p


def sdl_reconhece(vid, pid):
    """A SDL do Proton (ou a do sistema) trata como controle? Mesma pergunta que o Proton faz antes de criar o XInput."""
    import ctypes
    libs = sorted(glob.glob(str(Path.home() / ".local/share/umu/steamrt*/steamrt*_platform_*/files/lib/x86_64-linux-gnu/libSDL2-2.0.so.0*")))
    libs += ["/usr/lib64/libSDL2-2.0.so.0"]
    for lib in libs:
        try:
            sdl = ctypes.CDLL(lib)
        except OSError:
            continue
        sdl.SDL_Init(0x2000 | 0x200)
        for i in range(sdl.SDL_NumJoysticks()):
            if sdl.SDL_JoystickGetDeviceVendor(i) == int(vid, 16) and sdl.SDL_JoystickGetDeviceProduct(i) == int(pid, 16):
                r = bool(sdl.SDL_IsGameController(i))
                sdl.SDL_Quit()
                return r
        sdl.SDL_Quit()
        return None
    return None


# ---------------------------------------------------------------- A12 (Bluetooth, pelo adb)
def adb(*args, timeout=30):
    p = subprocess.Popen(["adb", "-s", SERIAL_A12, *args], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    try:
        return p.communicate(timeout=timeout)[0]
    except subprocess.TimeoutExpired:
        p.kill()
        return p.communicate()[0]


def ler_getevent_il(texto):
    """`getevent -il` -> controles, com os aparelhos irmaos (sensores e touchpad do mesmo controle, achados pelo nome).
    Nunca guarda location nem id (o MAC do Bluetooth mora ali)."""
    blocos = []
    for bloco in re.split(r"(?m)^add device \d+: ", texto)[1:]:
        campo = lambda k, b=bloco: (re.search(rf"(?m)^\s+{k}\s*:?\s+(\S+)", b) or [None, ""])[1]
        abs_ = {}
        for m in re.finditer(r"(ABS_[A-Z0-9_]+)\s*:\s*value (-?\d+), min (-?\d+), max (-?\d+)(?:, fuzz -?\d+, flat -?\d+, resolution (-?\d+))?", bloco):
            abs_[m.group(1)] = (int(m.group(3)), int(m.group(4)), int(m.group(2)), int(m.group(5) or 0))
        blocos.append({"dev": bloco.split("\n", 1)[0].strip(), "bus": campo("bus"), "vid": campo("vendor"), "pid": campo("product"),
                       "nome": (re.search(r'(?m)^\s+name:\s+"(.*)"', bloco) or [None, ""])[1],
                       "keys": set(re.findall(r"\b((?:BTN|KEY)_[A-Z0-9_]+)\b", bloco)), "abs": abs_,
                       "ff": "FF_RUMBLE" in bloco, "leds": sorted(set(re.findall(r"\b(LED_[A-Z0-9_]+)\b", bloco))),
                       "acel": "INPUT_PROP_ACCELEROMETER" in bloco})
    achados = []
    for b in blocos:
        gamepad = b["keys"] & {"BTN_A", "BTN_SOUTH", "BTN_GAMEPAD", "BTN_TRIGGER", "BTN_JOYSTICK", "BTN_THUMB"}
        if not gamepad or not {"ABS_X", "ABS_Y"} <= set(b["abs"]) or b["acel"]:
            continue
        mesmos = [o for o in blocos if o is not b and o["vid"] == b["vid"] and o["pid"] == b["pid"] and o["nome"].startswith(b["nome"])]
        sens = next((o for o in mesmos if o["acel"] or "Motion Sensors" in o["nome"] or o["nome"].endswith("IMU")), None)
        touch = next((o for o in mesmos if "ABS_MT_POSITION_X" in o["abs"]), None)
        botoes = {nome_botao(k) for k in b["keys"] if k.startswith("BTN_")}
        padrao = {"BTN_SOUTH", "BTN_EAST", "BTN_C", "BTN_NORTH", "BTN_WEST", "BTN_Z", "BTN_TL", "BTN_TR", "BTN_TL2", "BTN_TR2",
                  "BTN_SELECT", "BTN_START", "BTN_MODE", "BTN_THUMBL", "BTN_THUMBR"}
        achados.append({
            "origem": "a12", "dev": b["dev"], "vid": b["vid"], "pid": b["pid"],
            "ligacao": {"0003": "USB (OTG)", "0005": "Bluetooth"}.get(b["bus"], b["bus"]), "nome_hid": nome_seguro(b["nome"]),
            "driver": "android", "botoes_declarados": sorted(botoes),
            "botoes_extras": sorted((botoes - padrao) | {k for k in b["keys"] if k.startswith("KEY_")}),
            "eixos": sorted(b["abs"]), "vibracao": b["ff"], "vibracao_efeitos": None,
            "giroscopio": sens is not None, "touchpad": touch is not None, "luzes": b["leds"], "som_no_controle": None,
            "bateria_pct": None, "bateria_estado": None, "_faixas": b["abs"],
            "_sensores": sens["dev"] if sens else None, "_sensores_faixas": sens["abs"] if sens else {},
            "_touchpad": touch["dev"] if touch else None, "_touchpad_faixas": touch["abs"] if touch else {}})
    return achados


def ler_getevent_lt(texto):
    """`getevent -lt DEV` -> eventos (t em ms, tipo, nome, valor com sinal)."""
    eventos = []
    for m in re.finditer(r"\[\s*([\d.]+)\]\s+EV_(\w+)\s+(\w+)\s+([0-9a-fA-F]{8}|\w+)", texto):
        t = round(float(m.group(1)) * 1000, 3)
        tipo, nome, v = m.group(2), m.group(3), m.group(4)
        try:
            val = int(v, 16)
            val = val - (1 << 32) if val >= 1 << 31 else val
        except ValueError:
            val = {"DOWN": 1, "UP": 0}.get(v, 0)
        tipo = {"ABS": "ABS", "KEY": "KEY", "SYN": "SYN"}.get(tipo)
        if tipo:
            eventos.append((t, tipo, nome_botao(nome) if tipo == "KEY" else nome, val))
    return eventos


def controles_a12():
    if SERIAL_A12 not in adb("devices", timeout=10) and "device" not in adb("get-state", timeout=10):
        return []
    return ler_getevent_il(adb("shell", "getevent -il", timeout=20))


def gravar_a12(c, segundos):
    return ler_getevent_lt(adb("shell", f"timeout {int(segundos)} getevent -lt {c['dev']}", timeout=segundos + 15))


# ---------------------------------------------------------------- sessao
def listar():
    tudo = controles_pc() + controles_a12()
    if not tudo:
        print("Nenhum controle. Cabo ou receptor: no PC. Bluetooth: pareie no A12 (o PC nao tem Bluetooth).")
    for i, c in enumerate(tudo, 1):
        print(f"{i}. {modelo(c['vid'], c['pid'])} | {c['ligacao']} no {'PC' if c['origem'] == 'pc' else 'A12'} | "
              f"{len(c['botoes_declarados'])} botoes, {len(c['eixos'])} eixos | driver {c['driver']}")
    return tudo


def fase(texto, segundos, gravar, c, auto):
    if not auto:
        input(f"\n>>> {texto} (Enter para comecar, {segundos} s)")
    else:
        print(f">>> {texto} ({segundos} s)")
    return gravar(c, segundos)


def pergunta_sim(texto, auto):
    if auto:
        return None
    r = input(f"    {texto} (s/n) ").strip().lower()
    return r.startswith("s") if r else None


def coletar(n=1, auto=False):
    tudo = listar()
    if not tudo or n > len(tudo):
        return 1
    c = tudo[n - 1]
    pc = c["origem"] == "pc"
    gravar = gravar_pc if pc else gravar_a12
    faixas = faixas_pc(c) if pc else c["_faixas"]
    print(f"\nColetando: {modelo(c['vid'], c['pid'])} ({c['ligacao']})")
    if auto:
        evs = gravar(c, 20)
        ev_parado, ev_mov, ev_bot = evs, evs, evs
    else:
        ev_parado = fase("PARADO: solte o controle na mesa, sem tocar em nada", 5, gravar, c, auto)
        ev_mov = fase("MOVIMENTO: gire os DOIS analogicos ate o fim, em circulos, e aperte os gatilhos ate o fundo", 10, gravar, c, auto)
        ev_bot = fase("BOTOES: aperte cada botao uma vez (A B X Y, LB RB, LT RT, Select Start, L3 R3, setas, Home, Captura, "
                      "microfone, paddles de tras se tiver)", 20, gravar, c, auto)
    # --- recursos extras: so o que o controle tem
    sens = touch = None
    vib_ok = vib_sentiu = None
    grava_extra = (lambda dev, s: gravar_dev(dev, s)) if pc else (lambda dev, s: ler_getevent_lt(
        adb("shell", f"timeout {int(s)} getevent -lt {dev}", timeout=s + 15)))
    if c.get("_sensores") and not auto:
        input("\n>>> SENSORES: deixe o controle PARADO na mesa por 3 s e depois GIRE ele no ar em todas as direcoes (Enter, 10 s)")
        f_s = faixas_dev(c["_sensores"]) if pc else c["_sensores_faixas"]
        sens = sensores(grava_extra(c["_sensores"], 10), f_s, 3000)
    if c.get("_touchpad") and not auto:
        input("\n>>> TOUCHPAD: deslize 1 dedo pelos cantos, depois 2 dedos juntos, e CLIQUE o touchpad (Enter, 10 s)")
        f_t = faixas_dev(c["_touchpad"]) if pc else c["_touchpad_faixas"]
        touch = touchpad(grava_extra(c["_touchpad"], 10), f_t)
    if pc and c["vibracao"]:
        if not auto:
            input("\n>>> VIBRACAO: segure o controle; vibra FORTE e depois FRACO (Enter)")
        vib_ok = vibrar_pc(c, 0xC000, 0, 600) and vibrar_pc(c, 0, 0xC000, 600)
        vib_sentiu = pergunta_sim("Sentiu os dois (forte e fraco)?", auto)
    parado = eixos_parados(ev_parado, faixas)
    mov = movimento(ev_mov, faixas, 20 if auto else 10)
    bits = {n: _resolucao_bits(f[0], f[1]) for n, f in faixas.items() if n not in HATS}
    reg = {
        "versao": 2, "ts": time.strftime("%Y-%m-%dT%H:%M:%S"), "origem": c["origem"], "ligacao": c["ligacao"],
        "modelo": modelo(c["vid"], c["pid"]), "vid": c["vid"], "pid": c["pid"], "nome_hid": c["nome_hid"], "driver": c["driver"],
        "botoes_declarados": c["botoes_declarados"], "botoes_extras": c.get("botoes_extras", []), "eixos": c["eixos"],
        "resolucao_bits": bits, "vibracao": c["vibracao"], "vibracao_efeitos": c.get("vibracao_efeitos"),
        "vibracao_tocou": vib_ok, "vibracao_sentida": vib_sentiu, "giroscopio": c["giroscopio"], "sensores": sens,
        "touchpad": c["touchpad"], "touchpad_teste": touch, "luzes": c.get("luzes", []), "som_no_controle": c.get("som_no_controle"),
        "bateria_pct": c["bateria_pct"], "bateria_estado": c.get("bateria_estado"),
        "sdl_reconhece": sdl_reconhece(c["vid"], c["pid"]) if pc else None,
        "parado": parado, "movimento": mov, "botoes": botoes(ev_bot, c["botoes_declarados"]),
        "auto": auto}
    reg["problemas"] = problemas(parado, mov, c["bateria_pct"]) + problemas_extras(sens, touch, vib_sentiu)
    BASE.mkdir(parents=True, exist_ok=True)
    arq = BASE / "controles.jsonl"
    reg["coleta"] = (sum(1 for _ in arq.open()) + 1) if arq.exists() else 1
    with arq.open("a") as f:
        f.write(json.dumps(reg, ensure_ascii=False) + "\n")
    print(f"\nColeta {reg['coleta']}: {reg['modelo']}")
    if "por_s" in mov:
        print(f"  {mov['por_s']} relatorios/s; intervalo mediana {mov['mediana_ms']} ms, p99 {mov['p99_ms']} ms, pior {mov['pior_ms']} ms; "
              f"buracos {mov['buracos']}")
    print(f"  botoes que funcionaram: {len(reg['botoes']['apertados'])} de {len(c['botoes_declarados'])}"
          + (f"; extras: {', '.join(reg['botoes_extras'])}" if reg["botoes_extras"] else ""))
    if bits:
        print("  resolucao: " + ", ".join(f"{n.replace('ABS_', '')} {b} bits" for n, b in sorted(bits.items())))
    recursos = [nome for nome, sim in (("vibracao", c["vibracao"]), ("giroscopio", c["giroscopio"]), ("touchpad", c["touchpad"]),
                                        ("som no controle", c.get("som_no_controle")), ("luzes", bool(c.get("luzes")))) if sim]
    print("  recursos: " + (", ".join(recursos) or "so o basico"))
    if sens:
        print(f"  sensores: {sens.get('por_s')} leituras/s; gravidade {sens.get('gravidade_g', '?')} g; "
              f"deriva parado {sens.get('giro_desvio_parado_gps', '?')} graus/s; pico girando {sens.get('giro_pico_gps', '?')} graus/s")
    if touch:
        print(f"  touchpad: ate {touch['dedos_max']} dedo(s), area {touch['cobertura_x']:.0%} x {touch['cobertura_y']:.0%}, clique {'sim' if touch['clique'] else 'nao'}")
    if reg["sdl_reconhece"] is not None:
        print(f"  Proton/Steam (SDL) reconhece como controle: {'sim' if reg['sdl_reconhece'] else 'NAO (jogo pode nao ver)'}")
    print("  problemas: " + ("; ".join(reg["problemas"]) if reg["problemas"] else "nenhum"))
    resumo()
    return 0


def resumo():
    arq = BASE / "controles.jsonl"
    regs = [json.loads(l) for l in arq.open()] if arq.exists() else []
    por = {}
    for r in regs:
        por.setdefault(r["modelo"], []).append(r)
    linhas = [f"# tel-controles: controles de jogo medidos (gerado {time.strftime('%Y-%m-%d %H:%M:%S')})", "",
              "Coletas do `controle-coleta` (univo-telemetria/scripts). So modelo e medidas; nada de dono, MAC ou serie.",
              "Uso: escolher controle para o ARENA e para as aulas, achar drift, perda no radio e botao morto, comparar ligacoes.", ""]
    for m, rs in sorted(por.items()):
        taxas = [r["movimento"]["por_s"] for r in rs if "por_s" in r.get("movimento", {})]
        p99 = [r["movimento"]["p99_ms"] for r in rs if "p99_ms" in r.get("movimento", {})]
        ligacoes = sorted({r["ligacao"] for r in rs})
        probs = {}
        for r in rs:
            for p in r["problemas"]:
                k = re.sub(r"\d+", "N", p)
                probs[k] = probs.get(k, 0) + 1
        linhas.append(f"## {m}")
        linhas.append(f"- coletas: {len(rs)} (ultima {rs[-1]['ts'][:10]}); ligacao: {', '.join(ligacoes)}; driver: {rs[-1]['driver']}")
        u = rs[-1]
        linhas.append(f"- botoes {len(u['botoes_declarados'])} (extras: {', '.join(u.get('botoes_extras') or []) or 'nenhum'}), "
                      f"eixos {len(u['eixos'])}; resolucao {u.get('resolucao_bits') or '?'}")
        linhas.append(f"- vibracao {u['vibracao']} (sentida: {u.get('vibracao_sentida')}); giroscopio {u['giroscopio']} {u.get('sensores') or ''}; "
                      f"touchpad {u['touchpad']} {u.get('touchpad_teste') or ''}; luzes {u.get('luzes') or 'nenhuma'}; "
                      f"som no controle {u.get('som_no_controle')}; SDL/Proton {u.get('sdl_reconhece')}")
        if taxas:
            linhas.append(f"- relatorios/s mediana {statistics.median(taxas)}; p99 do intervalo mediana {statistics.median(p99)} ms")
        linhas.append("- problemas: " + ("; ".join(f"{k} ({v}x)" for k, v in sorted(probs.items(), key=lambda x: -x[1])) or "nenhum"))
        linhas.append("")
    TOPICOS.mkdir(parents=True, exist_ok=True)
    (TOPICOS / "tel-controles.md").write_text("\n".join(linhas))
    return 0


def main(a):
    if not a or a[0] in ("-h", "--help"):
        print(__doc__)
        return 0
    if a[0] == "listar":
        listar()
        return 0
    if a[0] == "coletar":
        n = int(a[1]) if len(a) > 1 and a[1].isdigit() else 1
        return coletar(n, auto="--auto" in a)
    if a[0] == "resumo":
        return resumo()
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
