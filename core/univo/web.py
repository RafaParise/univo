"""Univo Chat do PC (09/12/2026, pedido do Rafael: "univo chat android (logo windows)").

Uma página local no navegador (Chromium em modo app), preto e azul, que conversa com a MESMA sessão do univo-core do
terminal: mesmas travas, mesmo saber, mesmas sessões em DADOS/sessoes (retomar uma conversa do terminal ou do chat do
celular funciona). Só biblioteca padrão; roda igual no Linux e no Windows.

  univo chat              abre o servidor (127.0.0.1:20150) e o navegador
  univo chat --sem-abrir  só o servidor

Segurança: escuta só em 127.0.0.1; toda chamada à API exige o cabeçalho X-Univo com o token desta execução e o Host
certo (contra DNS rebinding). O token NUNCA vai na página: chega ao navegador só no endereço de abertura, depois do "#"
(o fragmento não sai do navegador), e fica num arquivo que só o dono lê (DADOS/chat.token, 0600) para a 2ª abertura.
Outro programa local que baixe a página não ganha o token; outro site não manda o cabeçalho sem preflight (não atendido). Pergunta de confirmação de ferramenta (o "Autoriza?" do terminal) vira botões Sim/Não;
sem resposta em 5 min = Não.
"""
import http.server
import json
import pathlib
import secrets
import threading
import urllib.parse
import webbrowser

from . import config, mcp, modelo, nucleo

PORTA = 20150
ESPERA_PERGUNTA_S = 300
FONTES = [pathlib.Path.home() / ".local/share/fonts/a12-retro/univo.ttf",
          pathlib.Path.home() / "AppData/Local/Microsoft/Windows/Fonts/univo.ttf"]


class Trabalho:
    """Um pedido em andamento: texto que chega aos poucos, ferramentas usadas, pergunta pendente, resposta final."""

    def __init__(self):
        self.parcial: str = ""
        self.ferramentas: list = []
        self.final: str | None = None
        self.erro: str | None = None
        self.nome: str | None = None
        self.pergunta, self._resposta, self._evento = None, False, threading.Event()
        self.trava = threading.Lock()

    def escrever(self, t):
        with self.trava:
            self.parcial += t

    def mostrar(self, tipo, nome, args, prov):
        with self.trava:
            self.ferramentas.append(f"{nome} {json.dumps(args, ensure_ascii=False)[:140]} ({prov})")

    def perguntar(self, texto):
        with self.trava:
            self.pergunta = texto
            self._evento.clear()
        ok = self._evento.wait(ESPERA_PERGUNTA_S) and self._resposta
        with self.trava:
            self.pergunta = None
        return bool(ok)

    def responder(self, sim):
        self._resposta = bool(sim)
        self._evento.set()

    def estado(self):
        with self.trava:
            return {"parcial": self.parcial, "ferramentas": list(self.ferramentas), "pergunta": self.pergunta,
                    "final": self.final, "erro": self.erro, "pronto": self.final is not None or self.erro is not None}


