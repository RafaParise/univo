#!/usr/bin/env python3
"""projetos - o Univo especialista em TODOS os projetos do Rafael: mapa, busca em cada linha, leitura e os limites.
Pedido do Rafael (07/11/2026): "cada byte desse projeto deve ser de conhecimento do UNIVO (...) assim como todo e qualquer
projeto que esteja na pasta projetos (...) e deve saber seus limites que o Claude Code vai estabelecer".

Como funciona (a analogia: um bibliotecario nao decora os livros; ele tem o catalogo e sabe achar a pagina certa):
  - REGISTRO: a lista fechada dos projetos, com o que e cada um e os LIMITES (escritos pelo Claude Code; o Univo nao muda).
  - indice: todo o texto de cada projeto (codigo, guias, testes; so o que o git acompanha, entao sem jogo, BIOS, save,
    emulador nem banco), em pedacos de 40 linhas num SQLite com busca de texto (FTS5). Linha com senha, chave, token,
    e-mail, CPF ou RA de aluno sai do indice e da leitura (vira "[linha retirada]", a numeracao continua a mesma).
  - mapas: um .md por projeto (o que e, regras, limites, comandos e cada arquivo com a sua primeira linha), que o Univo
    le antes de trabalhar; a ponte do PC leva os mapas ao univo-android e responde as buscas dele neste mesmo indice.

  python projetos.py lista                          os projetos, o que cada um e e se o indice esta em dia
  python projetos.py indexar [PROJETO]              refaz o indice e os mapas (so o que mudou; rode 1x por dia ou apos commits)
  python projetos.py buscar TEXTO [-p PROJETO] [-n 10]   procura em todas as linhas de todos os projetos
  python projetos.py ler PROJETO CAMINHO [INICIO [FIM]]  mostra o arquivo (ate 300 linhas por vez), ao vivo do disco
  python projetos.py mapa PROJETO                   o mapa do projeto (comece toda tarefa num projeto por aqui)
  python projetos.py limites [PROJETO]              o que o Univo pode e nao pode fazer em cada projeto
  python projetos.py rodar PROJETO COMANDO [--copia NOME]   roda um comando LIBERADO do projeto (testes, estado...)
  python projetos.py trabalhar PROJETO TAREFA [--aplicar]   cria a SUA copia de trabalho (git worktree, ramo Univo/TAREFA)
  python projetos.py copias                         as copias de trabalho do Univo e o que mudou em cada uma
  python projetos.py entregar NOME                  deixa o pedido de revisao para o Claude Code em pedidos\\

Desfazer: o indice e os mapas ficam em %LOCALAPPDATA%\\univo-windows\\projetos (apagar a pasta zera tudo e o `indexar`
refaz). Uma copia de trabalho sai com `git worktree remove <pasta>` (quem remove e o Claude Code, depois de revisar).
"""

# parise-linux: caminhos do PC valem no Windows e no Linux (portar-caminhos-py.py, 30/11/2026)
def _CAMINHO_PC(*partes):
    import os as _os
    _raiz = _os.environ.get("PROJETOS_DIR") or (r"C:\Projetos" if _os.name == "nt" else _os.path.expanduser("~/Projetos"))
    if partes and partes[0] == "Android Embeeded" and not _os.environ.get("PROJETOS_DIR") and _os.name == "nt":
        return _os.path.join("C:\\", *partes)
    if partes and partes[0] == "Projetos":
        partes = partes[1:]
    return _os.path.join(_raiz, *partes)

import datetime
import json
import os
import pathlib
import re
import sqlite3
import subprocess
import sys
from typing import NoReturn

AQUI = pathlib.Path(__file__).resolve().parent
PROJETO_UNIVO = AQUI.parent
BASE = pathlib.Path(os.environ.get("PROJETOS_DIR") or
                    pathlib.Path(os.environ.get("LOCALAPPDATA", str(pathlib.Path.home()))) / "univo-windows" / "projetos")
INDICE, MAPAS = BASE / "indice.db", BASE / "mapas"
COPIAS = pathlib.Path(os.environ.get("PROJETOS_COPIAS", _CAMINHO_PC('Projetos', '_univo-trabalho')))
PEDIDOS = PROJETO_UNIVO / "pedidos"
ARENA = _CAMINHO_PC('Projetos', 'arena-console')  # mudou de "Criador De Apps Pedagógicos\" (09/11/2026)
_PY = "python" if os.name == "nt" else "python3"
PY_ARENA = ARENA + r"\servidor\python\python.exe" if os.name == "nt" else "python3"

LIMITES_COMUNS = [
    "Ler, buscar e explicar: tudo o que o indice tem (pode citar arquivo e linha).",
    "Escrever: SO na sua copia de trabalho (`projetos.py trabalhar`), nunca na pasta do projeto. Quem junta no projeto e o Claude Code, depois de revisar (`projetos.py entregar`).",
    "Nunca: git push, reset --hard, apagar arquivo do projeto, mexer em senha/chave/conta, abrir MAPAO_*.xlsx ou dado de aluno.",
    "Irreversivel (apagar, formatar, desinstalar, publicar): so com o \"sim\" do Rafael na mensagem, e quem faz e o Claude Code.",
]

