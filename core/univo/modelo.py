"""Cliente OpenAI-compativel (chat/completions com tools), com troca de provedor quando um falha.

v0.2: com `escrever` (funcao que recebe pedacos de texto), pede a resposta em streaming (SSE) e vai mostrando enquanto o
modelo escreve; as chamadas de ferramenta chegam em pedacos e sao montadas por indice. Provedor que ignora o streaming
(devolve JSON comum) tambem funciona.
"""
import json
import re
import urllib.error
import urllib.request

from . import config


class SemModelo(RuntimeError):
    pass


def _req(prov, corpo):
    cab = {"Content-Type": "application/json"}
    chave = config.ler_chave(prov)
    if chave:
        cab["Authorization"] = "Bearer " + chave
    return urllib.request.Request(prov["base_url"].rstrip("/") + "/chat/completions",
                                  data=json.dumps(corpo).encode("utf-8"), headers=cab, method="POST")


def juntar_stream(linhas, escrever):
    """Monta a mensagem final a partir das linhas 'data: {...}' do SSE. Devolve o dict da mensagem do assistente."""
    texto, chamadas = [], {}
    for bruta in linhas:
        linha = bruta.decode("utf-8", errors="replace").strip() if isinstance(bruta, bytes) else bruta.strip()
        if not linha.startswith("data:"):
            continue
        dado = linha[5:].strip()
        if dado == "[DONE]":
            break
        try:
            parte = json.loads(dado)
        except ValueError:
            continue
        for esc in parte.get("choices") or []:
            d = esc.get("delta") or esc.get("message") or {}
            if d.get("content"):
                texto.append(d["content"])
                escrever(d["content"])
            for tc in d.get("tool_calls") or []:
                atual = chamadas.setdefault(tc.get("index", len(chamadas)),
                                            {"id": "", "type": "function", "function": {"name": "", "arguments": ""}})
                if tc.get("id"):
                    atual["id"] = tc["id"]
                fn = tc.get("function") or {}
                atual["function"]["name"] += fn.get("name") or ""
                atual["function"]["arguments"] += fn.get("arguments") or ""
    msg = {"role": "assistant", "content": "".join(texto)}
    if chamadas:
        msg["tool_calls"] = [chamadas[k] for k in sorted(chamadas)]
    return msg


def _chamar(prov, corpo, timeout, escrever):
    if escrever:
        corpo = dict(corpo, stream=True)
    with urllib.request.urlopen(_req(prov, corpo), timeout=timeout) as r:
        if escrever and "text/event-stream" in r.headers.get("Content-Type", ""):
            return juntar_stream(r, escrever)
        dados = json.loads(r.read().decode("utf-8"))
    msg = dados["choices"][0]["message"]
    if escrever and msg.get("content"):
        escrever(msg["content"])
    return msg


_BLOCO = re.compile(r"<tool_call>\s*(.*?)\s*</tool_call>|```(?:json)?\s*(.*?)\s*```", re.S)


def recuperar_chamadas(msg, ferramentas):
    """Modelos pequenos (Qwen 7B local) e alguns gratuitos (Cloudflare Playground) escrevem a chamada de ferramenta
    como TEXTO (```json {...}``` ou <tool_call>{...}</tool_call>). So vira chamada se a resposta INTEIRA for isso e o
    nome for de uma ferramenta oferecida: JSON de exemplo no meio de uma explicacao segue texto. A politica vale igual."""
    texto = (msg.get("content") or "").strip()
    if msg.get("tool_calls") or not texto or not ferramentas:
        return msg
    nomes = {(f.get("function") or {}).get("name") for f in ferramentas}
    pedacos = [a or b for a, b in _BLOCO.findall(texto)] if _BLOCO.sub("", texto).strip() == "" else [texto]
    chamadas = []
    for pedaco in pedacos:
        try:
            dado = json.loads(pedaco)
        except ValueError:
            return msg
        for item in dado if isinstance(dado, list) else [dado]:
            if not isinstance(item, dict) or item.get("name") not in nomes:
                return msg
            args = item.get("arguments", item.get("parameters", {}))
            if isinstance(args, str):
                try:
                    args = json.loads(args)
                except ValueError:
                    return msg
            if not isinstance(args, dict):
                return msg
            chamadas.append({"id": f"texto-{len(chamadas)}", "type": "function",
                             "function": {"name": item["name"], "arguments": json.dumps(args, ensure_ascii=False)}})
    if not chamadas:
        return msg
    return dict(msg, content="", tool_calls=chamadas)


def conversar(mensagens, ferramentas, cfg, preferido=None, escrever=None):
    """Tenta os provedores na ordem (o preferido primeiro). Devolve (mensagem do assistente, nome do provedor)."""
    provs = list(cfg["provedores"])
    if preferido:
        provs.sort(key=lambda p: p["nome"] != preferido)
    erros = []
    for prov in provs:
        corpo = {"model": prov["modelo"], "messages": mensagens, "temperature": 0.2}
        if ferramentas:
            corpo["tools"] = ferramentas
        try:
            msg = _chamar(prov, corpo, cfg.get("timeout_modelo", 300), escrever)
            return recuperar_chamadas(msg, ferramentas), prov["nome"]
        except urllib.error.HTTPError as e:
            erros.append(f"{prov['nome']}: HTTP {e.code}")
        except (urllib.error.URLError, OSError, ValueError, KeyError, IndexError) as e:
            erros.append(f"{prov['nome']}: {type(e).__name__}")
    raise SemModelo("nenhum modelo respondeu (" + "; ".join(erros) + ")")