class Servidor:
    def __init__(self, cfg=None, conectores=None, fabrica=None):
        self.cfg = cfg if cfg is not None else config.carregar()
        self.conectores = conectores
        self.token = secrets.token_urlsafe(24)
        self.sessoes, self.trabalhos = {}, {}
        self.trava = threading.Lock()
        # fabrica(trabalho, arquivo) -> objeto com .perguntar(texto) e .arquivo (os testes trocam por uma falsa)
        self.fabrica = fabrica or self._sessao_real

    def _sessao_real(self, trab, arquivo):
        return nucleo.Sessao(self.cfg, trab.perguntar, trab.mostrar, None, arquivo, conectores=self.conectores,
                             escrever=trab.escrever)

    def lista(self):
        """As 30 conversas mais recentes: nome do arquivo e um título (data + começo da 1ª fala)."""
        pasta = config.DADOS / "sessoes"
        if not pasta.is_dir():
            return []
        saida = []
        for f in sorted(pasta.glob("*.jsonl"), key=lambda f: f.stat().st_mtime, reverse=True)[:30]:
            falas = self.mensagens(f.stem)
            primeira = next((m["texto"] for m in falas if m["quem"] == "voce"), "")
            n = f.stem
            data = f"{n[6:8]}/{n[4:6]} {n[9:11]}:{n[11:13]}" if len(n) >= 15 and n[:8].isdigit() else n
            saida.append({"nome": n, "titulo": (data + " " + " ".join(primeira.split())[:34]).strip()})
        return saida

    def mensagens(self, nome):
        arq = self._arquivo(nome)
        msgs = []
        if arq and arq.is_file():
            for linha in arq.read_text(encoding="utf-8").splitlines():
                try:
                    m = json.loads(linha)
                except ValueError:
                    continue
                if m.get("role") in ("user", "assistant") and (m.get("content") or "").strip():
                    if m["role"] == "user" and m["content"].startswith("(Trechos do SEU saber"):
                        continue
                    msgs.append({"quem": "voce" if m["role"] == "user" else "univo", "texto": m["content"]})
        return msgs

    @staticmethod
    def _arquivo(nome):
        if not nome or not all(c.isalnum() or c in "-_" for c in nome):
            return None
        return config.DADOS / "sessoes" / f"{nome}.jsonl"

    def pedir(self, nome, texto):
        trab = Trabalho()
        tid = secrets.token_hex(8)
        with self.trava:
            self.trabalhos[tid] = trab
            sess = self.sessoes.get(nome) if nome else None

        def rodar():
            try:
                s = sess
                if s is None:
                    s = self.fabrica(trab, self._arquivo(nome) if nome else None)
                    with self.trava:
                        self.sessoes[s.arquivo.stem] = s
                trab.nome = s.arquivo.stem
                # sessão reaproveitada: texto, ferramentas e perguntas vão para o trabalho DESTE pedido
                s.escrever, s.mostrar = trab.escrever, trab.mostrar
                if hasattr(s, "caixa"):
                    s.caixa.perguntar = trab.perguntar
                trab.final = s.perguntar(texto)
            except modelo.SemModelo as e:
                trab.erro = f"sem modelo: {e}"
            except Exception as e:  # noqa: BLE001 - o erro vai para a tela, o servidor segue
                trab.erro = f"{type(e).__name__}: {e}"

        trab.nome = nome
        threading.Thread(target=rodar, daemon=True).start()
        return tid


ARQ_TOKEN = "chat.token"


def gravar_token(token):
    """Token desta execução num arquivo só do dono (a 2ª abertura do atalho lê daqui)."""
    import os
    arq = config.DADOS / ARQ_TOKEN
    arq.parent.mkdir(parents=True, exist_ok=True)
    fd = os.open(arq, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, "w") as f:
        f.write(token)
    try:
        os.chmod(arq, 0o600)
    except OSError:
        pass
    return arq


def ler_token():
    try:
        return (config.DADOS / ARQ_TOKEN).read_text().strip()
    except OSError:
        return ""


