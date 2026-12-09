"""Politica de permissao do univo-core: proibir vence perguntar, que vence permitir; o resto e permitido.

As listas juntam o deny do Qwen do celular (ponte-pc.py) e o approvals.deny do Hermes, com a regra de 06/12/2026:
o Univo faz tudo, mas comando cru de disco segue proibido e o irreversivel passa pela frase do Rafael no terminal.
"""
import re

PROIBIR = [
    (r"\bdd\b[^|;&]*\bof=/dev/", "gravar direto num disco: use o script do projeto"),
    (r"\bmkfs(\.\w+)?\b|\bwipefs\b|\bsgdisk\b|\bparted\b|\bfdisk\b", "formatar/particionar cru: use o script do projeto"),
    (r"\bfastboot\b|\bheimdall\b|\bodin\d?\b", "gravar firmware cru: use scripts/root/gravar-a12.sh"),
    (r"\bsm\s+partition\b|\bpm\s+move-", "pm move-*/sm partition derrubaram o A12 (27-28/10)"),
    (r"\bpm\s+uninstall\b|\bcmd\s+package\s+uninstall\b", "remover app cru: use lote-pacotes.py --remover"),
    (r"\brm\s+-[a-z]*r[a-z]*f?\s+(/|~|\$home)\s*($|[;&|])", "apagar a raiz ou a pasta pessoal"),
    (r"(^|[\s/])\.env\b|auth\.json|senhas\.kdbx|\.kdbx\b|\.omniroute|id_(rsa|ed25519)\b(?!\.pub)",
     "cofre, chaves e .env: nenhuma IA le"),
    (r"mapao_", "planilha de alunos: nunca"),
    (r"\bgit\s+(reset\s+--hard|clean\s+-[a-z]*f|filter-branch)\b", "desfaz historico do git"),
    (r"\b(shutdown|poweroff|halt)\b|\breboot\b(?!\s+download)", "desligar/reiniciar sem pedido"),
    (r"\binput\s+keyevent\s+(26|223)\b|setdisplaypowermode", "apaga/bloqueia a tela do A12 (04/11)"),
]
PERGUNTAR = [
    # root na POSICAO DE COMANDO (inicio, depois de ; & | ( , de "sh", "exec" ou "sudo"), com ou sem caminho (/system/bin/su)
    (r"(^|[;&|(]\s*|(?<!\S)(sh|exec|sudo)\s+)(\S*/)?(su|magisk|magiskpolicy|resetprop)(\s|$)",
     "root: o Magisk pede o toque do Rafael"),
    (r"\brm\s+-[a-z]*r", "apagar pasta"),
    (r"\bgit\s+push\b", "enviar ao GitHub"),
    (r"\b(pkg|apt|apt-get|dnf|brew|pip3?|npm|flatpak)\s+(install|i|remove|uninstall|upgrade|purge)\b", "instalar/remover programa"),
    (r"\b(wifi|dados|aviao|svc\s+(wifi|data))\b.*\b(desligar|disable|ligar)\b", "mexer na rede pode derrubar a conexao"),
    (r"--aplicar\b|--remover\b|--apply\b|-apply\b", "script do projeto em modo de EXECUTAR (fora da simulacao)"),
    (r"\bcrontab\b|\bsystemctl\b.*\b(disable|mask|stop)\b", "agendamento ou servico"),
    # comando que monta outro comando escondido (a politica le texto; eval/base64 escondem o texto real)
    (r"\beval\b|\bbase64\s+(-d|--decode)\b|\bxxd\s+-r\b", "comando escondido: o Rafael confere"),
]
# RISCO ACEITO (06/12/2026, pedido do Rafael: autonomia como o yolo do Qwen): o que nao casa nas listas RODA. A politica le
# o TEXTO do comando, entao um comando montado de proposito pode escapar dela; a defesa real do irreversivel e a frase no
# terminal (scripts) e o toque no Magisk (root). Isolamento (bubblewrap/proot) fica para a v0.2.
_P = [(re.compile(r), m) for r, m in PROIBIR]
_Q = [(re.compile(r), m) for r, m in PERGUNTAR]


def normalizar(comando):
    """Tira aspas e barras (como o cel: s""u e s\\u viram su) e baixa as maiusculas."""
    c = (comando or "").replace('"', "").replace("'", "").replace("\\", "")
    return c.lower()


def decidir(comando):
    """Devolve (efeito, motivo): efeito em {'proibir', 'perguntar', 'permitir'}."""
    c = normalizar(comando)
    for regra, motivo in _P:
        if regra.search(c):
            return "proibir", motivo
    for regra, motivo in _Q:
        if regra.search(c):
            return "perguntar", motivo
    return "permitir", ""


def caminho_proibido(caminho):
    """Para ler/escrever arquivo: cofre, chaves, .env e planilha de alunos nunca."""
    efeito, motivo = decidir("cat " + str(caminho))
    return motivo if efeito == "proibir" else ""