# A lista fechada. Cada projeto: o que e, a pasta, se o repositorio e publico, os comandos liberados e os limites proprios.
REGISTRO = [
    {
        "id": "arena", "nome": "ARENA (arena-console)", "pasta": ARENA, "publico": True,
        "o_que": "Lancador portatil de emuladores para a sala de aula (Python puro sobre o RetroArch; Windows, Linux e o APK Android). "
                 "Codigo e material de aula: comentarios em portugues, legiveis por aluno do ensino medio.",
        "comecar": ["CLAUDE.md", "AGENTS.md", "docs/PENDENCIAS.md"],
        "fora": [],
        "comandos": {
            "estado": ["git", "status", "--short", "--branch"],
            "historico": ["git", "log", "--oneline", "-15"],
            "testes": [PY_ARENA, "-X", "utf8", os.path.join("servidor", "tests", "run.py")],
        },
        "limites": [
            "Repositorio PUBLICO: nada de e-mail, senha, token ou dado de aluno em arquivo, commit ou mensagem.",
            "Nunca: SINCRONIZAR.bat, git push, ferramentas\\montar_android.py (QUALQUER argumento monta o APK), "
            "ferramentas\\montar_versao_alunos.py, ferramentas\\rodada_final.py (80 min, abre emuladores).",
            "Um ARENA so (Rafael, 03/12/2026): nao criar nem copiar variantes (ARENA-alunos, Criador De Apps Pedagogicos, "
            "copia em cartao, pen drive ou OneDrive); jogos do celular so em ARENA-jogos no cartao.",
            "Nunca tocar em jogo, BIOS, save, nucleo, memory card ou dados\\.",
            "Gravacao de video e transmissao ficam desligadas de proposito: nao reativar nem propor.",
            "Restricoes do codigo: sem pip install, sem administrador, caminho relativo (pen drive), offline, maquina-alvo Celeron N5100 sem AVX.",
            "teste_android so no emulador do Android, nunca no celular real; controle de verdade so o Rafael aperta.",
        ],
    },
    {
        "id": "android-casa", "nome": "Android Embeeded (casa-mae do celular)", "pasta": _CAMINHO_PC('Android Embeeded'), "publico": False,
        "o_que": "O Galaxy A12 do Rafael: debloat, rede, tela, seguranca, a ponte do PC (ponte-pc.py) e o kit do Termux do univo-android.",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md", "memoria/UNIVO-ALINHAMENTO.md"],
        "fora": ["diagnostico", "backups", "backup"],
        "comandos": {"estado": ["git", "status", "--short", "--branch"], "historico": ["git", "log", "--oneline", "-15"]},
        "limites": [
            "No celular: root decidido NAO; nunca `pm move-*`; simulacao sem flag; bateria >= 3% e carregando.",
            "A ponte (scripts\\ponte-pc.py) e as travas do Qwen (_MESCLA_PY) so o Claude Code muda.",
        ],
    },
    {
        "id": "android-vitrine", "nome": "android-embedded (vitrine publica)", "pasta": _CAMINHO_PC('Projetos', 'android-embedded'), "publico": True,
        "o_que": "A copia publica do projeto do celular no GitHub, gerada pelo scripts\\publicar.py da casa-mae (nao se edita a mao).",
        "comecar": ["README.md", "CLAUDE.md"],
        "fora": [],
        "comandos": {"estado": ["git", "status", "--short", "--branch"]},
        "limites": ["Gerada pela casa-mae: mudanca vai na casa-mae (android-casa), nunca aqui."],
    },
    {
        "id": "windows-embedded", "nome": "Windows 10 Embeeded (WinOptimizador)", "pasta": _CAMINHO_PC('Projetos', 'Windows 10 Embeeded'), "publico": False,
        "o_que": "Otimizacao de desempenho e privacidade do Windows do Rafael para jogo e captura no OBS (Ryzen 5 5600G, Vega 7 integrada).",
        "comecar": ["CLAUDE.md", "AGENTS.md", "docs/PENDENCIAS.md"],
        "fora": ["_logs"],
        "comandos": {"estado": ["git", "status", "--short", "--branch"], "historico": ["git", "log", "--oneline", "-15"]},
        "limites": [
            "Explicar e propor, nunca aplicar: os modulos mexem no registro, em servicos e em discos (o Univo nao tem esse poder).",
            "Nada de bcdedit, diskpart, politica do Defender ou firewall, nem desligar protecao.",
        ],
    },
    {
        "id": "univo-windows", "nome": "univo-windows (este Univo, o Hermes do PC)", "pasta": str(PROJETO_UNIVO), "publico": False,
        "o_que": "O Hermes Agent do PC transformado em univo-windows: personalidade (SOUL.md), skill, ferramentas em bin\\ e as licoes.",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md", "memoria/LICOES-UNIVO-WINDOWS.md"],
        "fora": [],
        "comandos": {"estado": ["git", "status", "--short", "--branch"]},
        "limites": ["Personalidade, travas e o instalador so o Claude Code muda; o Univo propoe em pedidos\\."],
    },
    {
        "id": "univo-android", "nome": "univo-android (o Qwen do Termux)", "pasta": _CAMINHO_PC('Projetos', 'univo-android'), "publico": False,
        "o_que": "Projeto de trabalho do Univo do celular: blueprint do A12, plano e decisoes (o codigo fica na casa-mae).",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md", "memoria/BLUEPRINT-A12.md"],
        "fora": [],
        "comandos": {"estado": ["git", "status", "--short", "--branch"]},
        "limites": ["O codigo do univo-android mora na casa-mae (android-casa), em scripts\\celular-kit."],
    },
    {
        "id": "kit-ia", "nome": "kit-ia-professor (IA gratuita e economia)", "pasta": _CAMINHO_PC('Projetos', 'kit-ia-professor'), "publico": False,
        "o_que": "OmniRoute, combos gratuitos, Hermes como trabalhador e a politica de divisao do trabalho entre as IAs.",
        "comecar": ["LEIA-ME.md", "POLITICA-DIVISAO-TRABALHO.md"],
        "fora": ["logs"],
        "comandos": {},
        # 29/11/2026: a pasta e uma juncao para C:\Projetos\Skills De IA\kit-ia-professor, que esta no repositorio
        # privado RafaParise/skills-de-ia (commit e envio pelo Claude Code)
        "limites": ["Fica no repositorio privado skills-de-ia: so ler; commit so pelo Claude Code. Configuracao de conta ou chave nunca."],
    },
    {
        "id": "univo-sync", "nome": "univo-sync (Bancada-Sync: FortiGate 60D + univo-infra)", "pasta": _CAMINHO_PC('Projetos', 'univo-sync'), "publico": False,
        "o_que": "A rede da bancada (FortiGate 60D: LAN1 10.0.20.0/24, LAN2 ARENA, DMZ do A12) e a infraestrutura comum "
                 "de todos os projetos: Tailscale, Caddy, AdGuard, Univo, sentinela e bot do A12. A telemetria sutil "
                 "(memoria/telemetria/RESUMO.md, de 5 em 5 min) e a saude dos equipamentos: um alerta e uma hipotese com numero.",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md", "docs/decisoes-provisionamento.md", "memoria/telemetria/RESUMO.md", "docs/telemetria.md"],
        "fora": ["logs", "data"],
        "comandos": {"testes": [_PY, "-m", "unittest", "discover", "-s", "tests"],
                     "projetos": [_PY, "scripts/projetos_infra.py", "verificar"]},
        "limites": [
            "Nunca mandar comando ao FortiGate: so o Claude Code roda os scripts de provisionamento (mexem na rede inteira).",
            "Nunca ler .env, equipamento.local.md nem logs/: senha do admin, numero de serie e configuracao completa.",
            "Explicar e propor mudancas de regra de firewall; aplicar so com o Claude Code.",
        ],
    },
    {
        "id": "aulas-praticas", "nome": "Aulas Praticas (atividades das aulas, repositorio privado)", "pasta": _CAMINHO_PC('Projetos', 'Aulas Práticas'), "publico": False,
        "o_que": "As aulas praticas do professor: uma pasta 'Registro da Aula (SxxAy) <Tema>' por aula com 7 arquivos "
                 "(plano, roteiro do professor, guia com gabarito, registro do aluno, registro ADAPTADO para estudante com "
                 "diagnostico, script Python offline e .bat), gerados por ferramentas/gerar_aulas.py a partir de "
                 "ferramentas/aulas/aula_<id>.py e adaptado_<id>.py. Caso real: ARENA, Univo-Sync ou Android Embedded; "
                 "na CCM (Carreira e Competencias, 2a C) o caso ficticio 'Primeiro Salario'. Plano semanal: "
                 "ferramentas/gerar_plano_semanal.py; envio a pasta da escola: ferramentas/enviar_escola.py (so com pedido).",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md", "ferramentas/LEIA-ME.md", "README.md"],
        "fora": ["_capturas-locais", "_material-oficial", "ferramentas/_imagens"],
        "comandos": {
            "estado": ["git", "status", "--short", "--branch"],
            "historico": ["git", "log", "--oneline", "-15"],
        },
        "limites": [
            "Sem nome, nota ou foto de aluno; nunca abrir MAPAO_*.xlsx nem _capturas-locais.",
            "Nunca vai para o arena-console publico. Commit e push so pelo Claude Code.",
            "Registro adaptado: mesmo objetivo e habilidade; a folha nao diz o diagnostico de ninguem e nao traz resposta.",
        ],
    },
    {
        "id": "ordoc", "nome": "Ordoc (app do professor: Diario de Classe, Sala do Futuro e BI)", "pasta": _CAMINHO_PC('Projetos', 'ordoc'), "publico": False,
        "o_que": "App nativo em Rust (Windows + Android) que junta Diario de Classe, Sala do Futuro e paineis de BI num banco local "
                 "cifrado (SQLCipher), com fila Outbox offline-first, motor de alertas de risco e sincronizacao P2P cifrada "
                 "PC <-> A12 pela malha da bancada. Lida com dado de alunos menores: so estrutura e contagens saem do aparelho.",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md"],
        # memoria/claude: espelho da memória do Claude (as sessões do Claude no Ordoc não viram memória do Univo)
        "fora": ["target", "memoria/claude"],
        "comandos": {
            "estado": ["git", "status", "--short", "--branch"],
            "historico": ["git", "log", "--oneline", "-15"],
            "testes": ["cargo", "test", "--workspace"],
        },
        "limites": [
            "Dado de aluno (nome, RA, nota, frequencia) nunca em arquivo de texto, commit, log, mensagem ou IA: so no banco cifrado do app.",
            "Nunca abrir, copiar nem enviar o banco do app (*.db) nem o cofre de sessao (*.enc).",
            "Nunca acessar a SED, a Sala do Futuro ou os paineis de BI pela conta do Rafael: so o Claude Code, so leitura, com saida anonima (estrutura e contagens).",
            "Nunca lancar chamada ou nota no sistema oficial: so com o \"sim\" do Rafael para cada operacao.",
            "Nunca rodar os scripts da raiz (0*-*.ps1, bootstrap*.ps1): eles regeneram o projeto e apagam o ordoc-core.",
            "Compila neste PC com a toolchain gnullvm (rustup override da pasta) e o llvm-mingw; como, em memoria/ESTADO.md.",
        ],
    },
    {
        "id": "carro-diag", "nome": "carro-diag (diagnostico do Gol 2003 pelo celular)", "pasta": _CAMINHO_PC('Projetos', 'carro-diag'), "publico": False,
        "o_que": "App Univo Injecao (100% Rust, NativeActivity, br.univo.injecao) que le a central do VW Gol 2003 1.0 8V (EA111, "
                 "Magneti Marelli IAW 4SV) pelo Galaxy A12 com o cabo KKL 409.1 (FTDI, driver proprio por usbfs): painel, roteiro, "
                 "sensores, saude, dirigir com voz, consumo, relatorio, Cuidados (manutencao) e telemetria carro.* para o tel.db. "
                 "Cabo chega 17-28/12/2026; ate la so simulacao (nunca gravada). Estudo da injecao programavel propria: docs/INJECAO-PROPRIA.md.",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md", "docs/UNIVO-INTEGRACAO.md", "docs/INJECAO-PROPRIA.md", "docs/PESQUISA.md", "docs/PRIMEIRO-TESTE.md"],
        "fora": ["terceiros", "leituras"],
        "comandos": {
            "estado": ["git", "status", "--short", "--branch"],
            "historico": ["git", "log", "--oneline", "-15"],
            "cabo": ["pwsh", "-NoProfile", "-File", _CAMINHO_PC('Projetos', 'carro-diag', 'ferramentas', 'identificar_cabo.ps1')],
        },
        "limites": [
            "Leitura da central (identificacao, falhas, grupos de valores) e livre; quem roda no carro e o Rafael ou o Claude Code.",
            "Apagar falhas, ajuste basico, teste de atuadores: so com o \"sim\" do Rafael na tela, carro parado. O Univo so pede.",
            "Proibido sempre: codificar a central, gravar adaptacao, EEPROM/flash, imobilizador (endereco 25), SKC/login.",
            "Nunca rodar programa de terceiros (terceiros\\) fora da lista de LEIA-ME.md nem versao com outro hash.",
            "Dado da simulacao nunca vai para telemetria nem analise; carro.* antes do cabo chegar e erro a avisar.",
            "Injecao programavel propria: so estudo ate o Rafael decidir comprar; nada liga no carro sem ele.",
            "Diagnostico explicado sempre com [Certo]/[Provavel]/[Palpite] e a fonte de conhecimento/4sv.json ou docs/PESQUISA.md.",
        ],
    },
    {
        "id": "univo-telemetria", "nome": "univo-telemetria (telemetria de tudo para as IAs)", "pasta": _CAMINHO_PC('Projetos', 'univo-telemetria'), "publico": False,
        "o_que": "Coletor em Rust, invisivel e leve (tarefa Univo-Telemetria, ~18 MB), que mede o PC (CPU, RAM, GPU, rede por "
                 "adaptador, USB e hub, servicos, scripts da area de trabalho e dos projetos), o A12 pelo adb (bateria, temperaturas, "
                 "sensores, rotacao, toques por app, redes ativas, controles e teclados externos, Bluetooth, apps de ligacao) e o "
                 "FortiGate (cada porta, DMZ, sessoes, DHCP) e grava no SQLite; os topicos tel-pc/tel-a12/tel-fgt.md vao para os dois Univo.",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md", "docs/DESENHO.md", "docs/FORTIGATE-E-SERVIDOR.md"],
        "fora": ["target"],
        "comandos": {
            "estado": ["git", "status", "--short", "--branch"],
            "historico": ["git", "log", "--oneline", "-15"],
            "status": ([os.path.join(os.environ.get("LOCALAPPDATA", ""), "univo-telemetria", "bin", "univo-tel.exe"), "status"]
                       if os.name == "nt" else [os.path.expanduser("~/.local/bin/univo-tel"), "status"]),
        },
        "limites": [
            "So numeros e nomes de processo/pacote/servico/script; nunca titulo, URL, texto, argumento, MAC, IP, SSID, numero de serie, dado de aluno.",
            "Parar o coletor so com o arquivo PARAR; nunca matar o processo nem mexer na tarefa Univo-Telemetria sem o Claude Code.",
            "Celular so leitura pelo adb; FortiGate: o coletor nao guarda senha, comando de FortiGate e texto para o Rafael.",
            "Numero repassado ao Rafael leva [Certo]/[Provavel]/[Palpite] e diz de qual topico tel-*.md e de quando e.",
        ],
    },
    {
        "id": "parise-linux", "nome": "parise-linux (o PC no Linux Bazzite, desde 30/11/2026)", "pasta": _CAMINHO_PC('Projetos', 'parise-linux'), "publico": False,
        "o_que": "Migracao Windows -> Linux (Bazzite) do PC: servicos systemd --user (OmniRoute, ponte, Headroom, Hermes, "
                 "telemetria, guarda, AdGuard), scripts de root que o Rafael roda, ponte criptografada de segredos do Windows "
                 "e o painel verificar.sh. O Windows segue no Kodak (dual boot).",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md", "PENDENCIAS-DO-RAFAEL.md", "docs/ACESSO-REMOTO-LINUX.md"],
        "fora": ["backup-windows"],
        "comandos": {
            "verificar": ["bash", _CAMINHO_PC('Projetos', 'parise-linux', 'scripts', 'verificar.sh')],
        },
        "limites": [
            "So ler e conferir (verificar.sh); servico, firewall, Tailscale e scripts de root sao do Claude Code e do Rafael.",
            "Nunca rodar nada com sudo nem os scripts configurar-como-root*.sh; nunca abrir ~/.config/parise-linux (chaves).",
            "O pacote de segredos do Windows (segredos.bin) so o Rafael ou o Claude Code importam, com o Rafael presente.",
        ],
    },
    # 06/12/2026: a IA independente do Rafael (pedido dele: deixar de ser Qwen/Hermes e ser uma IA propria)
    {
        "id": "univo-core", "nome": "univo-core (a IA independente do Rafael, PC e celular)", "pasta": _CAMINHO_PC('Projetos', 'univo-core'), "publico": False,
        "o_que": "Agente proprio em Python (so biblioteca padrao) escrito do zero pelo metodo replica a partir do Qwen Code e do "
                 "Hermes: laco com ferramentas, politica proibir/perguntar/permitir, modelos trocaveis (OmniRoute, llama.cpp), "
                 "sessoes redigidas e o SABER offline embutido (guias, receitas, licoes). Comando: univo.",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md", "README.md", "replica/arquitetura.md"],
        "fora": ["saber"],
        "comandos": {
            "status": ["python3", "-m", "univo", "status"],
        },
        "limites": [
            "Mudanca na politica (univo/politica.py) so com teste novo; chave nunca no repositorio (o config so aponta o .env).",
            "Sala limpa: nunca copiar codigo do Qwen Code nem do Hermes; estudar so ajuda, documentacao e comportamento.",
        ],
    },
    # 05/12/2026: os tres abaixo existiam no GitHub e no disco, mas o Univo nao os conhecia.
    {
        "id": "univo-unificado", "nome": "univo-unificado (o PC e o celular como um so)", "pasta": _CAMINHO_PC('Projetos', 'univo-unificado'), "publico": False,
        "o_que": "Projeto-guia sem copia de codigo: inventario de todos os scripts de todos os projetos, a matriz de paridade "
                 "PC x celular (o que tem num tem no outro), o tema comum (pixel, preto e azul #0078D4), o modo servidor "
                 "(servidor.py: o celular so serve na mesma rede do PC) e o guia do root do A12.",
        "comecar": ["CLAUDE.md", "memoria/ESTADO.md", "README.md", "docs/SERVIDOR.md", "docs/PARIDADE.md"],
        "fora": [],
        "comandos": {
            "paridade": [_PY, _CAMINHO_PC('Projetos', 'univo-unificado', 'bin', 'um.py'), "paridade"],
        },
        "limites": [
            "So ler e conferir (um.py paridade); o modo servidor e o root sao do Claude Code e do Rafael.",
            "Root do A12: nunca (Magisk pergunta ao Rafael; regra do Android Embeeded).",
        ],
    },
    {
        "id": "ordoc-publico", "nome": "ordoc-publico (nucleo aberto do Ordoc, AGPL-3.0)", "pasta": _CAMINHO_PC('Projetos', 'ordoc-publico'), "publico": True,
        "o_que": "A parte aberta do Ordoc em Rust: cifra (ordoc-crypto), nucleo de IA local/online com higienizador (ia-nucleo) "
                 "e o dominio do professor (ordoc-core). Publicada a partir do ordoc privado, sem dado nem portal.",
        "comecar": ["README.md", "CONTRIBUTING.md", "docs"],
        "fora": ["target"],
        "comandos": {},
        "limites": [
            "Repositorio PUBLICO: so ler; o que entra aqui sai do ordoc privado pelo Claude Code, com a conferencia antes de publicar.",
        ],
    },
    {
        "id": "ordoc-alunos", "nome": "ordoc-alunos (painel do aluno, site estatico cifrado)", "pasta": _CAMINHO_PC('Projetos', 'ordoc-alunos-site'), "publico": True,
        "o_que": "Site estatico (index.html, app.js) do painel do aluno do Ordoc: so texto cifrado; a chave vai no link de cada aluno.",
        "comecar": ["index.html", "app.js"],
        "fora": ["d"],
        "comandos": {},
        "limites": [
            "Repositorio PUBLICO e com dado cifrado de aluno (pasta d): so ler o codigo; nunca abrir, decifrar nem copiar a pasta d.",
        ],
    },
]
# O que fica fora de proposito (aparece na lista para o Univo saber que existe e por que nao entra).
FORA_DO_REGISTRO = {
    "adguard-home": "acesso de um AdGuard antigo (credenciais: nao ler); o AdGuard novo vive no univo-sync",
    "Criador De Apps PedagÃ³gicos": "copia velha do ARENA com nome corrompido; o ARENA certo e ~/Projetos/arena-console",
    # 29/11/2026: as pastas abaixo ganharam repositorio PRIVADO no GitHub (RafaParise/<nome>), com envio a cada commit
    "Skills De IA": "o kit de IA gratuita (kit-ia-professor) e a skill Replica de terceiros; repositorio skills-de-ia; so de consulta",
    "ferramentas": "programas de terceiros (SDK do Android, jadx, rclone, testdisk...); fora do Git, baixam de novo",
    "hermes-trabalho": "a pasta de trabalho do proprio Hermes (repositorio hermes-trabalho, commit automatico)",
    "qwen-celular": "a caixa de pedidos e entregas do univo-android (repositorio qwen-celular, commit automatico)",
    "philco tv sw embedded": "rascunhos do Gemini para a TV Philco, nunca rodados (repositorio philco-tv-sw-embedded)",
    "parise-sync": "eventos antigos do FortiGate, de quando o univo-sync se chamava parise-sync (repositorio parise-sync-historico)",
    "Need For Speed Underground 2": "pasta de jogo, nao e projeto",
    "Need for Speed Most Wanted Black Edition": "pasta de jogo, nao e projeto",
    "_univo-trabalho": "as copias de trabalho do Univo (projetos.py copias)",
    # 30/11/2026, Linux: o nome da pasta sem a letra corrompida e os dois repositorios publicos do Ordoc
    "Criador De Apps Pedagógicos": "copia velha do ARENA (no Windows o nome vinha corrompido); o ARENA certo e arena-console",
    "ordoc-alunos-site": "painel publico gerado pelo ordoc (ferramentas/publicar_painel.py); nao se edita a mao",
    "ordoc-publico": "nucleo aberto do Ordoc (repositorio publico); mudancas passam pelo projeto ordoc",
    # 09/12/2026: vitrines PUBLICAS geradas por filtro (lista permitida + trocas + varredura); nunca se editam a mao
    "android-embedded": "vitrine publica do Android Embeeded (scripts/publicar.py da casa-mae); release v2026.12.09",
    "android-root": "vitrine publica do root com Magisk (scripts/publicar-root.py da casa-mae); release v2026.12.09",
    "univo": "vitrine publica do Univo: core, windows, telemetria, unificado (univo-core/bin/publicar-vitrine.py)",
    "univo-injecao": "vitrine publica do app do carro (carro-diag/ferramentas/publicar.py); release v0.1.0",
    "windows-embedded": "vitrine publica do WinOptimizador + SSD portatil + janela no Linux (Windows 10 Embeeded/ferramentas/publicar.py)",
    "LEIA-ME.md": "mapa rapido dos projetos (copia do memoria/MAPA-PROJETOS.md da casa-mae)",
}