def criar_http(srv, porta=PORTA):
    hosts = set()  # preenchido depois de abrir a porta (porta 0 = qualquer livre, nos testes)

    class H(http.server.BaseHTTPRequestHandler):
        def log_message(self, format, *args):  # noqa: A002 - nome da classe base; nada vai para a tela
            pass

        def _resp(self, codigo, corpo, tipo="application/json; charset=utf-8"):
            dados = corpo if isinstance(corpo, bytes) else json.dumps(corpo, ensure_ascii=False).encode("utf-8")
            self.send_response(codigo)
            self.send_header("Content-Type", tipo)
            self.send_header("Content-Length", str(len(dados)))
            self.send_header("Cache-Control", "no-store")
            self.send_header("X-Content-Type-Options", "nosniff")
            self.send_header("Content-Security-Policy", "default-src 'self'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; font-src 'self'")
            self.end_headers()
            self.wfile.write(dados)

        def _ok_host(self):
            return self.headers.get("Host", "") in hosts

        def _ok_api(self):
            return self._ok_host() and secrets.compare_digest(self.headers.get("X-Univo", ""), srv.token)

        def do_GET(self):
            u = urllib.parse.urlparse(self.path)
            q = urllib.parse.parse_qs(u.query)
            if not self._ok_host():
                return self._resp(403, {"erro": "host"})
            if u.path == "/":
                return self._resp(200, PAGINA.encode("utf-8"), "text/html; charset=utf-8")
            if u.path == "/fonte.ttf":
                for f in FONTES:
                    if f.is_file():
                        return self._resp(200, f.read_bytes(), "font/ttf")
                return self._resp(404, {"erro": "sem fonte"})
            if not self._ok_api():
                return self._resp(403, {"erro": "token"})
            if u.path == "/api/sessoes":
                return self._resp(200, {"sessoes": srv.lista()})
            if u.path == "/api/sessao":
                return self._resp(200, {"mensagens": srv.mensagens((q.get("nome") or [""])[0])})
            if u.path == "/api/trabalho":
                t = srv.trabalhos.get((q.get("id") or [""])[0])
                if not t:
                    return self._resp(404, {"erro": "trabalho"})
                e = t.estado()
                e["nome"] = getattr(t, "nome", None)
                return self._resp(200, e)
            return self._resp(404, {"erro": "caminho"})

        def do_POST(self):
            if not self._ok_api():
                return self._resp(403, {"erro": "token"})
            try:
                n = min(int(self.headers.get("Content-Length", "0")), 200_000)
                corpo = json.loads(self.rfile.read(n) or b"{}")
            except ValueError:
                return self._resp(400, {"erro": "json"})
            u = urllib.parse.urlparse(self.path)
            if u.path == "/api/pedir":
                texto = (corpo.get("texto") or "").strip()
                if not texto:
                    return self._resp(400, {"erro": "vazio"})
                return self._resp(200, {"id": srv.pedir(corpo.get("nome") or None, texto)})
            if u.path == "/api/responder":
                t = srv.trabalhos.get(corpo.get("id", ""))
                if not t:
                    return self._resp(404, {"erro": "trabalho"})
                t.responder(corpo.get("sim") is True)
                return self._resp(200, {"ok": True})
            return self._resp(404, {"erro": "caminho"})

    httpd = http.server.ThreadingHTTPServer(("127.0.0.1", porta), H)
    p = httpd.server_address[1]
    hosts.update({f"127.0.0.1:{p}", f"localhost:{p}"})
    return httpd


def comando(argv):
    abrir = "--sem-abrir" not in argv
    porta = PORTA
    url = f"http://127.0.0.1:{porta}/"
    try:
        srv = Servidor(conectores=mcp.Conectores(config.carregar()))
        httpd = criar_http(srv, porta)
    except OSError:
        # já aberto: só mostra a janela, com o token que o servidor aberto gravou
        print(f"univo chat já está aberto em {url}")
        if abrir:
            _abrir(f"{url}#t={ler_token()}")
        return 0
    gravar_token(srv.token)
    print(f"univo chat em {url}  (Ctrl+C fecha; o token está em {config.DADOS / ARQ_TOKEN})")
    if abrir:
        threading.Timer(0.6, _abrir, args=(f"{url}#t={srv.token}",)).start()
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        pass
    return 0


