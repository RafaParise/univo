#!/usr/bin/env python3
"""pc — a mao do univo-windows no PC do Rafael (o `cel` do celular, versao Windows). F2 do PLANO, 05/11/2026.

Analogia: o Univo e o motorista; este comando e o volante. Ler o painel, virar UMA vez, olhar de novo.

  python pc.py status                       CPU, RAM, discos, bateria, Wi-Fi (sem nome de rede), Tailscale, pesados
  python pc.py abrir [TELA]                 abre a tela do Windows (sem TELA: lista as telas conhecidas)
  python pc.py procurar TEXTO               programas do Iniciar, telas do Windows e arquivos (Area de trabalho,
                                            Documentos, Downloads)
  python pc.py apps [TEXTO]                 programas instalados (registro do Windows, sem internet)
  python pc.py instalar ID [--aplicar]      winget, so para o usuario (--scope user); sem --aplicar mostra o editor
  python pc.py volume mais|menos [N] | mudo teclas de volume do Windows (N toques de 2%)
  python pc.py energia [status|economia|equilibrado|desempenho|voltar] [--aplicar]
  python pc.py lembrete HH:MM TEXTO [--aplicar] | lembretes | lembrete-apagar NOME
                                            tarefa agendada "Univo-..." que mostra uma janela com o texto
  python pc.py rotina NOME diario HH:MM|semanal DIA HH:MM|entrar abrir ALVO|lembrete TEXTO [--aplicar]
                                            rotina "Univo-rotina-NOME" (ALVO: tela, https:// ou programa do Iniciar)
  python pc.py rotinas | rotina-apagar NOME
  python pc.py limpar-temp                  mostra o que ha na TEMP com mais de 7 dias (apagar: o Rafael roda
                                            C:\\Android Embeeded\\scripts\\limpar-temp.cmd)
  Operar janelas (o "ler e tocar" do celular, pela UI Automation do Windows):
  python pc.py janelas                      janelas abertas, numeradas
  python pc.py ler N|"titulo"               botoes e campos da janela, numerados (guarda qual janela foi)
  python pc.py tocar N|"texto"              aperta um item da ultima janela lida (RECUSA botao sem volta)
  python pc.py digitar N "texto"            escreve no campo N (recusa campo de senha)
  python pc.py tecla enter|esc|tab|cima|baixo|esquerda|direita|espaco|apagar

Desfazer: lembrete-apagar NOME; energia voltar --aplicar; instalar se desfaz com `winget uninstall` (so com o "sim"
do Rafael); o resto so le ou so abre telas. Tudo que muda algo pede --aplicar (sem ele: simulacao).
Nunca: senha, conta, Defender, firewall, registro de sistema, disco, desinstalar, desligar ou reiniciar o PC.
"""
import json
import os
import pathlib
import re
import subprocess
import sys
import time
import unicodedata

ESTADO_DIR = pathlib.Path(os.environ.get("UNIVO_PC_ESTADO") or
                          pathlib.Path(os.environ.get("LOCALAPPDATA", str(pathlib.Path.home()))) / "univo-windows")
PS = os.path.join(os.environ.get("SystemRoot", r"C:\Windows"), "System32", "WindowsPowerShell", "v1.0", "powershell.exe")

TELAS = {
    "wifi": "ms-settings:network-wifi", "rede": "ms-settings:network-status", "vpn": "ms-settings:network-vpn",
    "bluetooth": "ms-settings:bluetooth", "som": "ms-settings:sound", "volume-apps": "ms-settings:apps-volume",
    "tela": "ms-settings:display", "energia": "ms-settings:powersleep", "bateria": "ms-settings:batterysaver",
    "armazenamento": "ms-settings:storagesense", "apps": "ms-settings:appsfeatures", "padrao": "ms-settings:defaultapps",
    "inicializacao": "ms-settings:startupapps", "atualizacao": "ms-settings:windowsupdate",
    "notificacoes": "ms-settings:notifications", "data": "ms-settings:dateandtime", "idioma": "ms-settings:regionlanguage",
    "teclado": "ms-settings:typing", "mouse": "ms-settings:mousetouchpad", "impressoras": "ms-settings:printers",
    "camera": "ms-settings:privacy-webcam", "microfone": "ms-settings:privacy-microphone", "privacidade": "ms-settings:privacy",
    "sobre": "ms-settings:about", "personalizar": "ms-settings:personalization", "fundo": "ms-settings:personalization-background",
    "cores": "ms-settings:colors", "jogos": "ms-settings:gaming-gamemode", "projetar": "ms-settings:project",
    "seguranca": "windowsdefender:", "tarefas": "taskmgr", "agendador": "taskschd.msc",
}
ENERGIA = {"equilibrado": "381b4222-f694-41f0-9685-ff5bb260df2e", "economia": "a1841308-3541-4fab-bc81-f71556f20b4a",
           "desempenho": "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"}
TECLAS = {"enter": "{ENTER}", "esc": "{ESC}", "tab": "{TAB}", "cima": "{UP}", "baixo": "{DOWN}", "esquerda": "{LEFT}",
          "direita": "{RIGHT}", "espaco": " ", "apagar": "{BS}"}