EXT_TEXTO = {".py", ".js", ".mjs", ".ts", ".rs", ".html", ".htm", ".css", ".md", ".txt", ".json", ".yaml", ".yml", ".toml", ".ini",
             ".cfg", ".bat", ".cmd", ".ps1", ".psm1", ".sh", ".java", ".kt", ".xml", ".gradle", ".c", ".h", ".cpp", ".lua",
             ".sql", ".reg", ".csv", ".opt", ".info", ".glsl", ".slang", ".gitignore", ".gitattributes", ""}
SEMPRE_FORA = {".git", "node_modules", "__pycache__", "venv", ".venv", "_univo-trabalho"}
RE_NOME_PROIBIDO = re.compile(r"(?i)(^|[\\/])(\.env[^\\/]*|auth\.json|token[^\\/]*|.*\.(pem|key|pfx|p12|kdbx))$|mapao|boletim")
RE_PASTA_ALUNO = re.compile(r"(?i)(^|[\\/])(alunos?|turmas?|notas)([\\/]|$)")
MAX_ARQUIVO = 1_500_000
LINHAS_POR_PEDACO = 40
MAX_LEITURA = 300
MAX_MAPA = 120_000
SENSIVEL = [re.compile(p) for p in (
    r"""(?i)(api[_-]?key|secret|passw(or)?d|senha|token)\s*[:=]\s*["']?[A-Za-z0-9_\-\.]{16,}""",
    r"(?<![A-Za-z0-9])(sk-|sk-or-v1-|nvapi-|gsk_|hf_|ghp_|github_pat_|tskey-|csk-|AIza)[A-Za-z0-9_\-]{12,}",
    r"(?i)\bBearer\s+[A-Za-z0-9_\-\.=]{20,}",
    r"eyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}",
    r"-----BEGIN [A-Z ]*PRIVATE KEY-----",
    r"[\w.+-]+@[\w-]+\.(com|br|org|net|edu|gov|io)\b",
    r"\b\d{3}\.\d{3}\.\d{3}-\d{2}\b",
    r"(?i)\bRA\s*[:=]?\s*\d{6,}",
)]
RE_SECUNDARIO = re.compile(r"(?i)(^|/)(tests?|testes|docs/auditoria\w*|_logs|_auditoria)/|\.json$")
RETIRADA = "[linha retirada: dado sensivel]"