def _abrir(url):
    import shutil
    import subprocess
    for nav in ("chromium-browser", "chromium", "google-chrome", "msedge"):
        exe = shutil.which(nav)
        if exe:
            subprocess.Popen([exe, f"--app={url}", "--window-size=900,900"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            return
    flatpak = shutil.which("flatpak")
    if flatpak and subprocess.run([flatpak, "info", "org.chromium.Chromium"], capture_output=True).returncode == 0:
        subprocess.Popen([flatpak, "run", "org.chromium.Chromium", f"--app={url}"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        return
    webbrowser.open(url)


PAGINA = r"""<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Univo Chat</title>
<style>
@font-face{font-family:Univo;src:url(/fonte.ttf)}
*{box-sizing:border-box}
html,body{margin:0;height:100%;background:#000;color:#fff;font-family:Univo,monospace;font-size:18px;image-rendering:pixelated}
#app{display:flex;height:100%}
#lado{width:220px;border-right:2px solid #0078D4;overflow:auto;padding:8px}
#lado button{display:block;width:100%;margin:4px 0;text-align:left}
#main{flex:1;display:flex;flex-direction:column;min-width:0}
#topo{padding:8px 12px;border-bottom:2px solid #0078D4;color:#0078D4}
#msgs{flex:1;overflow:auto;padding:12px}
.m{margin:10px 0;padding:8px 10px;border:2px solid #0078D4;white-space:pre-wrap;word-wrap:break-word}
.voce{background:#0078D4;color:#fff;margin-left:15%}
.univo{background:#000;margin-right:5%}
.ferr{color:#7fb6e6;font-size:14px}
#pergunta{display:none;border:2px solid #fff;padding:10px;margin:8px 12px;background:#0078D4}
#form{display:flex;border-top:2px solid #0078D4}
textarea{flex:1;background:#000;color:#fff;border:0;padding:10px;font:inherit;resize:none;height:72px}
button{background:#000;color:#fff;border:2px solid #0078D4;font:inherit;padding:6px 12px;cursor:pointer}
button:hover,button:focus{background:#0078D4;outline:none}
@media (max-width:700px){#lado{display:none}}
</style></head><body><div id="app">
<div id="lado"><button id="nova">+ conversa nova</button><div id="lista"></div></div>
<div id="main"><div id="topo">UNIVO CHAT <span id="sess"></span></div>
<div id="msgs"></div>
<div id="pergunta"><div id="ptexto"></div><br><button id="psim">Sim, autorizo</button> <button id="pnao">Não</button></div>
<form id="form"><textarea id="t" placeholder="Escreva e aperte Enter (Shift+Enter = nova linha)"></textarea><button>Enviar</button></form>
</div></div>
<script>
const m=location.hash.match(/t=([A-Za-z0-9_-]+)/);if(m){sessionStorage.setItem("ut",m[1]);history.replaceState(null,"","/")}
const T=sessionStorage.getItem("ut")||"";let nome=null,trab=null;
if(!T)document.addEventListener("DOMContentLoaded",()=>{document.getElementById("msgs").textContent="Abra pelo atalho Univo Chat (o endereço sozinho não traz a chave)."});
const H={"X-Univo":T,"Content-Type":"application/json"};
const $=id=>document.getElementById(id);
function bolha(quem,texto,cls){const d=document.createElement("div");d.className="m "+(cls||quem);d.textContent=texto;$("msgs").appendChild(d);$("msgs").scrollTop=1e9;return d}
async function api(c,o){const r=await fetch(c,Object.assign({headers:H},o||{}));return r.json()}
async function lista(){const j=await api("/api/sessoes");$("lista").innerHTML="";for(const s of j.sessoes){const b=document.createElement("button");b.textContent=s.titulo;b.title=s.nome;b.onclick=()=>abrir(s.nome);$("lista").appendChild(b)}}
async function abrir(s){nome=s;$("sess").textContent="· "+s;$("msgs").innerHTML="";const j=await api("/api/sessao?nome="+encodeURIComponent(s));for(const m of j.mensagens)bolha(m.quem,m.texto)}
$("nova").onclick=()=>{nome=null;$("sess").textContent="· nova";$("msgs").innerHTML=""};
$("t").addEventListener("keydown",e=>{if(e.key==="Enter"&&!e.shiftKey){e.preventDefault();$("form").requestSubmit()}});
$("form").onsubmit=async e=>{e.preventDefault();const texto=$("t").value.trim();if(!texto||trab)return;$("t").value="";bolha("voce",texto);
 const j=await api("/api/pedir",{method:"POST",body:JSON.stringify({nome,texto})});trab=j.id;acompanhar(bolha("univo","..."))};
async function acompanhar(d){let fer=null;for(;;){await new Promise(r=>setTimeout(r,500));const e=await api("/api/trabalho?id="+trab);
 if(e.ferramentas.length){if(!fer){fer=document.createElement("div");fer.className="ferr";d.before(fer)}fer.textContent=e.ferramentas.map(f=>"> "+f).join("\n")}
 d.textContent=e.final||e.parcial||(e.erro?"":"...");if(e.erro)d.textContent="univo: "+e.erro;
 if(e.pergunta){$("ptexto").textContent=e.pergunta;$("pergunta").style.display="block"}else $("pergunta").style.display="none";
 $("msgs").scrollTop=1e9;if(e.pronto){if(e.nome&&!nome){nome=e.nome;$("sess").textContent="· "+nome}trab=null;lista();return}}}
async function responder(sim){await api("/api/responder",{method:"POST",body:JSON.stringify({id:trab,sim})});$("pergunta").style.display="none"}
$("psim").onclick=()=>responder(true);$("pnao").onclick=()=>responder(false);
lista();$("t").focus();
</script></body></html>
"""