# Botao sem volta: o Rafael aperta com a mao dele (a mesma lista do `cel` do celular, mais as do PC).
PERIGO = re.compile(r"desinstal|excluir|apagar|remover|formatar|redefinir|restaurar (o )?padr|restaurar config|limpar (os )?dados|"
                    r"limpar armazen|pagar|pagamento|comprar|compra|assinar|assinatura|\bpix\b|transferir|transferencia|"
                    r"enviar dinheiro|permitir depura|sempre permitir|desligar|reiniciar|uninstall|delete|erase|reset|"
                    r"\bpay\b|\bbuy\b|purchase|subscribe|power off|restart|factory|sair da conta|sign out|esvaziar|"
                    r"empty recycle|shut ?down|descartar|discard|lixeira|recycle bin|\bremove\b|desconectar conta")
ID_WINGET = re.compile(r"^[A-Za-z0-9][A-Za-z0-9.\-_+]{1,80}$")
TEXTO_OK = re.compile(r"^[^\x00-\x1f]{1,200}$")

_roda = subprocess.run  # os testes trocam por um falso
_abre = getattr(os, "startfile", None)


def limpo(t):
    return unicodedata.normalize("NFKD", t or "").encode("ascii", "ignore").decode().lower()


def ps(script, dados=None):
    """Roda PowerShell 5.1 (o do Windows: tem a UI Automation). Os dados vao por variavel de ambiente em JSON, nunca
    colados no texto do script (texto do Rafael nao vira comando)."""
    amb = dict(os.environ, UNIVO_ARG=json.dumps(dados or {}, ensure_ascii=False))
    r = _roda([PS, "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command",
               "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $A = $env:UNIVO_ARG | ConvertFrom-Json; " + script],
              capture_output=True, text=True, encoding="utf-8", errors="replace", env=amb, timeout=120)
    return r.returncode, (r.stdout or "").strip(), (r.stderr or "").strip()


def ps_json(script, dados=None):
    rc, out, err = ps(script, dados)
    if rc != 0:
        raise RuntimeError(err.splitlines()[0] if err else "PowerShell falhou (%d)" % rc)
    linhas = [l for l in out.splitlines() if l.strip()]
    return json.loads(linhas[-1]) if linhas else None


def guarda(nome, valor):
    ESTADO_DIR.mkdir(parents=True, exist_ok=True)
    (ESTADO_DIR / (nome + ".json")).write_text(json.dumps(valor, ensure_ascii=False), encoding="utf-8")