def erro(msg) -> NoReturn:
    raise SystemExit("projetos: " + msg)


def projeto(pid):
    for p in REGISTRO:
        if p["id"] == pid:
            return p
    erro("projeto desconhecido: %s (use: %s)" % (pid, ", ".join(p["id"] for p in REGISTRO)))


def limpar_linha(linha):
    return RETIRADA if any(r.search(linha) for r in SENSIVEL) else linha


SEM_JANELA = 0x08000000 if os.name == "nt" else 0


def _git(pasta, *args, timeout=60):
    # stdin=DEVNULL: dentro da ponte (servico sem console) o git herdava uma entrada invalida e esperava ate o limite.
    r = subprocess.run(["git", "-C", str(pasta)] + list(args), capture_output=True, text=True, encoding="utf-8",
                       errors="replace", timeout=timeout, stdin=subprocess.DEVNULL, creationflags=SEM_JANELA)
    return r.stdout if r.returncode == 0 else None


def caminho_permitido(proj, rel):
    """True se o caminho relativo pode entrar no indice e na leitura (mesma regra para os dois)."""
    partes = rel.replace("\\", "/").split("/")
    caminho = "/".join(partes)
    fora = proj.get("fora", ())
    # "fora" aceita a 1a pasta ("target") ou um subcaminho ("memoria/claude")
    if any(p in SEMPRE_FORA for p in partes) or any(caminho == f or caminho.startswith(f + "/") for f in fora):
        return False
    if RE_NOME_PROIBIDO.search(rel) or RE_PASTA_ALUNO.search(rel):
        return False
    ext = pathlib.PurePath(rel).suffix.lower()
    nome = partes[-1]
    return ext in EXT_TEXTO and not (ext == "" and "." in nome[1:])


