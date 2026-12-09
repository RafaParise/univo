"""univo-status: as mensagens de status do Univo no Hermes (18/11/2026), sincronizadas com o celular.

Etapa 1 (contextual): o gancho oficial ``pre_llm_call`` recebe o pedido, classifica pelo assunto (palavras-chave do
catalogo, microssegundos, nenhum modelo) e guarda a 1a frase; o 1o spinner do turno a mostra.
Etapa 2 (giro): as frases seguintes vem do catalogo de rotacao (baralho sem repetir) a cada ``intervalo_s``.
O giro roda numa thread por spinner e PARA quando: a resposta chega (o Hermes limpa ou troca o texto do spinner),
uma ferramenta assume o spinner, o turno termina ou e cancelado (``_agent_running`` falso / ``stop()``), ou passa do
tempo maximo. Logica e frases: ``status_univo.py`` e ``frases-status.json`` ao lado (copias da casa-mae
``C:\\Android Embeeded\\scripts\\celular-kit\\status``; o instalar.ps1 recusa copia fora de sincronia).

O Hermes nao tem gancho para o texto do spinner: o plugin troca, em memoria e so neste processo, tres pontos
(``KawaiiSpinner.get_thinking_verbs``/``start``/``stop`` e ``CLIStreamMixin._on_thinking``). Nada no disco do Hermes
muda; se uma versao nova mudar esses nomes, o plugin so registra o aviso no log e o Hermes segue com a skin ``univo``
(mesmas frases, sem a 1a contextual nem o giro dentro de uma chamada longa).
"""
from __future__ import annotations

import importlib.util
import logging
import threading
import time
import weakref
from pathlib import Path

log = logging.getLogger(__name__)
AQUI = Path(__file__).resolve().parent
MAX_GIRO_S = 1800.0   # trava de seguranca: nenhum giro passa de 30 min


def _carregar_logica():
    spec = importlib.util.spec_from_file_location("univo_status_logica", AQUI / "status_univo.py")
    if not spec or not spec.loader:
        raise ImportError("status_univo.py ausente no plugin")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


SU = _carregar_logica()
_trava = threading.Lock()
_st = None
_emitidas: dict[str, float] = {}   # frase -> quando saiu (reconhece o texto do spinner como nosso)


def status():
    global _st
    with _trava:
        if _st is None:
            _st = SU.Status(SU.carregar(AQUI / "frases-status.json"))
        return _st


def _marca(frase: str) -> str:
    with _trava:
        _emitidas[frase] = time.monotonic()
        if len(_emitidas) > 64:
            for f in sorted(_emitidas, key=lambda x: _emitidas[x])[:32]:
                del _emitidas[f]
    return frase


def frase_em(texto) -> str | None:
    """A frase nossa contida no texto do spinner (None = o texto e de outra coisa, ex.: ferramenta)."""
    if not texto or not isinstance(texto, str):
        return None
    with _trava:
        return next((f for f in _emitidas if f in texto), None)


class Giro:
    """Troca a frase de UM spinner a cada intervalo, numa thread que termina sozinha (nunca fica orfa)."""

    def __init__(self):
        self._trava = threading.Lock()
        self._geracao = 0
        self._ev: threading.Event | None = None
        self.thread: threading.Thread | None = None

    def parar(self):
        with self._trava:
            self._geracao += 1
            ev, self._ev = self._ev, None
        if ev:
            ev.set()

    def iniciar(self, texto: str, frase: str, escrever, ainda_vale, intervalo_s: float | None = None):
        self.parar()
        with self._trava:
            geracao, ev = self._geracao, threading.Event()
            self._ev = ev
        prefixo = texto[: texto.find(frase)]   # o rosto do spinner ("[■_■] "), igual em todas as trocas
        passo = float(intervalo_s or status().intervalo_s)

        def laco():
            atual, fim = texto, time.monotonic() + MAX_GIRO_S
            while not ev.wait(passo):
                if geracao != self._geracao or time.monotonic() > fim or not ainda_vale(atual):
                    return
                atual = prefixo + _marca(status().proxima()) + "..."
                try:
                    escrever(atual)
                except Exception:  # noqa: BLE001 - interface fechando: o giro so termina
                    return

        self.thread = threading.Thread(target=laco, daemon=True, name="univo-status-giro")
        self.thread.start()


