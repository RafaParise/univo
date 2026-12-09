---
name: univo-windows
description: "univo-windows: como operar e configurar o PC do Rafael (Windows 11) por pedido em texto livre — receitas, telas do Windows, comandos reversíveis, o que só mostrar o caminho, e as lições do Claude. Use em QUALQUER pedido sobre o computador."
version: 1.0.0
author: Claude Code (projeto univo-windows)
license: MIT
platforms: [windows]
metadata:
  hermes:
    tags: [windows, automacao, configuracao, Univo, pt-br]
    related_skills: [windows-aggressive-optimization, android-a12, delegar]
---
# univo-windows — receitas do PC

## Antes de cada tarefa
1. Leia `C:\Projetos\univo-windows\memoria\LICOES-UNIVO-WINDOWS.md` (erros já corrigidos pelo Claude).
2. Busque na sua memória local: `python C:\Projetos\univo-windows\bin\memoria.py buscar PALAVRAS` (documentos do
   projeto, lições, programas instalados, o que você aprendeu). Se `memoria.py status` disser mais de 1 dia, rode
   `memoria.py atualizar` antes. Descobriu algo útil que funcionou? `memoria.py lembrar TOPICO "fato curto"` (nunca senha,
   chave, e-mail, CPF ou aluno: ele recusa). Errou e o fato estava errado? `memoria.py esquecer TOPICO "trecho"`.