def arquivos_do_projeto(proj):
    """Os caminhos relativos do projeto: os que o git acompanha (sem jogo, BIOS, save...); sem git, a pasta inteira."""
    pasta = pathlib.Path(proj["pasta"])
    if not pasta.is_dir():
        return []
    lista = None
    if (pasta / ".git").exists():
        saida = _git(pasta, "-c", "core.quotepath=off", "ls-files", "-z")
        if saida is not None:
            lista = [c for c in saida.split("\0") if c]
    if lista is None:
        lista = []
        for raiz, dirs, nomes in os.walk(pasta):
            dirs[:] = sorted(d for d in dirs if d not in SEMPRE_FORA and not d.startswith("."))
            for n in sorted(nomes):
                lista.append(os.path.relpath(os.path.join(raiz, n), pasta).replace("\\", "/"))
    return [c for c in lista if caminho_permitido(proj, c)]


def ler_texto(caminho):
    """O texto do arquivo, ou None se for binario, grande demais ou nao existir."""
    try:
        if caminho.is_symlink() or not caminho.is_file() or caminho.stat().st_size > MAX_ARQUIVO:
            return None
        bruto = caminho.read_bytes()
    except OSError:
        return None
    if b"\0" in bruto[:65536]:
        return None
    return bruto.decode("utf-8", errors="replace")


def _conectar():
    BASE.mkdir(parents=True, exist_ok=True)
    con = sqlite3.connect(str(INDICE), timeout=60)
    con.execute("CREATE TABLE IF NOT EXISTS arquivos (projeto TEXT, caminho TEXT, assinatura TEXT, primeira TEXT, linhas INTEGER,"
                " PRIMARY KEY (projeto, caminho))")
    con.execute("CREATE VIRTUAL TABLE IF NOT EXISTS trechos USING fts5(projeto UNINDEXED, caminho, inicio UNINDEXED,"
                " texto, tokenize='unicode61 remove_diacritics 2')")
    con.execute("CREATE TABLE IF NOT EXISTS feito (projeto TEXT PRIMARY KEY, quando TEXT, arquivos INTEGER)")
    return con


def primeira_linha(texto, rel):
    """A descricao de uma linha do arquivo: a docstring, o primeiro comentario ou o titulo."""
    for linha in texto.splitlines()[:40]:
        s = linha.strip().strip('"\'').strip()
        s = re.sub(r"^(#!.*|# -\*-.*|<\?xml.*|<!doctype.*|@echo off.*|use strict.*)$", "", s, flags=re.I)
        s = re.sub(r"^(#+|//+|/\*+|\*+|<!--|--|rem\s|::|;|r?\"\"\"|\'\'\')\s*", "", s, flags=re.I).strip()
        if len(s) >= 6 and not s.startswith(("import ", "from ", "{", "}", "<", "param(", "$")):
            return limpar_linha(s)[:110]
    return ""