# ------------------------------------------------------------------------------------------- ganchos e trocas
def _hook_pre_llm_call(**kwargs):
    try:
        status().registrar_pedido(kwargs.get("user_message"))
    except Exception as e:  # noqa: BLE001
        log.debug("univo-status: pedido nao classificado: %s", e)
    return None   # nada entra no contexto do modelo


_originais: dict[str, object] = {}
_giros_tui: "weakref.WeakKeyDictionary[object, Giro]" = weakref.WeakKeyDictionary()


def _instalar():
    from agent.display import KawaiiSpinner as KS

    if not getattr(KS.get_thinking_verbs, "_univo", False):
        _originais["verbos"] = KS.__dict__["get_thinking_verbs"]
        verbos_antes = KS.get_thinking_verbs

        def verbos(cls):
            try:
                return [_marca(status().primeira_ou_proxima())]
            except Exception:  # noqa: BLE001
                return verbos_antes()
        verbos._univo = True
        KS.get_thinking_verbs = classmethod(verbos)

    if not getattr(KS.start, "_univo", False):
        _originais["start"], _originais["stop"] = KS.start, KS.stop
        start_antes, stop_antes = KS.start, KS.stop

        def start(self):
            start_antes(self)
            frase = frase_em(getattr(self, "message", ""))
            if frase and getattr(self, "running", False):
                g = self.__dict__.setdefault("_univo_giro", Giro())
                g.iniciar(self.message, frase, escrever=self.update_text,
                          ainda_vale=lambda t: bool(getattr(self, "running", False)) and self.message == t)

        def stop(self, *a, **k):
            g = self.__dict__.get("_univo_giro")
            if g:
                g.parar()
            return stop_antes(self, *a, **k)
        start._univo = stop._univo = True
        KS.start, KS.stop = start, stop

    try:
        from hermes_cli.cli_stream_mixin import CLIStreamMixin as CLI
    except Exception as e:  # noqa: BLE001 - sem TUI (gateway, ACP): fica so o spinner simples
        log.debug("univo-status: sem CLIStreamMixin (%s)", e)
        return
    if not getattr(CLI._on_thinking, "_univo", False):
        _originais["on_thinking"] = CLI._on_thinking
        antes = CLI._on_thinking

        def _on_thinking(self, text):
            antes(self, text)
            try:
                g = _giros_tui.get(self)
                if g is None:
                    g = _giros_tui[self] = Giro()
                frase = frase_em(text)
                if frase and getattr(self, "_agent_running", True):
                    g.iniciar(text, frase, escrever=lambda t: antes(self, t),
                              ainda_vale=lambda t: bool(getattr(self, "_agent_running", True))
                              and getattr(self, "_spinner_text", t) == t)
                else:
                    g.parar()   # resposta chegou (texto vazio) ou outro aviso tomou o spinner
            except Exception as e:  # noqa: BLE001
                log.debug("univo-status: giro da TUI falhou: %s", e)
        _on_thinking._univo = True
        CLI._on_thinking = _on_thinking


def desinstalar():
    """Devolve os originais (descarregar o plugin ou testes)."""
    from agent.display import KawaiiSpinner as KS
    if "verbos" in _originais:
        KS.get_thinking_verbs = _originais.pop("verbos")
    if "start" in _originais:
        KS.start, KS.stop = _originais.pop("start"), _originais.pop("stop")
    if "on_thinking" in _originais:
        from hermes_cli.cli_stream_mixin import CLIStreamMixin as CLI
        CLI._on_thinking = _originais.pop("on_thinking")
    for g in list(_giros_tui.values()):
        g.parar()


def register(ctx) -> None:
    ctx.register_hook("pre_llm_call", _hook_pre_llm_call)
    try:
        _instalar()
    except Exception as e:  # noqa: BLE001 - versao do Hermes mudou: fica a skin univo, sem a 1a contextual
        log.warning("univo-status: spinner do Hermes nao encontrado (%s); usando so a skin univo", e)
        return
    try:
        ctx.on_unload(desinstalar)
    except Exception:  # noqa: BLE001
        pass
