import importlib.util
import pathlib

RAIZ = pathlib.Path(__file__).resolve().parents[1]
esp = importlib.util.spec_from_file_location("servidor", RAIZ / "bin" / "servidor.py")
m = importlib.util.module_from_spec(esp)
esp.loader.exec_module(m)


def test_decide():
    assert m.decide("tailscale", None, None) == (False, "celular fora da rede do PC (so pela Tailscale)")  # 05/12: so na mesma rede
    assert m.decide("rede-local", None, None)[0] is True
    assert m.decide(None, None, None)[0] is False
    assert m.decide("dmz", "org.fossify.notes", None) == (True, "celular pela via dmz")
    assert m.decide("tailscale", None, "obs")[0] is False
    assert "ARENA" not in m.decide("cabo", "io.github.rafaparise.arena", None)[1] and m.decide("cabo", "io.github.rafaparise.arena", None)[0] is False


def test_pc_pesado_por_nome_e_por_linha():
    assert m.pc_pesado([("bash", "bash"), ("obs", "/usr/bin/obs")]) == "obs"
    assert m.pc_pesado([("python3", "python3 servidor/arena.py")]) == "servidor/arena.py"
    assert m.pc_pesado([("ffmpeg", "ffmpeg -f x11grab -i :0 saida.mkv")])
    assert m.pc_pesado([("python3", "python3 bin/servidor.py ciclo"), ("bash", "bash")]) is None


def test_frente_celular():
    t = "  topResumedActivity=ActivityRecord{a u0 io.github.rafaparise.arena/.Main t1}"
    assert m.frente_celular(t) == "io.github.rafaparise.arena"
    assert m.frente_celular("") is None


def test_modo_jogo_conta_como_pc_pesado(tmp_path, monkeypatch):
    monkeypatch.setattr(m, "ESTADO", tmp_path)
    assert not m.modo_jogo()
    (tmp_path / "modo-jogo").write_text("1")
    assert m.modo_jogo()
    ativo, motivo = m.decide("dmz", "org.fossify.notes", "modo jogo pedido")
    assert not ativo and "modo jogo" in motivo