def indexar(alvo=None, saida=print):
    con = _conectar()
    for proj in REGISTRO:
        if alvo and proj["id"] != alvo:
            continue
        pasta = pathlib.Path(proj["pasta"])
        rels = arquivos_do_projeto(proj)
        vistos, novos = set(), 0
        for rel in rels:
            arq = pasta / rel
            try:
                st = arq.stat()
            except OSError:
                continue
            assinatura = "%d:%d" % (st.st_size, int(st.st_mtime))
            vistos.add(rel)
            linha = con.execute("SELECT assinatura FROM arquivos WHERE projeto=? AND caminho=?", (proj["id"], rel)).fetchone()
            if linha and linha[0] == assinatura:
                continue
            texto = ler_texto(arq)
            con.execute("DELETE FROM trechos WHERE projeto=? AND caminho=?", (proj["id"], rel))
            if texto is None:
                con.execute("INSERT OR REPLACE INTO arquivos VALUES (?,?,?,?,?)", (proj["id"], rel, assinatura, "(binario ou grande)", 0))
                continue
            linhas = [limpar_linha(l) for l in texto.splitlines()]
            for i in range(0, max(len(linhas), 1), LINHAS_POR_PEDACO):
                con.execute("INSERT INTO trechos VALUES (?,?,?,?)", (proj["id"], rel, i + 1, "\n".join(linhas[i:i + LINHAS_POR_PEDACO])))
            con.execute("INSERT OR REPLACE INTO arquivos VALUES (?,?,?,?,?)",
                        (proj["id"], rel, assinatura, primeira_linha(texto, rel), len(linhas)))
            novos += 1
        sumidos = [r for (r,) in con.execute("SELECT caminho FROM arquivos WHERE projeto=?", (proj["id"],)) if r not in vistos]
        for rel in sumidos:
            con.execute("DELETE FROM trechos WHERE projeto=? AND caminho=?", (proj["id"], rel))
            con.execute("DELETE FROM arquivos WHERE projeto=? AND caminho=?", (proj["id"], rel))
        con.execute("INSERT OR REPLACE INTO feito VALUES (?,?,?)", (proj["id"], _agora(), len(vistos)))
        con.commit()
        gravar_mapa(con, proj)
        saida("%-17s %5d arquivos (%d novos ou mudados, %d sairam)" % (proj["id"], len(vistos), novos, len(sumidos)))
    if not alvo:        # 30/11/2026: projeto que saiu do REGISTRO sai do indice e dos mapas
        vivos = {p["id"] for p in REGISTRO}
        mortos = {r for (r,) in con.execute("SELECT projeto FROM feito UNION SELECT projeto FROM arquivos")} - vivos
        for pid in sorted(mortos):
            for tabela in ("trechos", "arquivos", "feito"):
                con.execute("DELETE FROM %s WHERE projeto=?" % tabela, (pid,))
            (MAPAS / ("%s.md" % pid)).unlink(missing_ok=True)
            saida("%-17s saiu do indice (nao esta mais no registro)" % pid)
        con.commit()
    gravar_indice_dos_mapas(con)
    con.close()
    return 0


def _agora():
    return datetime.datetime.now().strftime("%Y-%m-%d %H:%M")


def _ler_comeco(proj, rel, maximo):
    texto = ler_texto(pathlib.Path(proj["pasta"]) / rel)
    if not texto:
        return ""
    texto = "\n".join(limpar_linha(l) for l in texto.splitlines())
    return texto[:maximo] + ("\n[... continua: projetos.py ler %s %s]" % (proj["id"], rel) if len(texto) > maximo else "")


def texto_dos_limites(proj):
    linhas = ["- " + l for l in proj["limites"]] + ["- " + l for l in LIMITES_COMUNS]
    if proj["publico"]:
        linhas.insert(0, "- Repositorio PUBLICO no GitHub: tudo o que entra nele fica visivel para qualquer pessoa.")
    return "\n".join(linhas)


def gravar_mapa(con, proj):
    MAPAS.mkdir(parents=True, exist_ok=True)
    partes = ["# Mapa do projeto %s (%s)" % (proj["id"], proj["nome"]),
              "(gerado em %s por `projetos.py indexar`; nao editar: e refeito)" % _agora(), "",
              proj["o_que"], "", "Pasta: `%s` | repositorio %s" % (proj["pasta"], "PUBLICO" if proj["publico"] else "privado"), "",
              "## Limites do Univo neste projeto (definidos pelo Claude Code)", texto_dos_limites(proj), "",
              "## Comandos liberados (`projetos.py rodar %s NOME`)" % proj["id"]]
    partes += ["- %s: `%s`" % (n, " ".join(c)) for n, c in proj["comandos"].items()] or ["- nenhum (so ler)"]
    partes += ["", "## Comece por"] + ["- `projetos.py ler %s %s`" % (proj["id"], c) for c in proj["comecar"]]
    regras = _ler_comeco(proj, proj["comecar"][0], 14_000)
    if regras:
        partes += ["", "## %s (as regras do projeto, como estao no disco)" % proj["comecar"][0], regras]
    partes += ["", "## Arquivos (cada um com a primeira linha dele; busque com `projetos.py buscar TEXTO -p %s`)" % proj["id"]]
    pasta_atual = None
    for rel, primeira, n in con.execute("SELECT caminho, primeira, linhas FROM arquivos WHERE projeto=? ORDER BY caminho",
                                        (proj["id"],)):
        pasta = rel.rsplit("/", 1)[0] if "/" in rel else "."
        if pasta != pasta_atual:
            partes.append("\n### %s/" % pasta)
            pasta_atual = pasta
        partes.append("- %s (%d linhas)%s" % (rel.rsplit("/", 1)[-1], n, (": " + primeira) if primeira else ""))
    texto = "\n".join(partes)
    if len(texto) > MAX_MAPA:
        texto = texto[:MAX_MAPA] + "\n[... mapa cortado no limite; o resto aparece na busca]"
    (MAPAS / ("%s.md" % proj["id"])).write_text(texto + "\n", encoding="utf-8")


def gravar_indice_dos_mapas(con):
    feitos = {p: (q, n) for p, q, n in con.execute("SELECT projeto, quando, arquivos FROM feito")}
    linhas = ["# Os projetos do Rafael que o Univo conhece (gerado em %s)" % _agora(), "",
              "Regra de ouro: antes de responder sobre um projeto, `projetos.py mapa ID` e `projetos.py buscar`; cite arquivo e linha.",
              "", "| id | projeto | publico | arquivos | indexado em |", "|---|---|---|---|---|"]
    for p in REGISTRO:
        q, n = feitos.get(p["id"], ("nunca", 0))
        linhas.append("| %s | %s | %s | %s | %s |" % (p["id"], p["nome"], "sim" if p["publico"] else "nao", n, q))
    linhas += ["", "## Fora de proposito"] + ["- %s: %s" % kv for kv in FORA_DO_REGISTRO.items()]
    linhas += ["", "## Limites que valem em todos"] + ["- " + l for l in LIMITES_COMUNS]
    MAPAS.mkdir(parents=True, exist_ok=True)
    (MAPAS / "INDICE.md").write_text("\n".join(linhas) + "\n", encoding="utf-8")


# ------------------------------------------------------------------ consultas (as mesmas que a ponte do PC usa para o celular)
HORAS_EM_DIA = 2


def garantir_em_dia(horas=HORAS_EM_DIA):
    """Refaz o indice (so o que mudou: menos de 1 s) se a ultima vez passou de `horas`: a resposta nunca usa codigo velho."""
    try:
        con = _conectar()
        feitos = dict(con.execute("SELECT projeto, quando FROM feito"))
        con.close()
        limite = (datetime.datetime.now() - datetime.timedelta(hours=horas)).strftime("%Y-%m-%d %H:%M")
        if all(feitos.get(p["id"], "") >= limite for p in REGISTRO):
            return False
        indexar(saida=lambda *_: None)
        return True
    except (sqlite3.Error, OSError):
        return False

def consulta_fts(texto):
    palavras = re.findall(r"[\w.\-]{2,}", texto, flags=re.UNICODE)[:12]
    return " ".join('"%s"' % p.replace('"', "") for p in palavras)


