"""Roda DENTRO do Python do Hermes (o test_status_hermes.py chama): carrega o plugin univo-status de verdade sobre o
codigo instalado do Hermes e imprime um JSON com o que aconteceu. Nao abre modelo, rede nem a TUI."""
import importlib.util
import json
import os
import sys
import threading
import time

HERMES = os.path.join(os.environ["LOCALAPPDATA"], "hermes", "hermes-agent")
PLUGIN = sys.argv[1]
sys.path.insert(0, HERMES)
import hermes_bootstrap  # noqa: E402,F401  (dependencias do Hermes no sys.path)
from agent.display import KawaiiSpinner as KS  # noqa: E402
from hermes_cli.cli_stream_mixin import CLIStreamMixin as CLI  # noqa: E402

r = {}
verbos_original = KS.get_thinking_verbs()


def falso_on_thinking(self, text):   # o _on_thinking verdadeiro precisa da TUI; este so guarda o texto
    self._spinner_text = text or ""
    self.vistos.append(text)


CLI._on_thinking = falso_on_thinking

spec = importlib.util.spec_from_file_location("univo_status_plugin", os.path.join(PLUGIN, "__init__.py"))
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


class Ctx:
    def __init__(self):
        self.hooks, self.descarregar = {}, []

    def register_hook(self, nome, fn):
        self.hooks[nome] = fn

    def on_unload(self, fn):
        self.descarregar.append(fn)


ctx = Ctx()
mod.register(ctx)
mod.register(ctx)   # registrar 2 vezes nao embrulha 2 vezes
r["ganchos"] = sorted(ctx.hooks)
st = mod.status()
st.intervalo_s = 0.15

# etapa 1: o pedido vira a 1a frase do 1o spinner; depois, rotacao
r["retorno_gancho"] = ctx.hooks["pre_llm_call"](user_message="o script deu erro de novo", session_id="x")
r["primeira"] = KS.get_thinking_verbs()
r["segunda"] = KS.get_thinking_verbs()
r["erro"] = mod.SU.frases_da_categoria("erro", st.cat)
r["rotacao"] = st.cat["rotacao"]

# spinner simples (hermes chat -q): gira enquanto roda e para no stop()
sp = KS("[■_■] " + r["segunda"][0] + "...", print_fn=lambda *_: None)
sp.start()
time.sleep(0.5)
r["spinner_trocou"] = sp.message != "[■_■] " + r["segunda"][0] + "..."
r["spinner_prefixo"] = sp.message.startswith("[■_■] ")
g = sp.__dict__.get("_univo_giro")
sp.stop()
time.sleep(0.05)
r["spinner_thread_viva"] = bool(g and g.thread and g.thread.is_alive())
msg = sp.message
time.sleep(0.4)
r["spinner_parado"] = sp.message == msg

# TUI: gira so enquanto o texto do spinner e nosso e o turno roda
class Tela(CLI):
    pass


t = Tela()
t.vistos, t._agent_running = [], True
CLI._on_thinking(t, "(¬_¬) " + mod._marca(st.proxima()) + "...")
time.sleep(0.5)
r["tui_trocas"] = len(t.vistos)
CLI._on_thinking(t, "")            # resposta chegou: o Hermes limpa o spinner
n = len(t.vistos)
time.sleep(0.4)
r["tui_parou_na_resposta"] = len(t.vistos) == n
CLI._on_thinking(t, "[o_o] " + mod._marca(st.proxima()) + "...")
time.sleep(0.2)
t._agent_running = False           # turno cancelado (Esc / Ctrl+C)
time.sleep(0.1)
n = len(t.vistos)
time.sleep(0.4)
r["tui_parou_no_cancelar"] = len(t.vistos) == n
CLI._on_thinking(t, "(-_-) " + mod._marca(st.proxima()) + "...")
t._agent_running = True
t._spinner_text = "🔧 terminal: dir"   # ferramenta tomou o spinner
n = len(t.vistos)
time.sleep(0.4)
r["tui_parou_na_ferramenta"] = len(t.vistos) == n
r["threads_giro"] = sum(1 for th in threading.enumerate() if th.name == "univo-status-giro" and th.is_alive())

for fn in ctx.descarregar:
    fn()
r["desfeito"] = KS.get_thinking_verbs() == verbos_original and CLI._on_thinking is falso_on_thinking
print(json.dumps(r, ensure_ascii=False))