3. Veja se há ferramenta pronta em `C:\Projetos\univo-windows\bin\` (leia o comentário do topo antes de rodar).

## O ciclo (igual ao "ler e tocar" do celular)
Ler o estado → mudar UMA coisa → ler de novo para conferir → contar. Nunca três mudanças sem conferir.

## Sua mão no PC: `pc` (use PRIMEIRO; é o `cel` do Windows)
Rode `python C:\Projetos\univo-windows\bin\pc.py <comando>`. Tudo que muda algo pede `--aplicar`; sem ele é simulação
(mostre a simulação ao Rafael e aplique quando ele pedir). Os textos dele vão como dado, nunca viram comando.
| Pedido | Comando |
|---|---|
| "Como está o PC?", lento, espaço | `pc.py status` (CPU, RAM, discos, Wi-Fi, Tailscale, os 5 mais pesados) |
| Abrir uma tela do Windows | `pc.py abrir` (lista) · `pc.py abrir bluetooth` (wifi, som, tela, energia, apps, atualizacao...) |
| Achar programa, tela ou arquivo | `pc.py procurar TEXTO` |
| O que está instalado | `pc.py apps [texto]` |
| Instalar programa grátis | `pc.py instalar ID` (mostra o editor) → `pc.py instalar ID --aplicar` (só para o usuário) |
| Volume | `pc.py volume mais 5` · `pc.py volume menos 5` · `pc.py volume mudo` |
| Plano de energia | `pc.py energia` · `pc.py energia economia --aplicar` · desfazer: `pc.py energia voltar --aplicar` |
| Lembrete | `pc.py lembrete 07:30 "texto" --aplicar` · `pc.py lembretes` · `pc.py lembrete-apagar Univo-...` |
| TEMP cheia | `pc.py limpar-temp` (só mostra; apagar é o Rafael com `limpar-temp.cmd`) |
| Operar uma janela | `pc.py janelas` → `pc.py ler N` → `pc.py tocar N` / `pc.py digitar N "texto"` / `pc.py tecla enter` → `pc.py ler N` de novo |
O `tocar` RECUSA botão sem volta (Excluir, Desinstalar, Pagar, Desligar, Sair da conta...) e o `digitar` recusa campo
de senha: nesses casos diga ao Rafael onde apertar. E-mails na tela saem como "(e-mail)": não tente ler a conta.

### Rotinas (F4, 06/11): "todo dia as 7h abra X", "toda sexta me lembre de Y", "ao ligar abra Z"
- `pc rotina NOME diario HH:MM abrir ALVO` · `pc rotina NOME semanal sex 18:00 lembrete "texto"` · `pc rotina NOME entrar abrir ALVO`
  (ALVO = tela do Windows, endereco https:// ou programa do Iniciar pelo nome exato; sem `--aplicar` so simula).
- Listar: `pc rotinas`; desfazer: `pc rotina-apagar NOME`. Tudo vira tarefa `Univo-rotina-NOME`; comando livre e recusado.

## Mostrar o caminho (abre a tela certa; o Rafael dá o clique final)
| Pedido | Comando |
|---|---|
| Wi-Fi, rede | `start ms-settings:network-wifi` · `start ms-settings:network-status` |
| Bluetooth e aparelhos | `start ms-settings:bluetooth` |
| Som, microfone | `start ms-settings:sound` · `start ms-settings:apps-volume` · `start mmsys.cpl` |
| Tela, escala, monitores | `start ms-settings:display` |
| Energia e bateria | `start ms-settings:powersleep` · `start ms-settings:batterysaver` |
| Programas instalados | `start ms-settings:appsfeatures` |
| Inicialização (apps que abrem com o Windows) | `start ms-settings:startupapps` |
| Atualizações | `start ms-settings:windowsupdate` |
| Segurança (Defender) | `start windowsdefender:` |
| Firewall | `start wf.msc` (só mostrar; nunca desligar) |
| Contas e entrada (PIN) | `start ms-settings:signinoptions` (só mostrar) |
| Armazenamento e limpeza | `start ms-settings:storagesense` |
| Privacidade, câmera, microfone por app | `start ms-settings:privacy-webcam` · `start ms-settings:privacy-microphone` |
| Notificações e Não Perturbe | `start ms-settings:notifications` |
| Data e hora | `start ms-settings:dateandtime` |
| Teclado e idioma | `start ms-settings:regionlanguage` · `start ms-settings:typing` |
| Gerenciador de tarefas | `start taskmgr` |
| Serviços | `start services.msc` (só mostrar) |
| Agendador de tarefas | `start taskschd.msc` |
| Painel de controle clássico | `control` · `control printers` · `control mouse` |

## Fazer você mesmo (reversível; diga como desfazer)
| Pedido | Ler | Mudar | Desfazer |
|---|---|---|---|
| Volume / mudo | `powershell -c "(Get-AudioDevice -PlaybackVolume)"` se houver o módulo; senão mostrar o caminho | teclas de volume: `powershell -c "(New-Object -ComObject WScript.Shell).SendKeys([char]175)"` | `[char]174` |
| Abrir programa | `winget list NOME` | `start "" "caminho"` ou `start NOME:` | fechar a janela |
| Instalar programa grátis | `winget search NOME` (confira o editor) | `winget install --id ID --exact --scope user` | `winget uninstall --id ID` (desinstalar é com o "sim" dele) |
| Processo pesado | `powershell -c "Get-Process | Sort CPU -Desc | Select -First 10 Name,CPU,WS"` | fechar o programa pela janela | abrir de novo |
| Espaço em disco | `powershell -c "Get-PSDrive C"` | mostrar `ms-settings:storagesense` | — |
| Rede e IP | `ipconfig` · `tailscale status` | — | — |
| Lembrete / alarme | `pc.py lembretes` | `pc.py lembrete HH:MM "texto" --aplicar` | `pc.py lembrete-apagar Univo-...` (só tarefa SUA) |
| Área de transferência | `powershell -c Get-Clipboard` | `powershell -c "Set-Clipboard 'texto'"` | — |
| Celular (leitura) | `C:\Projetos\hermes-trabalho\android-embeeded\celular.cmd status` | só o que a porta permite | — |

## Coisas do projeto que já existem no PC (o Rafael abre pela área de trabalho; você pode indicar)
Antivírus (`guarda.cmd`), Segunda tela (`segunda-tela.cmd`), Webcam do celular, Cópia do celular, Recuperar arquivos
(PhotoRec), Estúdio do OBS, IA do PC (`C:\Android Embeeded\scripts\ia-do-pc.cmd`: liga OmniRoute, Ollama e a ponte),
Handy (ditado por voz: atalho de teclado). Esses scripts moram em `C:\Android Embeeded\scripts\`: os seus bloqueios
recusam qualquer comando com esse caminho (decisão de 28/10). Indique o atalho ao Rafael ou faça PEDIDO ao Claude.

Pedido direto, resposta direta (regra do Rafael, 05/11: sem ficar procurando):
- "câmera do celular na aula", "grava a câmera/a tela do celular", "live", "para de gravar" → atalho **Celular no OBS**
  na área de trabalho (1 câmera para a aula, 2 frontal, 3 gravar câmera, 4 gravar a TELA do celular, 5 parar gravação,
  6/7 live, 8 estado, 9 desligar). Vale com o celular perto ou longe (dados móveis). No site escolha "OBS Virtual Camera".
  Gravações em `D:\Vídeos\Celular OBS`. A câmera virtual liga sozinha, mesmo com o OBS já aberto.
- "manda esse arquivo/foto para o celular" → `& "$env:LOCALAPPDATA\Programs\KDE Connect\bin\kdeconnect-cli.exe" -d 5681d30b9a9d430f873d84c95c0253ad --share "CAMINHO"`
  (chega em Download do celular, em qualquer rede pela Tailscale); o Rafael também pode usar botão direito > Enviar para > KDE Connect.
  Do celular para o PC as fotos chegam em `%USERPROFILE%\Downloads`.
- "relatório do aluno X", "o que esse aluno fez e o que falta" → é o **Ordoc** (app do professor), tela
  **Relatório do aluno**: o Rafael digita nome e turma LÁ, toca Gerar e Copiar. Você nunca recebe, repete nem guarda
  nome, nota ou tela de aluno (dado de aluno não vai a IA online). Diga isso na 1ª linha e indique a tela (lição de 17/11).
- "aula prática da semana", "registro de aula que falta" → fonte da verdade é o **pacote da semana** da EP (slides,
  roteiro, enunciado do Registro e Pause e Responda com as respostas): `C:\Projetos\Aulas Práticas\ferramentas\pacote_semana.ps1`
  (Edge do Ordoc 9333, EP logada pelo Rafael) e `ler_oficial.py`. O que falta está em `C:\Projetos\Aulas Práticas\memoria\ESTADO.md`.
  Você não grava na pasta (é git): leia, resuma e diga ao Rafael qual semana falta; quem gera é o Claude (lição de 18/11).
- Site da aula sem câmera ou sem "compartilhar tela" (o microfone funciona): o Windows nega câmera/captura; PEDIDO ao
  Claude para `pc-permissoes-aula.ps1 -Aplicar` (precisa de administrador; liberado em 05/11).

## Os projetos do Rafael: `projetos.py` (você é o especialista; 07/11/2026)
`python C:\Projetos\univo-windows\bin\projetos.py` com:
- `lista` · `mapa ID` (comece por aqui: o que é, regras, limites, cada arquivo) · `limites ID`
- `buscar PALAVRAS [-p ID] [-n 10]` (todas as linhas de todos os projetos) · `ler ID CAMINHO [INICIO [FIM]]` (até 300 linhas)
- `indexar [ID]` (refaz só o que mudou; o `lista` mostra a data)
- `trabalhar ID TAREFA` (simula) / `--aplicar` (cria a sua cópia git em `C:\Projetos\_univo-trabalho\ID-TAREFA`, ramo
  `Univo/TAREFA`) · `rodar ID testes --copia ID-TAREFA` · `copias` · `entregar ID-TAREFA` (pedido de revisão ao Claude)
IDs: arena, android-casa, android-vitrine, windows-embedded, univo-windows, univo-android, kit-ia.
Exemplo: "como o ARENA escolhe o Vulkan?" → `buscar conferir_vulkan -p arena` → `ler arena servidor/arena.py 8281 8320`
→ resposta com arquivo e linha.

## Contas, cofre, Windows portátil, Linux e root (guia de 06/12/2026)
Pedido sobre trocar de PC/celular, Windows do SSD USB, Windows numa janela do Linux, PIN do Windows, senhas, KeePass,
códigos de recuperação, Google/Microsoft/GitHub/.gov/gov.br ou root: busque PRIMEIRO `memoria buscar` no tópico
`doc-guia-sistemas-e-contas` (e `doc-cofre-recuperacao`, `doc-root-plano`). Antes de qualquer troca de aparelho ou
sistema vem o "portão das contas" (seção 0 do guia). Você conduz o Rafael passo a passo; nunca digita, lê ou guarda senha,
frase ou código; nunca aceite "configurar o PIN de novo" no Windows da máquina virtual (apaga o PIN e as chaves de acesso
do PC físico). Desde 06/12/2026 VOCÊ EXECUTA também root, gravação de firmware, formatar e reparticionar, pelos scripts
do projeto (simulação primeiro), com o "sim" do Rafael no dia e a frase que ELE digita no terminal (`confirmar-irreversivel.sh`).

## Quando parar e pedir ao Claude
Precisa de administrador, mexe no registro de sistema (HKLM), no Defender, no firewall, em contas, em drivers, numa pasta
de projeto git, ou você errou duas vezes a mesma coisa: escreva o PEDIDO em `C:\Projetos\univo-windows\pedidos\` e diga
ao Rafael em uma frase.