def buscar_dados(texto, pid=None, n=10):
    if not isinstance(texto, str) or not (2 <= len(texto.strip()) <= 200):
        erro("a busca precisa de 2 a 200 caracteres")
    if pid:
        projeto(pid)
    garantir_em_dia()
    n = max(1, min(int(n), 40))
    con = _conectar()
    achados = []
    try:
        expr = consulta_fts(texto)
        if not expr:
            erro("a busca precisa de pelo menos uma palavra")
        for tentativa in (expr, expr.replace('" "', '" OR "')):
            sql = ("SELECT projeto, caminho, inicio, snippet(trechos, 3, '[', ']', ' ... ', 18), bm25(trechos, 0, 4.0, 0, 1.0), texto"
                   " FROM trechos WHERE trechos MATCH ?" + (" AND projeto = ?" if pid else "") + " ORDER BY 5 LIMIT ?")
            args = [tentativa] + ([pid] if pid else []) + [n * 4]
            achados = con.execute(sql, args).fetchall()
            if achados:
                break
        # O codigo de verdade vem antes do teste, do relatorio e do JSON de auditoria que so citam o nome.
        # A definicao (def/class/function NOME) e o texto exato da busca sobem; o bm25 e negativo: fator maior = mais acima.
        exato = texto.strip().lower()
        nomes = [re.escape(p) for p in re.findall(r"\w{3,}", texto)[:6]]
        if len(texto.split()) > 1:  # "teto da placa" tambem procura a funcao teto_da_placa
            nomes.insert(0, re.escape("_".join(texto.lower().split())))
        definicao = re.compile(r"(?im)^\s*(async\s+)?(def|class|function|const|let|var)\s+(%s)\b" % "|".join(nomes)) if nomes else None

        def pontos(a):
            fator = 0.5 if RE_SECUNDARIO.search(a[1]) else 1.0
            if definicao and definicao.search(a[5]):
                fator *= 6.0
            if exato in a[5].lower():
                fator *= 1.5
            return a[4] * fator
        achados = sorted(achados, key=pontos)[:n]
    finally:
        con.close()
    palavras = [_sem_acento(p) for p in re.findall(r"[\w.\-]{2,}", texto, flags=re.UNICODE)[:12]]
    return [{"projeto": p, "caminho": c, "linha": int(i) + _deslocamento(pedaco, palavras),
             "trecho": re.sub(r"\s+", " ", s).strip()[:300]} for p, c, i, s, _, pedaco in achados]


def _sem_acento(texto):
    import unicodedata
    return "".join(ch for ch in unicodedata.normalize("NFD", texto.lower()) if unicodedata.category(ch) != "Mn")


def _deslocamento(pedaco, palavras):
    """A linha EXATA dentro do pedaco de 40 (07/11: o Univo citava o comeco do pedaco como se fosse a linha): a que tem
    mais palavras da busca; empate, a primeira."""
    melhor, pontos = 0, 0
    for n, linha in enumerate(pedaco.splitlines()):
        limpa = _sem_acento(linha)
        p = sum(1 for w in palavras if w in limpa)
        if p > pontos:
            melhor, pontos = n, p
    return melhor


def ler_dados(pid, rel, inicio=1, fim=None):
    proj = projeto(pid)
    if not isinstance(rel, str) or not rel or len(rel) > 300 or ".." in rel.replace("\\", "/").split("/") or re.match(r"^([A-Za-z]:|[\\/~])", rel):
        erro("caminho invalido: use o caminho relativo do mapa (ex.: servidor/arena.py)")
    rel = rel.replace("\\", "/").strip("/")
    if not caminho_permitido(proj, rel):
        erro("esse arquivo nao esta liberado para leitura (binario, segredo, aluno ou fora da lista)")
    pasta = pathlib.Path(proj["pasta"]).resolve()
    alvo = (pasta / rel)
    try:
        if not alvo.resolve().is_relative_to(pasta):
            erro("caminho fora do projeto")
    except (OSError, ValueError):
        erro("caminho invalido")
    if (pasta / ".git").exists() and rel not in set(arquivos_do_projeto(proj)):
        erro("o git nao acompanha esse arquivo (jogo, BIOS, save ou temporario): fica fora")
    texto = ler_texto(alvo)
    if texto is None:
        erro("nao existe, e binario ou passa de 1,5 MB")
    linhas = texto.splitlines()
    try:
        comeco = max(1, int(inicio or 1))
        final = int(fim) if fim not in (None, "") else comeco + 119
    except (TypeError, ValueError):
        erro("inicio e fim precisam ser numeros")
    inicio, fim = comeco, min(final, comeco + MAX_LEITURA - 1, len(linhas))
    return {"projeto": pid, "caminho": rel, "inicio": inicio, "fim": fim, "total_linhas": len(linhas),
            "texto": "\n".join("%5d  %s" % (i, limpar_linha(l)) for i, l in enumerate(linhas[inicio - 1:fim], inicio))}


def mapa_dados(pid):
    projeto(pid)
    garantir_em_dia()
    arq = MAPAS / ("%s.md" % pid)
    if not arq.exists():
        erro("o mapa ainda nao existe: rode `projetos.py indexar %s`" % pid)
    return arq.read_text(encoding="utf-8")


def lista_dados():
    feitos = {}
    if INDICE.exists():
        con = _conectar()
        feitos = {p: (q, n) for p, q, n in con.execute("SELECT projeto, quando, arquivos FROM feito")}
        con.close()
    return [{"id": p["id"], "nome": p["nome"], "publico": p["publico"], "o_que": p["o_que"], "comandos": sorted(p["comandos"]),
             "indexado_em": feitos.get(p["id"], ("nunca", 0))[0], "arquivos": feitos.get(p["id"], ("", 0))[1]} for p in REGISTRO]


# ------------------------------------------------------------------ trabalho: comandos liberados e a copia do Univo
RE_TAREFA = re.compile(r"^[a-z0-9][a-z0-9-]{1,40}$")


def rodar(pid, nome, copia=None):
    proj = projeto(pid)
    if nome not in proj["comandos"]:
        erro("comando nao liberado em %s. Liberados: %s" % (pid, ", ".join(proj["comandos"]) or "nenhum"))
    pasta = pathlib.Path(proj["pasta"])
    if copia:
        pasta = COPIAS / copia
        if not RE_TAREFA.match(copia) or not pasta.is_dir() or not copia.startswith(pid + "-"):
            erro("copia desconhecida: veja `projetos.py copias`")
    r = subprocess.run(proj["comandos"][nome], cwd=str(pasta), capture_output=True, text=True, encoding="utf-8", errors="replace",
                       timeout=1800, stdin=subprocess.DEVNULL)
    saida = (r.stdout or "") + (r.stderr or "")
    linhas = [limpar_linha(l) for l in saida.splitlines()]
    print("\n".join(linhas[-200:]))
    print("[%s %s em %s: saida %d]" % (pid, nome, pasta, r.returncode))
    return r.returncode


