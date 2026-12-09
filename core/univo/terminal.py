"""Terminal da conversa (07/12/2026, pedido do Rafael): indicador de que a IA esta trabalhando e FILA de mensagens.

- Indicador: enquanto a IA pensa ou roda um comando, uma linha "univo trabalhando... 12s" gira no comeco da linha
  (some sozinha quando o texto da resposta comeca a aparecer; nunca corta uma linha no meio).
- Fila: o teclado e lido por UMA linha de execucao so. O que o Rafael digita enquanto a IA trabalha NAO aparece
  misturado na resposta (o eco do terminal fica desligado durante o trabalho): ao apertar Enter, a mensagem entra na
  fila ("na fila: ...") e so vai para a IA quando a resposta atual terminar, todas juntas, na ordem.
- Pergunta de autorizacao: espera uma resposta NOVA (o que estava na fila continua na fila).
"""
import itertools
import queue
import sys
import threading
import time

try:
    import termios
except ImportError:  # pragma: no cover - Windows
    termios = None

CINZA, AZUL, FIM = "\033[90m", "\033[38;2;0;120;212m", "\033[0m"
FIM_DA_ENTRADA = object()


class Teclado:
    def __init__(self, entrada=None, saida=None):
        self.entrada = entrada or sys.stdin
        self.saida = saida or sys.stderr
        self.fila = queue.Queue()
        self.respostas = queue.Queue()
        self.ocupado = False
        self.perguntando = False
        self.trava = threading.Lock()
        self._eco_original = None
        threading.Thread(target=self._ler, daemon=True).start()

    def _ler(self):
        while True:
            linha = self.entrada.readline()
            if not linha:
                (self.respostas if self.perguntando else self.fila).put(FIM_DA_ENTRADA)
                return
            linha = linha.rstrip("\n")
            if self.perguntando:
                self.respostas.put(linha)
                continue
            self.fila.put(linha)
            if self.ocupado and linha.strip():
                with self.trava:
                    self.saida.write(f"\r\033[K{CINZA}  na fila (entra quando eu terminar): {linha[:120]}{FIM}\n")
                    self.saida.flush()

    # --- eco do terminal: desligado so enquanto a IA trabalha ---
    def _eco(self, ligado):
        if termios is None or not self.entrada.isatty():
            return
        try:
            fd = self.entrada.fileno()
            atr = termios.tcgetattr(fd)
            if self._eco_original is None:
                self._eco_original = atr[3]
            atr[3] = atr[3] | termios.ECHO if ligado else atr[3] & ~termios.ECHO
            termios.tcsetattr(fd, termios.TCSANOW, atr)
        except (termios.error, OSError, ValueError):
            pass

    def trabalhando(self):
        self.ocupado = True
        self._eco(False)

    def livre(self):
        self.ocupado = False
        self._eco(True)

    def proxima(self):
        """A proxima mensagem: tudo o que estiver na fila vai junto (na ordem). None = fim da entrada (Ctrl+D)."""
        primeira = self.fila.get()
        if primeira is FIM_DA_ENTRADA:
            return None
        partes = [primeira]
        while True:
            try:
                mais = self.fila.get_nowait()
            except queue.Empty:
                break
            if mais is FIM_DA_ENTRADA:
                self.fila.put(FIM_DA_ENTRADA)
                break
            partes.append(mais)
        return "\n".join(p for p in partes if p.strip())

    def pendentes(self):
        return self.fila.qsize()

    def perguntar(self, texto, indicador=None):
        if indicador:
            indicador.limpar()
        self.perguntando = True
        self._eco(True)
        try:
            with self.trava:
                self.saida.write(f"\n{AZUL}[PERGUNTA] {texto}\n  Autoriza? (s/N) {FIM}")
                self.saida.flush()
            r = self.respostas.get()
            return r is not FIM_DA_ENTRADA and r.strip().lower() in ("s", "sim", "y")
        finally:
            self.perguntando = False
            if self.ocupado:
                self._eco(False)

    def restaurar(self):
        self._eco(True)


class Indicador:
    """'univo trabalhando... Ns' no comeco da linha, enquanto nada novo aparece. Thread unica, liga e desliga."""
    QUADROS = "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"

    def __init__(self, saida=None, trava=None, intervalo=0.15):
        self.saida = saida or sys.stderr
        self.trava = trava or threading.Lock()
        self.intervalo = intervalo
        self.ativo = False
        self.na_linha_nova = True
        self.mostrando = False
        self.inicio = time.time()
        self.ultima_saida = 0.0
        self.rotulo = "trabalhando"
        self._parar = threading.Event()
        threading.Thread(target=self._girar, daemon=True).start()

    def comecar(self, rotulo="trabalhando"):
        self.rotulo, self.inicio, self.ativo, self.na_linha_nova = rotulo, time.time(), True, True

    def parar(self):
        self.ativo = False
        self.limpar()

    def limpar(self):
        with self.trava:
            if self.mostrando:
                self.saida.write("\r\033[K")
                self.saida.flush()
                self.mostrando = False

    def saiu_texto(self, texto):
        """Chamar antes de escrever qualquer coisa na tela (o indicador some e volta so em linha nova)."""
        self.limpar()
        self.ultima_saida = time.time()
        if texto:
            self.na_linha_nova = texto.endswith("\n")

    def _girar(self):
        for q in itertools.cycle(self.QUADROS):
            if self._parar.wait(self.intervalo):
                return
            if not self.ativo or not self.na_linha_nova or time.time() - self.ultima_saida < 0.8:
                continue
            with self.trava:
                seg = int(time.time() - self.inicio)
                self.saida.write(f"\r\033[K{CINZA}{q} univo {self.rotulo}... {seg}s  (pode digitar: entra na fila){FIM}")
                self.saida.flush()
                self.mostrando = True