def le(nome):
    try:
        return json.loads((ESTADO_DIR / (nome + ".json")).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None


# ---------------------------------------------------------------- status
PS_STATUS = r"""
$os = Get-CimInstance Win32_OperatingSystem
$cpu = [int](Get-CimInstance Win32_Processor | Measure-Object LoadPercentage -Average).Average
$discos = @(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' | ForEach-Object { @{ letra=$_.DeviceID; livre=[math]::Round($_.FreeSpace/1GB,1); total=[math]::Round($_.Size/1GB,1) } })
$b = Get-CimInstance Win32_Battery | Select-Object -First 1
$bat = if ($b) { @{ carga=[int]$b.EstimatedChargeRemaining; tomada=($b.BatteryStatus -eq 2) } } else { $null }
$n = Get-NetAdapter -Physical -ErrorAction SilentlyContinue | Where-Object { $_.MediaType -match '802.11' -or $_.Name -match 'Wi-?Fi' } | Select-Object -First 1
# netsh wlan pede a LOCALIZACAO do Windows (desligada neste PC): o adaptador diz o estado e a velocidade sem ela
$wifi = if ($n) { @{ estado=[string]$n.Status; velocidade=[string]$n.LinkSpeed } } else { @{} }
$ts = $null; try { $j = tailscale status --json 2>$null | ConvertFrom-Json; $ts = [bool]$j.Self.Online } catch {}
$p = @(Get-Process | Sort-Object WS -Descending | Select-Object -First 5 | ForEach-Object { @{ nome=$_.Name; mb=[int]($_.WS/1MB) } })
@{ cpu=$cpu; ram_total=[math]::Round($os.TotalVisibleMemorySize/1MB,1); ram_livre=[math]::Round($os.FreePhysicalMemory/1MB,1);
   discos=$discos; bateria=$bat; wifi=$wifi; tailscale=$ts; pesados=$p } | ConvertTo-Json -Compress -Depth 4
"""


def status():
    s = ps_json(PS_STATUS)
    if not s:
        raise RuntimeError("o Windows nao respondeu")
    print("CPU: %s%% | RAM: %s GB livres de %s GB" % (s["cpu"], s["ram_livre"], s["ram_total"]))
    for d in s.get("discos") or []:
        print("Disco %s %s GB livres de %s GB" % (d["letra"], d["livre"], d["total"]))
    b = s.get("bateria")
    print("Bateria: " + ("%d%%%s" % (b["carga"], " na tomada" if b["tomada"] else " sem tomada") if b else "sem bateria (PC de mesa)"))
    w = s.get("wifi") or {}
    estado = {"Up": "conectado", "Disconnected": "desconectado", "Disabled": "desligado"}.get(w.get("estado"), w.get("estado", "sem placa"))
    print("Wi-Fi: %s%s" % (estado, ", ligacao " + w["velocidade"] if w.get("velocidade") and w.get("estado") == "Up" else ""))
    print("Tailscale: " + {True: "online", False: "OFFLINE"}.get(s.get("tailscale"), "nao respondeu"))
    print("Mais pesados (memoria): " + ", ".join("%s %d MB" % (p["nome"], p["mb"]) for p in s.get("pesados") or []))
    return 0


# ---------------------------------------------------------------- abrir / procurar / apps
def abrir(tela):
    if not tela:
        print("Telas: " + ", ".join(sorted(TELAS)))
        return 0
    alvo = TELAS.get(limpo(tela))
    if not alvo:
        print("Nao conheco a tela '%s'. Telas: %s" % (tela, ", ".join(sorted(TELAS))))
        return 2
    _abre(alvo)
    print("Aberto: %s (%s). O clique final e do Rafael." % (tela, alvo))
    return 0


def _pastas_inicio():
    return [pathlib.Path(os.environ.get("ProgramData", r"C:\ProgramData")) / "Microsoft/Windows/Start Menu/Programs",
            pathlib.Path(os.environ.get("APPDATA", "")) / "Microsoft/Windows/Start Menu/Programs"]


def _pastas_arquivos():
    casa = pathlib.Path.home()
    return [casa / "Desktop", casa / "OneDrive" / "Desktop", casa / "Documents", casa / "OneDrive" / "Documents", casa / "Downloads"]


def _procura_em(pasta, termo, fundo, achados, limite, so_lnk=False):
    if not pasta.is_dir():
        return
    base = len(pasta.parts)
    for raiz, dirs, arqs in os.walk(pasta):
        if len(pathlib.Path(raiz).parts) - base >= fundo:
            dirs[:] = []
        dirs[:] = [d for d in dirs if not d.startswith(".") and d.lower() not in ("node_modules", "__pycache__")]
        for a in arqs:
            if so_lnk and not a.lower().endswith(".lnk"):
                continue
            if termo in limpo(a):
                achados.append(str(pathlib.Path(raiz) / a))
                if len(achados) >= limite:
                    return


def procurar(texto):
    t = limpo(texto)
    if not t:
        print("Use: pc procurar TEXTO")
        return 2
    telas = [n for n in TELAS if t in n]
    progs, arqs = [], []
    for p in _pastas_inicio():
        _procura_em(p, t, 4, progs, 15, so_lnk=True)
    for p in _pastas_arquivos():
        _procura_em(p, t, 3, arqs, 15)
    print("Telas do Windows: " + (", ".join(telas) + "  (pc abrir NOME)" if telas else "nenhuma"))
    print("Programas do Iniciar: " + ("" if progs else "nenhum"))
    for p in progs:
        print("  " + pathlib.Path(p).stem)
    print("Arquivos: " + ("" if arqs else "nenhum"))
    for a in arqs:
        print("  " + a)
    return 0


def _programas():
    """[(nome, versao, editor)] do registro (Uninstall de HKLM 64/32 e HKCU), sem os componentes do sistema."""
    import winreg
    vistos, saida = set(), []
    for raiz, sub in [(winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
                      (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
                      (winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Uninstall")]:
        try:
            k = winreg.OpenKey(raiz, sub)
        except OSError:
            continue
        for i in range(winreg.QueryInfoKey(k)[0]):
            try:
                c = winreg.OpenKey(k, winreg.EnumKey(k, i))
                v = {n: winreg.QueryValueEx(c, n)[0] for n in ("DisplayName", "DisplayVersion", "Publisher", "SystemComponent")
                     if _tem(winreg, c, n)}
            except OSError:
                continue
            nome = v.get("DisplayName")
            if nome and not v.get("SystemComponent") and nome not in vistos:
                vistos.add(nome)
                saida.append((nome, str(v.get("DisplayVersion", "")), str(v.get("Publisher", ""))))
    return sorted(saida, key=lambda x: x[0].lower())


def _tem(winreg, chave, nome):
    try:
        winreg.QueryValueEx(chave, nome)
        return True
    except OSError:
        return False


def apps(texto):
    t = limpo(texto)
    lista = [p for p in _programas() if t in limpo(p[0]) or t in limpo(p[2])]
    for nome, ver, ed in lista[:60]:
        print("%s %s%s" % (nome, ver, "  (" + ed + ")" if ed else ""))
    print("%d programa(s)%s." % (len(lista), "; mostrei 60" if len(lista) > 60 else ""))
    return 0


def instalar(ident, aplicar):
    if not ident or not ID_WINGET.match(ident):
        print("Use: pc instalar ID (o ID do winget, ex.: VideoLAN.VLC; ache com `winget search NOME`)")
        return 2
    r = _roda(["winget", "show", "--id", ident, "--exact", "--accept-source-agreements", "--disable-interactivity"],
              capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=180)
    info = [l.strip() for l in (r.stdout or "").splitlines() if re.match(r"^\s*(Found|Encontrado|Publisher|Editor|Vers|License|Licen)", l)]
    if r.returncode != 0 or not info:
        print("O winget nao achou '%s'. Procure o ID certo com `winget search NOME`." % ident)
        return 1
    print("\n".join(info))
    if not aplicar:
        print("Simulacao. Confira o editor acima; para instalar so para o usuario: pc instalar %s --aplicar" % ident)
        return 0
    r = _roda(["winget", "install", "--id", ident, "--exact", "--scope", "user", "--accept-package-agreements",
               "--accept-source-agreements", "--disable-interactivity"], capture_output=True, text=True,
              encoding="utf-8", errors="replace", timeout=1800)
    print("Instalado." if r.returncode == 0 else "Falhou (codigo %d): %s" % (r.returncode, (r.stdout or "").strip().splitlines()[-1:]))
    print("Desfazer: winget uninstall --id %s (so com o sim do Rafael)." % ident)
    return 0 if r.returncode == 0 else 1


# ---------------------------------------------------------------- volume / energia / lembretes / temp
def volume(acao, n):
    cod = {"mais": 175, "menos": 174, "mudo": 173}.get(acao)
    if not cod:
        print("Use: pc volume mais|menos [N] | pc volume mudo")
        return 2
    vezes = 1 if acao == "mudo" else max(1, min(int(n or 5), 50))
    ps("$s = New-Object -ComObject WScript.Shell; 1..$A.n | ForEach-Object { $s.SendKeys([char]$A.c) }", {"n": vezes, "c": cod})
    print({"mais": "Volume +%d%%." % (2 * vezes), "menos": "Volume -%d%%." % (2 * vezes), "mudo": "Mudo alternado (de novo desfaz)."}[acao])
    return 0


def _plano_ativo():
    r = _roda(["powercfg", "/getactivescheme"], capture_output=True, text=True, encoding="utf-8", errors="replace")
    m = re.search(r"([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\s*\((.*)\)", r.stdout or "", re.I)
    return (m.group(1).lower(), m.group(2)) if m else (None, None)


def energia(acao, aplicar):
    guid, nome = _plano_ativo()
    if acao in (None, "status"):
        print("Plano de energia ativo: %s" % (nome or "?"))
        return 0
    if acao == "voltar":
        antes = le("energia-antes")
        if not antes:
            print("Nada guardado para voltar.")
            return 1
        alvo, rotulo = antes["guid"], antes["nome"]
    elif acao in ENERGIA:
        alvo, rotulo = ENERGIA[acao], acao
    else:
        print("Use: pc energia status|economia|equilibrado|desempenho|voltar [--aplicar]")
        return 2
    if not aplicar:
        print("Simulacao: o plano passaria de '%s' para '%s'. Para valer: --aplicar (desfaz: pc energia voltar --aplicar)." % (nome, rotulo))
        return 0
    if acao != "voltar" and guid:
        guarda("energia-antes", {"guid": guid, "nome": nome})
    r = _roda(["powercfg", "/setactive", alvo], capture_output=True, text=True)
    novo = _plano_ativo()
    if r.returncode != 0 or novo[0] != alvo:
        print("O Windows nao aceitou o plano '%s' (pode estar escondido neste PC). Nada mudou: %s." % (rotulo, novo[1]))
        return 1
    print("Plano de energia: %s (era %s). Desfazer: pc energia voltar --aplicar" % (novo[1], nome))
    return 0


PS_LEMBRETE = r"""
$dir = Join-Path $env:LOCALAPPDATA 'univo-windows\lembretes'; New-Item -ItemType Directory -Force $dir | Out-Null
$arq = Join-Path $dir ($A.nome + '.ps1')
# 09/12/2026 (revisao de seguranca): o texto vai para um arquivo de DADOS ao lado; o .ps1 so o le. Antes o texto entrava
# no codigo entre aspas simples e as aspas curvas (que o PowerShell tambem aceita como aspas) escapavam do Replace.
Set-Content -LiteralPath ($arq -replace '\.ps1$', '.txt') -Encoding UTF8 -Value $A.texto
Set-Content -LiteralPath $arq -Encoding UTF8 -Value "Add-Type -AssemblyName PresentationFramework; [System.Windows.MessageBox]::Show((Get-Content -Raw -Encoding UTF8 -LiteralPath (`$PSCommandPath -replace '\.ps1`$', '.txt')), 'Univo: lembrete') | Out-Null"
$quando = [datetime]::ParseExact($A.quando, 'yyyy-MM-dd HH:mm', $null)
$acao = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument ('-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "' + $arq + '"')
Register-ScheduledTask -TaskName $A.nome -Action $acao -Trigger (New-ScheduledTaskTrigger -Once -At $quando) -Description 'Lembrete do univo-windows' -Force | Out-Null
@{ ok = [bool](Get-ScheduledTask -TaskName $A.nome -ErrorAction SilentlyContinue) } | ConvertTo-Json -Compress
"""


def quando_de(hhmm, agora=None):
    m = re.match(r"^([01]?\d|2[0-3])[:h]([0-5]\d)$", hhmm or "")
    if not m:
        return None
    agora = agora or time.localtime()
    hoje = time.mktime((agora.tm_year, agora.tm_mon, agora.tm_mday, int(m.group(1)), int(m.group(2)), 0, 0, 0, -1))
    alvo = hoje if hoje > time.mktime(agora) else hoje + 86400
    return time.strftime("%Y-%m-%d %H:%M", time.localtime(alvo))


def lembrete(hhmm, texto, aplicar):
    quando = quando_de(hhmm)
    if not quando or not texto or not TEXTO_OK.match(texto):
        print('Use: pc lembrete HH:MM "texto" (ate 200 caracteres)')
        return 2
    nome = "Univo-lembrete-" + quando.replace("-", "").replace(" ", "-").replace(":", "")
    if not aplicar:
        print("Simulacao: %s mostraria '%s' (tarefa %s). Para valer: --aplicar" % (quando, texto, nome))
        return 0
    r = ps_json(PS_LEMBRETE, {"nome": nome, "texto": texto, "quando": quando})
    if not r or not r.get("ok"):
        print("O Windows nao criou o lembrete.")
        return 1
    print("Lembrete criado: %s, '%s' (%s). Desfazer: pc lembrete-apagar %s" % (quando, texto, nome, nome))
    return 0


def lembretes():
    r = ps_json("@(Get-ScheduledTask -TaskName 'Univo-*' -ErrorAction SilentlyContinue | ForEach-Object { "
                "@{ nome=$_.TaskName; quando=[string]($_.Triggers | Select-Object -First 1).StartBoundary; estado=[string]$_.State } }) "
                "| ConvertTo-Json -Compress")
    lista = r if isinstance(r, list) else ([r] if r else [])
    for t in lista:
        print("%s  %s  %s" % (t["nome"], t["quando"].replace("T", " ")[:16], t["estado"]))
    print("%d tarefa(s) do Univo (lembretes e rotinas)." % len(lista))
    return 0


def lembrete_apagar(nome):
    if not nome or not re.match(r"^Univo-[A-Za-z0-9-]{1,60}$", nome):
        print("So apago tarefa minha (nome Univo-...). Veja: pc lembretes")
        return 2
    r = ps_json("$t = Get-ScheduledTask -TaskName $A.nome -ErrorAction SilentlyContinue; if ($t) { "
                "Unregister-ScheduledTask -TaskName $A.nome -Confirm:$false; "
                "Remove-Item (Join-Path $env:LOCALAPPDATA ('univo-windows\\lembretes\\' + $A.nome + '.ps1')) -ErrorAction SilentlyContinue }; "
                "@{ tinha=[bool]$t } | ConvertTo-Json -Compress", {"nome": nome})
    print("Lembrete %s apagado." % nome if r and r.get("tinha") else "Nao existe o lembrete %s." % nome)
    return 0


# ---------------------------------------------------------------- rotinas (F4): tarefas agendadas Univo-rotina-*
DIAS = {"seg": "Monday", "ter": "Tuesday", "qua": "Wednesday", "qui": "Thursday", "sex": "Friday", "sab": "Saturday", "dom": "Sunday"}
NOME_ROTINA_OK = re.compile(r"^[A-Za-z0-9-]{1,40}$")
URL_OK = re.compile(r"^https://[^\s\"'`$<>|;&]{3,300}$")

PS_ROTINA = r"""
$dir = Join-Path $env:LOCALAPPDATA 'univo-windows\lembretes'; New-Item -ItemType Directory -Force $dir | Out-Null
if ($A.acao -eq 'lembrete') {
  $arq = Join-Path $dir ($A.nome + '.ps1')
  Set-Content -LiteralPath ($arq -replace '\.ps1$', '.txt') -Encoding UTF8 -Value $A.texto   # dado, nunca codigo
  Set-Content -LiteralPath $arq -Encoding UTF8 -Value "Add-Type -AssemblyName PresentationFramework; [System.Windows.MessageBox]::Show((Get-Content -Raw -Encoding UTF8 -LiteralPath (`$PSCommandPath -replace '\.ps1`$', '.txt')), 'Univo: rotina') | Out-Null"
  $acao = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument ('-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "' + $arq + '"')
} else {
  $acao = New-ScheduledTaskAction -Execute 'explorer.exe' -Argument ('"' + $A.alvo + '"')
}
if ($A.tipo -eq 'diario') { $g = New-ScheduledTaskTrigger -Daily -At $A.hora }
elseif ($A.tipo -eq 'semanal') { $g = New-ScheduledTaskTrigger -Weekly -DaysOfWeek $A.dia -At $A.hora }
else { $g = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME }
Register-ScheduledTask -TaskName $A.nome -Action $acao -Trigger $g -Description ('Rotina do univo-windows: ' + $A.resumo) -Force | Out-Null
@{ ok = [bool](Get-ScheduledTask -TaskName $A.nome -ErrorAction SilentlyContinue) } | ConvertTo-Json -Compress
"""


def gatilho(partes):
    """('diario', hora, None, usados) | ('semanal', hora, dia, usados) | ('entrar', None, None, 1) | None."""
    if not partes:
        return None
    hora_ok = lambda h: re.match(r"^([01]?\d|2[0-3])[:h]([0-5]\d)$", h or "")
    tipo = limpo(partes[0])
    if tipo == "diario" and len(partes) > 1 and hora_ok(partes[1]):
        m = hora_ok(partes[1])
        return "diario", "%02d:%s" % (int(m.group(1)), m.group(2)), None, 2
    if tipo == "semanal" and len(partes) > 2 and limpo(partes[1])[:3] in DIAS and hora_ok(partes[2]):
        m = hora_ok(partes[2])
        return "semanal", "%02d:%s" % (int(m.group(1)), m.group(2)), DIAS[limpo(partes[1])[:3]], 3
    if tipo in ("entrar", "logon", "ao-entrar"):
        return "entrar", None, None, 1
    return None


def alvo_de(texto):
    """Tela do Windows, endereco https ou atalho do Iniciar com o nome exato. Nunca comando livre."""
    t = limpo(texto)
    if t in TELAS:
        return TELAS[t]
    if URL_OK.match(texto or ""):
        return texto
    achados = []
    for p in _pastas_inicio():
        _procura_em(p, t, 4, achados, 30, so_lnk=True)
    exatos = [a for a in achados if limpo(pathlib.Path(a).stem) == t]
    return exatos[0] if exatos and '"' not in exatos[0] else None


def rotina(args, aplicar):
    uso = ('Use: pc rotina NOME diario HH:MM|semanal DIA HH:MM|entrar abrir ALVO|lembrete "texto" [--aplicar]\n'
           '     ALVO = tela do Windows (pc abrir), endereco https:// ou programa do Iniciar pelo nome exato')
    if len(args) < 3 or not NOME_ROTINA_OK.match(args[0]):
        print(uso)
        return 2
    g = gatilho(args[1:])
    if not g:
        print(uso)
        return 2
    tipo, hora, dia, usados = g
    resto = args[1 + usados:]
    if not resto or limpo(resto[0]) not in ("abrir", "lembrete"):
        print(uso)
        return 2
    acao, texto = limpo(resto[0]), " ".join(resto[1:])
    if not texto or not TEXTO_OK.match(texto):
        print(uso)
        return 2
    alvo = alvo_de(texto) if acao == "abrir" else None
    if acao == "abrir" and not alvo:
        print("Nao achei '%s': use uma tela (pc abrir), um endereco https:// ou o nome exato de um programa (pc procurar)." % texto)
        return 2
    nome = "Univo-rotina-" + args[0]
    nome_dia = {"Monday": "segunda", "Tuesday": "terca", "Wednesday": "quarta", "Thursday": "quinta", "Friday": "sexta",
                "Saturday": "sabado", "Sunday": "domingo"}.get(dia, "")
    quando = {"diario": "todo dia as %s" % hora, "semanal": "toda semana, %s as %s" % (nome_dia, hora), "entrar": "ao entrar no Windows"}[tipo]
    resumo = "%s: %s %s" % (quando, acao, texto)
    if not aplicar:
        print("Simulacao: %s (tarefa %s). Para valer: --aplicar. Desfazer: pc rotina-apagar %s" % (resumo, nome, args[0]))
        return 0
    r = ps_json(PS_ROTINA, {"nome": nome, "tipo": tipo, "hora": hora, "dia": dia, "acao": acao, "alvo": alvo, "texto": texto, "resumo": resumo})
    if not r or not r.get("ok"):
        print("O Windows nao criou a rotina.")
        return 1
    print("Rotina criada: %s (%s). Desfazer: pc rotina-apagar %s" % (resumo, nome, args[0]))
    return 0


def limpar_temp(agora=None):
    pasta = pathlib.Path(os.environ.get("TEMP", ""))
    limite = (agora or time.time()) - 7 * 86400
    n = total = 0
    for raiz, _, arqs in os.walk(pasta):
        for a in arqs:
            try:
                st = os.stat(os.path.join(raiz, a))
            except OSError:
                continue
            if st.st_mtime < limite:
                n += 1
                total += st.st_size
    print("TEMP: %d arquivo(s) com mais de 7 dias, %.1f MB." % (n, total / 1048576))
    print("Eu so mostro. Para apagar, o Rafael roda C:\\Android Embeeded\\scripts\\limpar-temp.cmd (mostra e pede APAGAR).")
    return 0


# ---------------------------------------------------------------- janelas (UI Automation)
PS_UIA = r"""
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$AE = [System.Windows.Automation.AutomationElement]
$TIPOS = 'Button','Edit','CheckBox','RadioButton','ComboBox','ListItem','MenuItem','Hyperlink','TabItem','TreeItem','SplitButton'
function Itens($raiz) {
  $saida = New-Object System.Collections.ArrayList
  foreach ($e in $raiz.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)) {
    try { $c = $e.Current } catch { continue }
    if ($c.IsOffscreen) { continue }
    $t = $c.ControlType.ProgrammaticName -replace '^ControlType\.', ''
    if ($TIPOS -notcontains $t) { continue }
    [void]$saida.Add(@{ e=$e; tipo=$t; nome=[string]$c.Name; ativo=[bool]$c.IsEnabled; senha=[bool]$c.IsPassword })
    if ($saida.Count -ge 200) { break }
  }
  ,$saida
}
function Janela { $j = $AE::FromHandle([IntPtr][long]$A.hwnd); if (-not $j) { throw 'janela fechada' }; $j }
"""

PS_JANELAS = PS_UIA + r"""
$v = New-Object System.Collections.ArrayList
foreach ($j in $AE::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)) {
  try { $c = $j.Current } catch { continue }
  if (-not $c.Name -or $c.IsOffscreen) { continue }
  $p = ''; try { $p = (Get-Process -Id $c.ProcessId -ErrorAction Stop).ProcessName } catch {}
  [void]$v.Add(@{ hwnd=[long]$c.NativeWindowHandle; nome=[string]$c.Name; processo=$p })
}
ConvertTo-Json -Compress -InputObject @($v)
"""

PS_LER = PS_UIA + r"""
$j = Janela; $i = Itens $j
ConvertTo-Json -Compress -Depth 3 -InputObject @{ janela=[string]$j.Current.Name; itens=@($i | ForEach-Object { @{ tipo=$_.tipo; nome=$_.nome; ativo=$_.ativo; senha=$_.senha } }) }
"""

PS_ACAO = PS_UIA + r"""
$j = Janela; $i = Itens $j; $k = [int]$A.indice
if ($k -ge $i.Count -or $i[$k].nome -ne $A.nome) { ConvertTo-Json -Compress -InputObject @{ ok=$false; motivo='a janela mudou: leia de novo' }; return }
$e = $i[$k].e
$p = $null; $feito = ''
if ($A.texto -ne $null) {
  if ($i[$k].senha) { $feito = 'senha' }
  elseif ($e.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$p)) { $p.SetValue([string]$A.texto); $feito = 'escrito' }
  else { $e.SetFocus(); Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait(($A.texto -replace '([+^%~(){}\[\]])', '{$1}')); $feito = 'digitado' }
} elseif ($e.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$p)) { $p.Invoke(); $feito = 'apertado' }
elseif ($e.TryGetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern, [ref]$p)) { $p.Toggle(); $feito = 'alternado' }
elseif ($e.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern, [ref]$p)) { $p.Select(); $feito = 'selecionado' }
elseif ($e.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$p)) { $p.Expand(); $feito = 'aberto' }
else { $e.SetFocus(); $feito = 'focado' }
ConvertTo-Json -Compress -InputObject @{ ok=$true; feito=$feito }
"""

PS_TECLA = r"""
Add-Type -AssemblyName System.Windows.Forms
Add-Type 'using System; using System.Runtime.InteropServices; public class F { [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h); [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); }'
[void][F]::SetForegroundWindow([IntPtr][long]$A.hwnd); Start-Sleep -Milliseconds 300
if ([F]::GetForegroundWindow() -ne [IntPtr][long]$A.hwnd) { ConvertTo-Json -Compress -InputObject @{ ok=$false }; return }
[System.Windows.Forms.SendKeys]::SendWait($A.tecla)
ConvertTo-Json -Compress -InputObject @{ ok=$true }
"""


def janelas():
    lista = ps_json(PS_JANELAS) or []
    if isinstance(lista, dict):
        lista = [lista]
    guarda("janelas", lista)
    for n, j in enumerate(lista, 1):
        print("%2d  %s  [%s]" % (n, mascara(j["nome"])[:80], j["processo"]))
    print("Ler uma: pc ler N")
    return 0


def _acha_janela(alvo):
    lista = le("janelas")
    if lista is None or not alvo.isdigit():
        lista = ps_json(PS_JANELAS) or []
        lista = [lista] if isinstance(lista, dict) else lista
        guarda("janelas", lista)
    if alvo.isdigit():
        k = int(alvo)
        return lista[k - 1] if 1 <= k <= len(lista) else None
    t = limpo(alvo)
    return next((j for j in lista if t in limpo(j["nome"])), None)


EMAIL = re.compile(r"[\w.+-]+@[\w-]+\.[\w.-]+")


def mascara(t):
    """Contas na tela nao saem na conversa (regra do projeto): e-mail vira (e-mail)."""
    return EMAIL.sub("(e-mail)", t or "")


def _mostra(itens):
    for n, i in enumerate(itens, 1):
        extra = "" if i["ativo"] else " (apagado)"
        print("%3d  %-11s %s%s" % (n, i["tipo"], mascara(i["nome"] or "(sem nome)")[:90], extra))


def ler(alvo):
    if not alvo:
        print('Use: pc ler N | pc ler "titulo" (veja: pc janelas)')
        return 2
    j = _acha_janela(alvo)
    if not j:
        print("Nao achei a janela '%s'. Veja: pc janelas" % alvo)
        return 1
    r = ps_json(PS_LER, {"hwnd": j["hwnd"]})
    if not r:
        raise RuntimeError("a janela nao respondeu")
    guarda("leitura", {"hwnd": j["hwnd"], "janela": r["janela"], "itens": r["itens"]})
    print("Janela: %s" % mascara(r["janela"]))
    _mostra(r["itens"])
    print("Apertar: pc tocar N | escrever: pc digitar N \"texto\" | depois leia de novo.")
    return 0


def escolhe(itens, alvo):
    """(indice, item) pelo numero ou pelo texto (igual primeiro, depois contem); None se nao achou."""
    if alvo.isdigit():
        k = int(alvo) - 1
        return (k, itens[k]) if 0 <= k < len(itens) else None
    t = limpo(alvo)
    for teste in (lambda n: n == t, lambda n: t in n):
        for k, i in enumerate(itens):
            if teste(limpo(i["nome"])):
                return k, i
    return None


def _age(alvo, texto=None):
    l = le("leitura")
    if not l:
        print("Leia uma janela antes: pc janelas e pc ler N")
        return 2
    achou = escolhe(l["itens"], alvo)
    if not achou:
        print("Nao achei '%s' na ultima leitura de '%s'." % (alvo, l["janela"]))
        return 1
    k, item = achou
    if PERIGO.search(limpo(item["nome"])):
        print("RECUSADO: '%s' nao tem volta. O Rafael aperta com a mao dele." % mascara(item["nome"]))
        return 3
    if texto is not None and item.get("senha"):
        print("RECUSADO: campo de senha. Senha e sempre do Rafael.")
        return 3
    r = ps_json(PS_ACAO, {"hwnd": l["hwnd"], "indice": k, "nome": item["nome"], "texto": texto}) or {}
    if not r.get("ok"):
        print("Nada feito: %s." % r.get("motivo"))
        return 1
    if r.get("feito") == "senha":
        print("RECUSADO: campo de senha.")
        return 3
    print("%s: %s. Leia de novo para conferir (pc ler \"%s\")." % (r["feito"].capitalize(), mascara(item["nome"]), mascara(l["janela"])[:40]))
    return 0


def tocar(alvo):
    return _age(alvo) if alvo else (print('Use: pc tocar N | pc tocar "texto"') or 2)


def digitar(alvo, texto):
    if not alvo or texto is None or not TEXTO_OK.match(texto):
        print('Use: pc digitar N "texto" (ate 200 caracteres)')
        return 2
    return _age(alvo, texto)


def tecla(nome):
    k = TECLAS.get(limpo(nome or ""))
    l = le("leitura")
    if not k:
        print("Use: pc tecla " + "|".join(TECLAS))
        return 2
    if not l:
        print("Leia uma janela antes: pc ler N")
        return 2
    r = ps_json(PS_TECLA, {"hwnd": l["hwnd"], "tecla": k})
    print("Tecla %s na janela '%s'." % (nome, l["janela"]) if r and r.get("ok") else "A janela nao veio para a frente; nada enviado.")
    return 0 if r and r.get("ok") else 1


# ---------------------------------------------------------------- linha de comando
def main(args):
    aplicar = "--aplicar" in args
    a = [x for x in args if x != "--aplicar"]
    if not a:
        print(__doc__.strip())
        return 0
    c, resto = a[0], a[1:]
    um = resto[0] if resto else None
    try:
        if c == "status":
            return status()
        if c == "abrir":
            return abrir(" ".join(resto))
        if c == "procurar":
            return procurar(" ".join(resto))
        if c == "apps":
            return apps(" ".join(resto))
        if c == "instalar":
            return instalar(um, aplicar)
        if c == "volume":
            return volume(um, resto[1] if len(resto) > 1 and resto[1].isdigit() else None)
        if c == "energia":
            return energia(um, aplicar)
        if c == "lembrete":
            return lembrete(um, " ".join(resto[1:]), aplicar)
        if c == "lembretes":
            return lembretes()
        if c == "lembrete-apagar":
            return lembrete_apagar(um)
        if c == "rotina":
            return rotina(resto, aplicar)
        if c in ("rotinas", "tarefas"):
            return lembretes()
        if c == "rotina-apagar":
            return lembrete_apagar(um if (um or "").startswith("Univo-") else "Univo-rotina-" + (um or ""))
        if c == "limpar-temp":
            return limpar_temp()
        if c == "janelas":
            return janelas()
        if c == "ler":
            return ler(" ".join(resto))
        if c == "tocar":
            return tocar(" ".join(resto))
        if c == "digitar":
            return digitar(um, " ".join(resto[1:]) if len(resto) > 1 else None)
        if c == "tecla":
            return tecla(um)
    except (RuntimeError, ValueError, subprocess.TimeoutExpired) as e:
        print("Falhou: %s" % e)
        return 1
    print("Comando desconhecido: %s. Veja: pc" % c)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