def trabalhar(pid, tarefa, aplicar=False):
    proj = projeto(pid)
    if not RE_TAREFA.match(tarefa):
        erro("tarefa: letras minusculas, numeros e hifen (ex.: corrigir-busca)")
    pasta = pathlib.Path(proj["pasta"])
    if not (pasta / ".git").exists():
        erro("%s nao e repositorio git: aqui o Univo so le" % pid)
    destino = COPIAS / ("%s-%s" % (pid, tarefa))
    ramo = "Univo/" + tarefa
    cmd = ["git", "-C", str(pasta), "worktree", "add", str(destino), "-b", ramo]
    if destino.exists():
        erro("ja existe: %s" % destino)
    if not aplicar:
        print("Simulacao. Criaria a sua copia de trabalho em %s, no ramo %s (a pasta do projeto nao muda).\n"
              "Para criar: projetos.py trabalhar %s %s --aplicar" % (destino, ramo, pid, tarefa))
        return 0
    COPIAS.mkdir(parents=True, exist_ok=True)
    r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=300,
                       stdin=subprocess.DEVNULL, creationflags=SEM_JANELA)
    if r.returncode != 0:
        erro("o git recusou: " + (r.stderr or r.stdout).strip()[:300])
    print("Copia pronta: %s (ramo %s). Trabalhe e faca commit SO nela; ao terminar: projetos.py entregar %s-%s"
          % (destino, ramo, pid, tarefa))
    return 0


def copias_dados():
    itens = []
    if not COPIAS.is_dir():
        return itens
    for d in sorted(COPIAS.iterdir()):
        if not d.is_dir() or not (d / ".git").exists():
            continue
        pid = next((p["id"] for p in REGISTRO if d.name.startswith(p["id"] + "-")), None)
        if not pid:
            continue
        ramo = (_git(d, "rev-parse", "--abbrev-ref", "HEAD") or "?").strip()
        base = (_git(projeto(pid)["pasta"], "rev-parse", "--abbrev-ref", "HEAD") or "HEAD").strip()
        commits = (_git(d, "log", "--oneline", "%s..HEAD" % base) or "").strip().splitlines()
        sujos = (_git(d, "status", "--short") or "").strip().splitlines()
        itens.append({"nome": d.name, "projeto": pid, "ramo": ramo, "base": base, "commits": commits, "sem_commit": sujos})
    return itens


def entregar(nome):
    item = next((c for c in copias_dados() if c["nome"] == nome), None)
    if not item:
        erro("copia desconhecida: veja `projetos.py copias`")
    if not item["commits"]:
        erro("nada para entregar: faca commit na copia antes")
    pasta = COPIAS / nome
    diff = _git(pasta, "diff", "--stat", "%s..HEAD" % item["base"]) or ""
    PEDIDOS.mkdir(parents=True, exist_ok=True)
    arq = PEDIDOS / ("%s-revisar-%s.md" % (datetime.date.today().isoformat(), nome))
    texto = ("# Pedido de revisao: %s\n\nProjeto: %s | ramo: %s | sobre: %s\nPasta: %s\n\n## Commits\n%s\n\n## Arquivos\n```\n%s\n```\n\n"
             "Claude Code: revisar (git -C \"%s\" diff %s..%s), testar e, se aprovado, juntar no projeto. Veredito em retorno\\.\n"
             % (nome, item["projeto"], item["ramo"], item["base"], pasta, "\n".join("- " + c for c in item["commits"]),
                diff.strip(), pasta, item["base"], item["ramo"]))
    arq.write_text(texto, encoding="utf-8")
    print("Pedido deixado em %s. O Claude Code revisa e junta; ate la, o projeto continua como estava." % arq)
    return 0


# ------------------------------------------------------------------ linha de comando
def principal(argv):
    if not argv or argv[0] in ("-h", "--help", "ajuda"):
        print(__doc__)
        return 0
    cmd, resto = argv[0], argv[1:]
    opcoes = {}
    livres = []
    i = 0
    while i < len(resto):
        if resto[i] in ("-p", "--projeto", "-n", "--copia") and i + 1 < len(resto):
            opcoes[resto[i].lstrip("-")[0] if resto[i] != "--copia" else "copia"] = resto[i + 1]
            i += 2
            continue
        livres.append(resto[i])
        i += 1
    if cmd == "lista":
        for p in lista_dados():
            print("%-17s %-45s %s | %s arquivos, indexado em %s | comandos: %s\n    %s" % (
                p["id"], p["nome"], "PUBLICO" if p["publico"] else "privado", p["arquivos"], p["indexado_em"],
                ", ".join(p["comandos"]) or "nenhum", p["o_que"]))
        print("\nFora de proposito: " + "; ".join("%s (%s)" % kv for kv in FORA_DO_REGISTRO.items()))
        return 0
    if cmd == "indexar":
        return indexar(livres[0] if livres else None)
    if cmd == "buscar":
        if not livres:
            erro("uso: projetos.py buscar TEXTO [-p PROJETO] [-n 10]")
        achados = buscar_dados(" ".join(livres), opcoes.get("p"), opcoes.get("n", 10))
        if not achados:
            print("Nada achado. Tente outras palavras, ou `projetos.py mapa ID` para ver os arquivos.")
        for a in achados:
            print("%s:%s:%d  %s" % (a["projeto"], a["caminho"], a["linha"], a["trecho"]))
        return 0
    if cmd == "ler":
        if len(livres) < 2:
            erro("uso: projetos.py ler PROJETO CAMINHO [INICIO [FIM]]")
        d = ler_dados(livres[0], livres[1], *(livres[2:4]))
        print("%s:%s (linhas %d a %d de %d)\n%s" % (d["projeto"], d["caminho"], d["inicio"], d["fim"], d["total_linhas"], d["texto"]))
        if d["fim"] < d["total_linhas"]:
            print("[continua: projetos.py ler %s %s %d]" % (d["projeto"], d["caminho"], d["fim"] + 1))
        return 0
    if cmd == "mapa":
        if not livres:
            print((MAPAS / "INDICE.md").read_text(encoding="utf-8") if (MAPAS / "INDICE.md").exists() else "rode `projetos.py indexar`")
            return 0
        print(mapa_dados(livres[0]))
        return 0
    if cmd == "limites":
        alvos = [projeto(livres[0])] if livres else REGISTRO
        for p in alvos:
            print("## %s (%s)\n%s\n" % (p["id"], p["nome"], texto_dos_limites(p)))
        return 0
    if cmd == "rodar":
        if len(livres) < 2:
            erro("uso: projetos.py rodar PROJETO COMANDO [--copia NOME]")
        return rodar(livres[0], livres[1], opcoes.get("copia"))
    if cmd == "trabalhar":
        if len(livres) < 2:
            erro("uso: projetos.py trabalhar PROJETO TAREFA [--aplicar]")
        return trabalhar(livres[0], livres[1], "--aplicar" in livres[2:])
    if cmd == "copias":
        itens = copias_dados()
        if not itens:
            print("Nenhuma copia de trabalho do Univo (crie com `projetos.py trabalhar PROJETO TAREFA`).")
        for c in itens:
            print("%s (%s, ramo %s): %d commits, %d arquivos sem commit" % (c["nome"], c["projeto"], c["ramo"], len(c["commits"]),
                                                                            len(c["sem_commit"])))
        return 0
    if cmd == "entregar":
        if not livres:
            erro("uso: projetos.py entregar NOME")
        return entregar(livres[0])
    if cmd == "json":  # para a ponte e para testes: a mesma resposta em JSON
        print(json.dumps(lista_dados(), ensure_ascii=False))
        return 0
    erro("comando desconhecido: %s (veja `projetos.py ajuda`)" % cmd)


if __name__ == "__main__":
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except (AttributeError, OSError):
        pass
    sys.exit(principal(sys.argv[1:]))
