# Inventario de scripts (1463; gerado por `bin/um.py inventario` em 02/12/2026)

Nao editar a mao. Testes ficam de fora. O codigo mora em cada projeto; aqui fica so o mapa.

| Projeto | Scripts |
|---|---|
| Android Embeeded | 163 |
| Aulas Práticas | 260 |
| Skills De IA | 28 |
| Windows 10 Embeeded | 84 |
| android-embedded | 117 |
| arena-console | 346 |
| carro-diag | 2 |
| hermes-trabalho | 9 |
| ordoc | 260 |
| ordoc-alunos-site | 1 |
| ordoc-publico | 38 |
| parise-linux | 67 |
| philco tv sw embedded | 8 |
| univo-android | 19 |
| univo-sync | 37 |
| univo-telemetria | 14 |
| univo-windows | 10 |

## Android Embeeded

| Script | O que faz |
|---|---|
| `apps/botoes/construir.py` | Botões no painel rápido do A12 (pedido do Rafael, 25/11/2026; 2.0 em 29/11/2026): Captura, Volume +/-, Bloquear, |
| `apps/botoes/gerar_manifesto.py` | Escreve o AndroidManifest.xml do app Botões 2.0 (um serviço por botão do painel rápido). |
| `scripts/a12m/src/leitura.rs` | Leitores puros dos arquivos do kernel (texto -> numeros). Sem acesso a disco: os testes usam texto ficticio. |
| `scripts/a12m/src/main.rs` | a12m - sensor nativo do Galaxy A12 (Android Embeeded, 20/11/2026). |
| `scripts/a12m/src/sistema.rs` | Leitura do aparelho: /proc, /sys e propriedades. So leitura; nenhuma escrita no Android. |
| `scripts/a12m/src/spool.rs` | Spool do univo-telemetria (01/12/2026): o vigia grava, o PC le pelo adb (cabo, DMZ, Wi-Fi ou Tailscale) e nunca apaga. |
| `scripts/adb-remoto.py` | adb do PC com o A12 por 5 vias (29/11/2026): cabo > DMZ > rede local > gateway (hotspot/Bluetooth) > Tailscale. |
| `scripts/adguard-pc.ps1` | adguard-pc.ps1 - instala e cuida do AdGuard Home no PC (bloqueador de anuncios por DNS para o celular, so pela Tailscale). |
| `scripts/adguard-pc.py` | adguard-pc.py - controla o AdGuard Home do PC (bloqueador de anuncios por DNS do celular, pela Tailscale). So biblioteca padrao. |
| `scripts/ajustes-script.py` | Ajustes de configuracao do script original (Otimizacao Samsung A12.txt) que ainda faltavam, com registro para desfazer. |
| `scripts/antivirus-pc.ps1` | Segunda opiniao de antivirus no PC: ClamAV (codigo aberto), sem modo residente. Nao substitui o Microsoft Defender, que segue ligado em tempo real. |
| `scripts/auditoria-nativos.py` | Revisao dos apps e servicos NATIVOS (de sistema) ainda ativos: quem usa rede, CPU, alarmes, jobs, servicos e wakelocks. |
| `scripts/auditoria.py` | Auditoria do Galaxy A12 pelo ADB (somente leitura; --fumaca abre apps). Confere o que foi feito e o que costuma quebrar: |
| `scripts/backup-cartao.py` | Copia do projeto no cartao PORTATIL do A12, conferida por md5 com o cache descartado. |
| `scripts/backup-drive.py` | Backup dos projetos do PC no Google Drive do Rafael, com o rclone. So COPIA: nada no Drive e apagado nem sobrescrito por pasta vazia. |
| `scripts/celular-kit/bin/caixa` | caixa - recados com o PC (Claude Code, Hermes) por arquivos. De qualquer lugar (inclusive com dados moveis), pela ponte-pc na Tailscale, sem cabo. |
| `scripts/celular-kit/bin/cel` | cel - a mao do Qwen (e do Rafael) no proprio celular, sem root e sem PC: o adb do Termux ligado ao proprio aparelho pela depuracao sem fio. |
| `scripts/celular-kit/bin/controle-tv` | controle-tv: o celular como controle remoto de TVs da REDE (Wi-Fi da escola, de casa ou o hotspot do celular). |
| `scripts/celular-kit/bin/guarda` | guarda - vigia de arquivos do celular. O motor e o MESMO do PC (ClamAV): aqui so se percebe o arquivo novo e ele vai pela ponte, cifrado pela Tailscal |
| `scripts/celular-kit/bin/ia` | ia - o UNICO comando da IA do celular, o UNIVO (agente + modelos + memoria local). Versao 2026-11-13. |
| `scripts/celular-kit/bin/ligar-pc` | ligar-pc: acorda o PC desligado pelo cabo (Wake-on-LAN), a partir do Termux do A12. |
| `scripts/celular-kit/bin/link` | link - compartilha por LINK com QUALQUER aparelho (qualquer marca, sem instalar nada: so o navegador): a tela do |
| `scripts/celular-kit/bin/linux` | Linux (Debian) sem interface, como subsistema do Termux. So roda enquanto voce o usa: ao sair, nao sobra processo. |
| `scripts/celular-kit/bin/memoria` | memoria - a memoria local do Univo no celular: le, busca e guarda o que ele aprende (so texto, so no celular). |
| `scripts/celular-kit/bin/pedidos` | pedidos: a fila dos pedidos do Rafael ao Univo (pedido dele, 05/11: "cada requisicao organizada, sem atrapalhar o que |
| `scripts/celular-kit/bin/projeto` | Cria (se precisar) ~/projetos/<nome> com git e um QWEN.md de projeto, e abre o Qwen Code nele. |
| `scripts/celular-kit/bin/rede-root` | rede-root - a rede do A12 com ROOT (etapa 2 do memoria/ROOT-PLANO.md). Hoje (01/12/2026) o root AINDA NAO EXISTE: |
| `scripts/celular-kit/bin/repasse` | repasse - o repasse do ARENA neste celular: partida "Estamos em casas diferentes" entre alunos em casas diferentes, |
| `scripts/celular-kit/bin/saida` | saida - liga e desliga a SAIDA DE INTERNET PELO PC (Tailscale "exit node") e VIGIA: se o PC some, ou se a internet para de |
| `scripts/celular-kit/bin/sentinela` | sentinela - o vigia deste celular (univo-sync): temperatura, bateria, memoria, tempo ligado e ping ao gateway, uma |
| `scripts/celular-kit/bin/telemetria` | telemetria - o Univo Core mede aparelhos (hardware, software, rede e o que o ARENA precisa), sem dado pessoal. |
| `scripts/celular-kit/bin/usbc` | usbc - telemetria de TUDO que se liga no USB-C do A12 (pedido do Rafael, 01/12/2026, preparado na etapa 1 do root). |
| `scripts/celular-kit/boot/iniciar-a12` | Termux:Boot roda isto quando o celular liga (copiado para ~/.termux/boot/): sobe o sshd (so 127.0.0.1) e o guarda da saida de internet, se ela estiver |
| `scripts/celular-kit/papel/compilar.ps1` | Compila o papel de parede rolante em papel.apk (sem Android Studio, sem Gradle). |
| `scripts/celular-kit/status/status_univo.py` | Mensagens de status do Univo: uma logica so para o PC (Hermes) e o celular (Qwen Code e `ia qwen`). 18/11/2026. |
| `scripts/celular-kit/tela/compilar.ps1` | Compila Tela.java em tela.dex. Ferramentas portateis em C:\Projetos\ferramentas\compilar-dex (JDK e R8 oficiais, com hash conferido); nada e instalado |
| `scripts/celular-obs.cmd` | Celular no OBS do PC: camera da aula, gravar camera ou tela, live. Perto ou longe (cabo, Wi-Fi ou dados moveis pela Tailscale). |
| `scripts/checklist-script.py` | Checklist do script original (Otimizacao Samsung A12.txt), item por item, lendo o estado REAL do aparelho pelo ADB. |
| `scripts/continuar-projeto.cmd` | Continua o projeto Android Embeeded sozinho (Claude; se o limite acabar, modelos gratuitos). Para parar: crie diagnostico\PARAR. |
| `scripts/continuar-projeto.ps1` | continuar-projeto.ps1 - continua o projeto SOZINHO, sem tela, e nao para quando o limite da conta Claude acaba. |
| `scripts/controle-medir.py` | Mede o intervalo entre os pacotes de cada controle no A12: serve para comparar Bluetooth, cabo USB-C e Wi-Fi ligado ou desligado. |
| `scripts/copia-a12.cmd` | title Copia local do celular |
| `scripts/copia-a12.py` | Copia local do Galaxy A12 e restauracao por cima do firmware original. Guia completo: memoria/COPIA-E-RESTAURAR.md. |
| `scripts/cruzar-uad.py` | Cruza pacotes com a lista UAD-ng e com o estado do aparelho (ultima sonda em diagnostico/). |
| `scripts/dados-moveis.py` | Quem gastou dados MOVEIS (e Wi-Fi) no aparelho: soma o historico que o proprio Android guarda, por aplicativo. |
| `scripts/depuracao-sem-fio.py` | Religa a Depuracao por Wi-Fi do A12 pelo cabo (o Android a desliga sozinho ao trocar de rede ou reiniciar). |
| `scripts/fdroid-baixar.py` | Baixa APKs da F-Droid conferindo a cadeia de confianca do repositorio e, com --instalar, instala por ADB. |
| `scripts/fortigate-bancada.cmd` | Duplo clique: a porta 2 do FortiGate (switch da bancada) ganha internet e o PC acessa o aparelho. Digite usuario e senha quando pedir. |
| `scripts/fortigate-bancada.ps1` | fortigate-bancada.ps1 - aplica (ou desfaz) no FortiGate 60D a "porta 2 de bancada": o aparelho ligado no switch da |
| `scripts/fortigate-portas.cmd` | Duplo clique: todas as entradas do FortiGate (portas 1 e 3-7, porta 2 e DMZ) dao internet a qualquer aparelho e o PC alcanca o que estiver ligado. Dig |
| `scripts/fortigate-portas.ps1` | fortigate-portas.ps1 - deixa TODAS as entradas do FortiGate 60D versateis (pedido do Rafael, 20/11/2026): qualquer |
| `scripts/fortigate-recuperar-senha.cmd` | Recupera a senha do admin do FortiGate pelo cabo de console (conta de manutencao). Siga o que a janela pedir. |
| `scripts/fortigate-recuperar-senha.ps1` | fortigate-recuperar-senha.ps1 - recupera a senha do "admin" do FortiGate 60D pela conta de manutencao. |
| `scripts/fortigate-wol.cmd` | Duplo clique: aplica no FortiGate a regra do celular acordar o PC. Digite usuario e senha quando pedir. |
| `scripts/fortigate-wol.ps1` | fortigate-wol.ps1 - aplica (ou desfaz) no FortiGate 60D a regra que deixa o celular acordar o PC (Wake-on-LAN). |
| `scripts/gerar-guia-ia.py` | Poe no guia memoria/GUIA-IA-NO-CELULAR.md o texto ATUAL de scripts/celular-kit/bin/ia, no bloco que o Rafael cola no Termux |
| `scripts/guarda.cmd` | title Guarda - antivirus |
| `scripts/guarda.ps1` | Liga a vigia de arquivos (guarda.py) a cada login, sem janela e com prioridade baixa. Nao mexe em Defender, firewall, VPN ou DNS. |
| `scripts/guarda.py` | guarda: vigia de arquivos com o motor ClamAV, o mesmo para o PC e o celular (`celular-kit/bin/guarda` manda os arquivos do celular para ca). |
| `scripts/hermes-espelho.ps1` | Espelha o estado do Hermes (so texto) em memoria\hermes-espelho\ para a sessao na nuvem enxergar, e traz de volta as revisoes da nuvem. |
| `scripts/hermes-fila.ps1` | Mostra o estado da fila do Hermes sem gastar token e sem alterar arquivos do projeto nem da pasta do Hermes. Unico efeito: atualiza as refs locais do  |
| `scripts/ia-celular.py` | Conversa com a IA local do celular (Qwen2.5 0.5B no Termux, llama-server em 127.0.0.1:8080 DENTRO do aparelho). |
| `scripts/ia-do-pc.cmd` | Duplo clique: confere o que o celular usa no PC (Tailscale) e liga o que faltar (OmniRoute, Ollama, ponte). Detalhes em ia-do-pc.ps1. |
| `scripts/ia-do-pc.ps1` | Confere (e liga, se estiver desligado, menos a Tailscale: essa o Rafael conecta pelo icone dela) o que o celular usa no PC: Tailscale, OmniRoute, a po |
| `scripts/icone-fantasma.ps1` | Tira da tela inicial da Samsung um icone "fantasma": um "instale depois" do OMC ou de operadora para um app que |
| `scripts/icones-univo.py` | Icones estilo Univo (pedido do Rafael, 05/11/2026): todos os apps do A12 em pixel, verde puro sobre preto. |
| `scripts/inventario.py` | Inventario do Galaxy A12 (somente leitura): pacotes x classe UAD-ng x ultimo uso x permissoes sensiveis x INTERNET. |
| `scripts/kit-celular.ps1` | Monta e, com -Enviar, manda ao Termux do A12 (pelo cabo, scripts\termux.ps1) o kit completo do Qwen Code: |
| `scripts/limpar-temp.cmd` | title Limpar a pasta TEMP |
| `scripts/limpar-temp.ps1` | Mostra o que sobrou na pasta TEMP do Windows e, so depois de o Rafael digitar APAGAR, apaga. Quem roda e ele: nenhuma IA apaga por este script. |
| `scripts/lote-pacotes.py` | Desativa (ou reativa) um lote de pacotes do A12 pelo ADB, com travas. Padrao = simulacao. |
| `scripts/mapas-lugares.py` | Listas KML de LUGARES para o Organic Maps do A12 (so biblioteca padrao). Cada lista importa OCULTA (<visibility>0</visibility>): sem pinos no mapa; |
| `scripts/mapas-overture/baixar.py` | Passo 1: baixa do Overture Maps (Places) SO os lugares dentro do bbox de cada regiao, gravando um Parquet local. |
| `scripts/mapas-overture/comum.py` | Constantes e funcoes comuns dos scripts desta pasta (Overture Maps Places -> listas KML do Organic Maps). |
| `scripts/mapas-overture/exportar-jsonl.py` | Passo 3: exporta o recorte (places-recorte.parquet) para JSONL, um lugar por linha, so com os campos que o scripts/mapas-lugares.py usa. |
| `scripts/mapas-overture/recorte.py` | Passo 2: atribui a cada lugar o MUNICIPIO por poligono (malha municipal do IBGE, SP_Municipios_2025) e junta os dois extratos sem repetir id. |
| `scripts/medir.py` | Mede o desempenho do Galaxy A12 pelo ADB de forma repetivel, para comparar ANTES x DEPOIS de uma mudanca. |
| `scripts/microfone-bt.py` | Microfone do fone Bluetooth no celular, fora de chamada, e bloqueio do microfone do proprio celular (A12). |
| `scripts/modos.py` | Modos do A12 por ADB, sem root e reversiveis (so usam comandos do proprio Android 12; nada fica instalado nem rodando). |
| `scripts/monitor-virtual.ps1` | Monitor virtual do PC (Virtual Display Driver) para usar o celular como 2o monitor pelo Moonlight. |
| `scripts/navegador-a12.py` | navegador-a12.py - navegador de TESTE no proprio celular: comanda o Fennec do A12 pelo cabo (Marionette, o protocolo de depuracao do Firefox). So bibl |
| `scripts/navegador.py` | navegador.py - navegador de TESTE comum a todas as IAs: abre uma pagina num Chromium do PC, sem tela e com perfil descartavel, e devolve titulo e text |
| `scripts/nuvem-comum.ps1` | Funcoes comuns da sessao na nuvem (Claude Code on the web). So ASCII, como os outros .ps1 do projeto. |
| `scripts/nuvem-configurar.cmd` | Configura a sessao na nuvem em dois repositorios (cria o B privado e publica o espelho). Ver memoria\NUVEM-INICIAR.md |
| `scripts/nuvem-configurar.ps1` | Configura a sessao na nuvem em DOIS repositorios (uma vez; pode repetir sem medo): cria o repositorio B (privado, so da nuvem), |
| `scripts/nuvem-iniciar-pesquisa.cmd` | Inicia a sessao na nuvem com o ambiente "pesquisa" (rede Full, para pesquisa na web). Ver memoria\NUVEM-INICIAR.md |
| `scripts/nuvem-iniciar.cmd` | Inicia a sessao na nuvem (Claude Code on the web) com a frase-chave. Ver memoria\NUVEM-INICIAR.md |
| `scripts/nuvem-iniciar.ps1` | Inicia uma sessao na nuvem (Claude Code on the web) a partir do repositorio B (so da nuvem), com a frase-chave "Rotina unificada". |
| `scripts/nuvem-integrar.ps1` | Lista e integra os branches que as sessoes na nuvem enviaram ao repositorio B (so da nuvem). Quem roda: o Claude local ou o Rafael, DEPOIS de revisar  |
| `scripts/obs-controle.py` | Controla o OBS ABERTO por comando (obs-websocket 5, que vem dentro do OBS 28+), so neste PC (127.0.0.1). |
| `scripts/obs-estudio.py` | Monta o estudio do OBS para esta maquina (Ryzen 5 5600G sem placa dedicada, monitor 1440x900 a 60 Hz). Regra do Rafael: fluido acima de bonito. |
| `scripts/olhar-a12.py` | Olhos e mão no A12 com a TELA ESCURA (tela-apagada.py), pela depuração sem fio (14/11/2026). |
| `scripts/om-lugares.py` | Lugares no Organic Maps do A12: valida, importa (listas KML OCULTAS) e mede o custo (abertura a frio e memoria). |
| `scripts/omniroute-celular.ps1` | omniroute-celular.ps1 - ativa a RESERVA do OmniRoute do celular com as chaves de provedor que o Rafael copia (memoria/OMNIROUTE-CELULAR.md). |
| `scripts/omniroute-celular/omni-local.sh` | omni-local - cuida do OmniRoute LOCAL do celular (a reserva do comando ia; memoria/OMNIROUTE-CELULAR.md). |
| `scripts/organizar-armazenamento.py` | Organiza arquivos (fotos, downloads, midia) entre a memoria interna e o cartao PORTATIL |
| `scripts/padroes-segredo.ps1` | Padroes de segredo e de arquivo proibido varridos ANTES de enviar (sync-memoria.ps1) ou de integrar (nuvem-integrar.ps1) qualquer coisa. So ASCII. |
| `scripts/papel-rolante.py` | Papel de parede rolante no A12 (pedido do Rafael, 05/11/2026), como nos Samsung antigos. |
| `scripts/pc-baixa-latencia.ps1` | Ajustes do PC para o MENOR atraso de imagem e som ao projetar na TV (Miracast) ou no celular (Moonlight). |
| `scripts/pc-permissoes-aula.ps1` | Permissoes do Windows que a aula ao vivo (CMSP Web / Sala do Futuro, Meet, Teams) precisa: CAMERA e CAPTURA DE TELA. |
| `scripts/pc-rdp-senha.cmd` | Dois cliques: pede administrador e prepara a senha para a Area de Trabalho Remota. Veja pc-rdp-senha.ps1. |
| `scripts/pc-rdp-senha.ps1` | Prepara o Windows para aceitar a senha da conta Microsoft na Area de Trabalho Remota (RDP), sem usar a tela de Configuracoes que trava. |
| `scripts/pc-suspender.py` | Suspende o PC (S3) a pedido do celular: o botao "Suspender PC" do painel rapido do A12 chama pela ponte (acao |
| `scripts/persona.py` | Persona do Univo: uma fonte só para o celular e o PC (17/11/2026). |
| `scripts/ponte-pc.ps1` | PONTE-PC: liga, confere e desliga o servidor do PC (scripts\ponte-pc.py) que deixa o Qwen Code do celular, de qualquer lugar |
| `scripts/ponte-pc.py` | ponte-pc: servidor MCP + REST do PC para o Qwen Code do celular (so Python padrao, so 127.0.0.1; a Tailscale expoe so para a tailnet). |
| `scripts/privacidade.py` | Permissoes minimas por ADB, com registro para desfazer (pm revoke/grant e appops). So o que o Rafael nao usa ou nao precisa: |
| `scripts/proteger-bateria.cmd` | title Proteger a bateria do celular |
| `scripts/publicar.py` | Publica a parte publica do projeto no GitHub (repositorio RafaParise/android-embedded). |
| `scripts/qwen-agente-permitir.cmd` | title Qwen agente: permissao WRITE_SECURE_SETTINGS do Termux (NAO e mais necessaria) |
| `scripts/recuperar-arquivos.cmd` | Dois cliques: abre o PhotoRec (recuperador de arquivos, codigo aberto) como administrador. Guia: memoria\WEBCAM-E-RECUPERACAO.md |
| `scripts/rede-escola.ps1` | rede-escola.ps1 - leitura da PROPRIA conexao com o Wi-Fi da escola (25/11/2026, pedido do Rafael). |
| `scripts/reiniciar.py` | Reinicia o A12 e espera ele voltar: boot completo e usuario destravado (o Rafael digita o PIN/biometria). |
| `scripts/reinstalar-nexus.cmd` | title Reinstalar o GameSir Nexus |
| `scripts/reinstalar-nexus.ps1` | Reinstala o GameSir Nexus sem abrir a Microsoft Store: o winget baixa o pacote oficial do servidor da Microsoft. |
| `scripts/restaurar-a12.cmd` | title Restaurar o celular a partir da copia |
| `scripts/root/backup-root.py` | Backup e restauracao COM ROOT do Galaxy A12 (etapa 2 do memoria/ROOT-PLANO.md). Roda no PC, fala com o celular por |
| `scripts/root/gravar-a12.sh` | gravar-a12.sh - grava o firmware do A12 (SM-A125M, A125MUBS6CXJ1) no modo Download, pelo samloader-rs. |
| `scripts/root/modulo-a12/META-INF/com/google/android/update-binary` | Instalador padrao de modulo do Magisk (module_installer.sh, documentacao oficial do Magisk): carrega as funcoes |
| `scripts/root/modulo-a12/action.sh` | action.sh - botao "Acao" do modulo no app Magisk (v28+): so MOSTRA o estado (chaves, valores, pastas escondidas). |
| `scripts/root/modulo-a12/comum.sh` | comum.sh - funcoes do modulo a12-embeeded (lido por post-fs-data.sh, service.sh, uninstall.sh e action.sh). |
| `scripts/root/modulo-a12/customize.sh` | customize.sh - instalador do modulo a12-embeeded (o Magisk le dentro do proprio instalador: ui_print, abort, |
| `scripts/root/modulo-a12/post-fs-data.sh` | post-fs-data.sh - modulo a12-embeeded (Magisk). Roda cedo no boot, como root, e BLOQUEIA o boot: so coisa rapida aqui. |
| `scripts/root/modulo-a12/service.sh` | service.sh - modulo a12-embeeded (Magisk). O Magisk roda sem argumento no boot (late_start), como root. |
| `scripts/root/modulo-a12/uninstall.sh` | uninstall.sh - modulo a12-embeeded (Magisk). O Magisk roda ao remover o modulo (app Magisk > Modulos > Remover, |
| `scripts/root/montar-modulo.py` | Monta o modulo Magisk "a12-embeeded" (fonte em scripts/root/modulo-a12/) num .zip instalavel. Padrao = SIMULACAO. |
| `scripts/root/pos-root.py` | Roteiro conferido do dia seguinte ao root (memoria/ROOT-PLANO.md, secoes 5 e 6). Roda no PC; SO LE o celular. |
| `scripts/root/tema-retro/baixar-fonte.py` | Fonte pixel do tema retro (regra do Rafael, 01/12/2026): baixa, confere e monta o modulo Magisk a12-retro. |
| `scripts/root/tema-retro/modulo/customize.sh` | customize.sh - instalador do modulo a12-retro (Magisk: ui_print, abort, set_perm_recursive, $MODPATH, $API). |
| `scripts/root/tema-retro/modulo/post-fs-data.sh` | post-fs-data.sh - modulo a12-retro (Magisk). Roda cedo no boot, como root, ANTES de o Magisk montar os modulos |
| `scripts/root/tema-retro/modulo/service.sh` | service.sh - modulo a12-retro (Magisk). Roda depois, sem bloquear o boot: quando o boot termina, zera o contador |
| `scripts/root/tema-retro/modulo/uninstall.sh` | uninstall.sh - modulo a12-retro (Magisk). Roda ao remover o modulo (app Magisk > Modulos > Remover, no reinicio). |
| `scripts/root/tema-retro/pc-kde-retro.sh` | pc-kde-retro.sh - tema retro no PC Linux (KDE Plasma 6, Bazzite): fonte pixel + preto #000000 e azul do Univo #0078D4 |
| `scripts/rotina-a12.ps1` | Rotina do Galaxy A12: estado, ajustes do projeto, auditoria e metricas, num comando so. |
| `scripts/saude.py` | Saude do A12 AGORA, em uma tela: bateria, termica, memoria e pressao, o que mais pesa, espaco livre, mortes de apps, |
| `scripts/sd-adotar.py` | Formata o cartao SD como PORTATIL exFAT (APAGA O CARTAO). Sem --confirmo-apagar so faz as checagens. |
| `scripts/segunda-tela-instalar.cmd` | Quem roda e o Rafael, UMA vez: botao direito > Executar como administrador. |
| `scripts/segunda-tela.cmd` | Segunda tela entre o PC e o celular (menu). Cabo, Wi-Fi ou dados moveis (pela Tailscale). |
| `scripts/segunda-tela.py` | Segunda tela entre o PC e o A12 (pedido do Rafael, 05/11/2026), com cabo, Wi-Fi ou dados moveis. |
| `scripts/sonda-a12.py` | Sonda SOMENTE LEITURA do Galaxy A12 por ADB. |
| `scripts/status_sync.py` | Mensagens de status do Univo: espelha o catalogo e a logica da casa-mae no Hermes do PC (18/11/2026). |
| `scripts/suspender.py` | Suspende (pm suspend/unsuspend) apps que o Rafael usa de vez em quando, sem desativar: o app para |
| `scripts/sync-memoria.ps1` | Envia SO a memoria do projeto ao GitHub privado. |
| `scripts/teclado-pc.py` | Teclado e/ou mouse do PC no celular (scrcpy em modo HID, sem espelhar a tela). Mesmo efeito do atalho |
| `scripts/tela-apagada.cmd` | title Tela do celular |
| `scripts/tela-apagada.py` | Escurece a tela do A12 sem bloquear, com a depuracao ativa, com ou sem cabo. Camada preta + brilho temporario 0: nenhum ajuste salvo muda. |
| `scripts/tela-vigia.sh` | Roda no A12, como shell. Nao fica instalado: some ao reiniciar (depois disso, ligar de novo com o cabo: scripts/tela-apagada.py). |
| `scripts/termux-openpyxl-teste.py` | Confere, no Termux, se o openpyxl le e escreve .xlsx de verdade: cria uma planilha pequena, |
| `scripts/termux-pandoc-teste.sh` | Confere, no Termux, se o Pandoc converte Markdown -> .docx de verdade (nao so "nao deu erro"): |
| `scripts/termux-ssh-preflight.ps1` | Confere no PC, numa rodada so, o que falta para o SSH Termux->Tailscale (memoria\nuvem\termux-ssh-tailscale.md) |
| `scripts/termux-ssh-setup.sh` | Prepara o Termux para SSH ao PC pela Tailscale. Este script so prepara o SSH e NAO instala IA |
| `scripts/termux-verifica-conexao.sh` | Confere se o Termux tem internet de verdade (nao so Wi-Fi conectado sem saida): mesmo |
| `scripts/termux.ps1` | Fala com o Termux do A12 pelo cabo: abre a ponte do SSH (adb forward 8022 = SSH do Termux, so em 127.0.0.1) e |
| `scripts/teste-fumaca.py` | Teste de fumaca do Galaxy A12 pelo ADB. Abre os apps que importam (pula os desativados ou ausentes), confere o primeiro |
| `scripts/teste-gravacao.py` | Testa se uma gravacao no celular chega INTEIRA ao disco (a conferencia de md5 logo apos gravar NAO prova nada). |
| `scripts/teste-nuvem.ps1` | Teste do fluxo de duas pontas (A principal, B so da nuvem) com repositorios LOCAIS e temporarios: sem rede, sem GitHub, sem celular. |
| `scripts/testes-py.ps1` | Roda os testes Python (scripts\tests, pytest com ADB falso) no WSL (Ubuntu), como a nuvem roda no Linux dela. |
| `scripts/tv-sem-fio.ps1` | TV sem fio (Miracast, Win+K) com a melhor imagem e o menor atraso possiveis. Pedido do Rafael (05/11/2026). |
| `scripts/tv-sem-fio.py` | TV sem fio no LINUX (Miracast pelo Wi-Fi Direct): a TV Philco vira o 2o monitor do PC, como o Win+K do Windows. |
| `scripts/vpn-celular.py` | vpn-celular.py - VPN sempre ativa e SAIDA DE INTERNET PELO PC (Tailscale) no Galaxy A12. |
| `scripts/webcam-celular.cmd` | Dois cliques: celular como webcam do PC (scrcpy + camera virtual do OBS). Veja webcam-celular.py. |
| `scripts/webcam-celular.py` | Usa a camera do A12 como webcam do PC, com ou sem cabo: scrcpy (camera direta, sem app no celular) + camera virtual do OBS. |
| `scripts/webcam-frontal.cmd` | Dois cliques: webcam do celular com a camera FRONTAL, para aula online. Na chamada, escolha "OBS Virtual Camera". Veja webcam-celular.py. |

## Aulas Práticas

| Script | O que faz |
|---|---|
| `2º Ano/2º A/Redes/Registro da Aula (S19A3) TLS ARENA/TESTAR_TLS.bat` | servidor\python\python.exe tls_arena.py |
| `2º Ano/2º A/Redes/Registro da Aula (S19A3) TLS ARENA/tls_arena.py` | Pydroid run terminal |
| `2º Ano/2º A/Redes/Registro da Aula (S21A3) SDN ARENA/TESTAR_SDN.bat` | if not exist "servidor\python\python.exe" ( |
| `2º Ano/2º A/Redes/Registro da Aula (S21A3) SDN ARENA/sdn_arena.py` | Pydroid run terminal |
| `2º Ano/2º A/Redes/Registro da Aula (S22A3) LGPD formulário ARENA/TESTAR_LGPD.bat` | chcp 65001 >nul |
| `2º Ano/2º A/Redes/Registro da Aula (S22A3) LGPD formulário ARENA/lgpd_formulario_arena.py` | Pydroid run terminal |
| `2º Ano/2º A/Redes/Registro da Aula (S23A3) Teste de Carga ARENA/TESTAR_CARGA.bat` | if not exist "servidor\python\python.exe" ( |
| `2º Ano/2º A/Redes/Registro da Aula (S23A3) Teste de Carga ARENA/carga_arena.py` | Pydroid run terminal |
| `2º Ano/2º A/Redes/Registro da Aula (S24A3) TLS mútuo Univo-Sync/TESTAR_MTLS.bat` | chcp 65001 >nul |
| `2º Ano/2º A/Redes/Registro da Aula (S24A3) TLS mútuo Univo-Sync/mtls_univo.py` | Pydroid run terminal |
| `2º Ano/2º A/Redes/Registro da Aula (S25A1) Logs e métricas Univo-Sync/TESTAR_LOGS.bat` | chcp 65001 >nul |
| `2º Ano/2º A/Redes/Registro da Aula (S25A1) Logs e métricas Univo-Sync/logs_univo.py` | Pydroid run terminal |
| `2º Ano/2º A/Redes/Registro da Aula (S26A3) CloudFront ARENA/TESTAR_CLOUDFRONT.bat` | chcp 65001 >nul |
| `2º Ano/2º A/Redes/Registro da Aula (S26A3) CloudFront ARENA/cloudfront_arena.py` | Pydroid run terminal |
| `2º Ano/2º A/Ágeis/Registro da Aula (S21A3) DORA ARENA/TESTAR_DORA.bat` | if not exist "servidor\python\python.exe" ( |
| `2º Ano/2º A/Ágeis/Registro da Aula (S21A3) DORA ARENA/dora_arena.py` | Pydroid run terminal |
| `2º Ano/2º A/Ágeis/Registro da Aula (S22A3) Stack Terraform Univo-Sync/TESTAR_TERRAFORM.bat` | chcp 65001 >nul |
| `2º Ano/2º A/Ágeis/Registro da Aula (S22A3) Stack Terraform Univo-Sync/terraform_stack_univo.py` | Pydroid run terminal |
| `2º Ano/2º A/Ágeis/Registro da Aula (S23A2) Dockerfile ARENA/TESTAR_DOCKERFILE.bat` | if not exist "servidor\python\python.exe" ( |
| `2º Ano/2º A/Ágeis/Registro da Aula (S23A2) Dockerfile ARENA/dockerfile_arena.py` | Pydroid run terminal |
| `2º Ano/2º A/Ágeis/Registro da Aula (S24A2) Kubernetes Univo-Sync/TESTAR_KUBERNETES.bat` | chcp 65001 >nul |
| `2º Ano/2º A/Ágeis/Registro da Aula (S24A2) Kubernetes Univo-Sync/k8s_univo.py` | Pydroid run terminal |
| `2º Ano/2º A/Ágeis/Registro da Aula (S25A3) Error budget Univo-Sync/CALCULAR_BUDGET.bat` | chcp 65001 >nul |
| `2º Ano/2º A/Ágeis/Registro da Aula (S25A3) Error budget Univo-Sync/error_budget_univo.py` | Pydroid run terminal |
| `2º Ano/2º A/Ágeis/Registro da Aula (S26A3) ZAP e Checkov Univo-Sync/TESTAR_DEVSECOPS.bat` | chcp 65001 >nul |
| `2º Ano/2º A/Ágeis/Registro da Aula (S26A3) ZAP e Checkov Univo-Sync/devsecops_univo.py` | Pydroid run terminal |
| `2º Ano/2º C/Carreira/Registro da Aula (S19A3) Cliente e empatia/TESTAR_CLIENTE.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Carreira/Registro da Aula (S19A3) Cliente e empatia/empatia_lia.py` | Pydroid run terminal |
| `2º Ano/2º C/Carreira/Registro da Aula (S20A3) Pós-venda e NPS/TESTAR_POSVENDA.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Carreira/Registro da Aula (S20A3) Pós-venda e NPS/posvenda_lia.py` | Pydroid run terminal |
| `2º Ano/2º C/Carreira/Registro da Aula (S21A3) Metas financeiras/TESTAR_METAS.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Carreira/Registro da Aula (S21A3) Metas financeiras/metas_lia.py` | Pydroid run terminal |
| `2º Ano/2º C/Carreira/Registro da Aula (S22A3) Dívidas e juros/TESTAR_DIVIDAS.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Carreira/Registro da Aula (S22A3) Dívidas e juros/dividas_lia.py` | Pydroid run terminal |
| `2º Ano/2º C/Carreira/Registro da Aula (S23A3) Oficina de PDI/TESTAR_PDI.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Carreira/Registro da Aula (S23A3) Oficina de PDI/pdi_lia.py` | Pydroid run terminal |
| `2º Ano/2º C/Carreira/Registro da Aula (S24A3) Apresentações do PDI/TESTAR_APRESENTACAO.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Carreira/Registro da Aula (S24A3) Apresentações do PDI/apresentacao_pdi.py` | Pydroid run terminal |
| `2º Ano/2º C/Lógica/Registro da Aula (S21A4) Campeonato ARENA/GABARITO_campeonato_arena.py` | Pydroid run terminal |
| `2º Ano/2º C/Lógica/Registro da Aula (S21A4) Campeonato ARENA/TESTAR_CAMPEONATO.bat` | if not exist "servidor\python\python.exe" ( |
| `2º Ano/2º C/Lógica/Registro da Aula (S21A4) Campeonato ARENA/campeonato_arena.py` | Pydroid run terminal |
| `2º Ano/2º C/Lógica/Registro da Aula (S22A4) Listagem da papelaria/TESTAR_LISTAGEM.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Lógica/Registro da Aula (S22A4) Listagem da papelaria/listagem_papelaria.py` | Pydroid run terminal |
| `2º Ano/2º C/Lógica/Registro da Aula (S23A4) Ranking de desempenho ARENA/TESTAR_RANKING.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Lógica/Registro da Aula (S23A4) Ranking de desempenho ARENA/ranking_arena.py` | Pydroid run terminal |
| `2º Ano/2º C/Lógica/Registro da Aula (S24A4) Quiz temático ARENA/JOGAR_QUIZ.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Lógica/Registro da Aula (S24A4) Quiz temático ARENA/quiz_arena.py` | Pydroid run terminal |
| `2º Ano/2º C/Lógica/Registro da Aula (S25A4) Vendas da papelaria ARENA/TESTAR_PARTIDAS.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Lógica/Registro da Aula (S25A4) Vendas da papelaria ARENA/partidas_arena.py` | Pydroid run terminal |
| `2º Ano/2º C/Lógica/Registro da Aula (S26A3) Refatoração da papelaria/TESTAR_REFATORACAO.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Lógica/Registro da Aula (S26A3) Refatoração da papelaria/refatoracao_papelaria.py` | Pydroid run terminal |
| `2º Ano/2º C/Redes/Registro da Aula (S19A3) TLS ARENA/TESTAR_TLS.bat` | servidor\python\python.exe tls_arena.py |
| `2º Ano/2º C/Redes/Registro da Aula (S19A3) TLS ARENA/tls_arena.py` | Pydroid run terminal |
| `2º Ano/2º C/Redes/Registro da Aula (S21A3) SDN ARENA/TESTAR_SDN.bat` | if not exist "servidor\python\python.exe" ( |
| `2º Ano/2º C/Redes/Registro da Aula (S21A3) SDN ARENA/sdn_arena.py` | Pydroid run terminal |
| `2º Ano/2º C/Redes/Registro da Aula (S22A3) LGPD formulário ARENA/TESTAR_LGPD.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Redes/Registro da Aula (S22A3) LGPD formulário ARENA/lgpd_formulario_arena.py` | Pydroid run terminal |
| `2º Ano/2º C/Redes/Registro da Aula (S23A3) Teste de Carga ARENA/TESTAR_CARGA.bat` | if not exist "servidor\python\python.exe" ( |
| `2º Ano/2º C/Redes/Registro da Aula (S23A3) Teste de Carga ARENA/carga_arena.py` | Pydroid run terminal |
| `2º Ano/2º C/Redes/Registro da Aula (S24A3) TLS mútuo Univo-Sync/TESTAR_MTLS.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Redes/Registro da Aula (S24A3) TLS mútuo Univo-Sync/mtls_univo.py` | Pydroid run terminal |
| `2º Ano/2º C/Redes/Registro da Aula (S25A1) Logs e métricas Univo-Sync/TESTAR_LOGS.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Redes/Registro da Aula (S25A1) Logs e métricas Univo-Sync/logs_univo.py` | Pydroid run terminal |
| `2º Ano/2º C/Redes/Registro da Aula (S26A3) CloudFront ARENA/TESTAR_CLOUDFRONT.bat` | chcp 65001 >nul |
| `2º Ano/2º C/Redes/Registro da Aula (S26A3) CloudFront ARENA/cloudfront_arena.py` | Pydroid run terminal |
| `3º Ano/Back-End/Registro da Aula (S22A3) Nuvem ARENA/TESTAR_NUVEM.bat` | if not exist "servidor\python\python.exe" ( |
| `3º Ano/Back-End/Registro da Aula (S22A3) Nuvem ARENA/nuvem_arena.py` | Pydroid run terminal |
| `3º Ano/Back-End/Registro da Aula (S23A1) Express.js Univo-Sync/TESTAR_API.bat` | chcp 65001 >nul |
| `3º Ano/Back-End/Registro da Aula (S23A1) Express.js Univo-Sync/express_univo.py` | Pydroid run terminal |
| `3º Ano/Back-End/Registro da Aula (S24A1) Servidor seguro Univo-Sync/TESTAR_SERVIDOR.bat` | chcp 65001 >nul |
| `3º Ano/Back-End/Registro da Aula (S24A1) Servidor seguro Univo-Sync/servidor_seguro_univo.py` | Pydroid run terminal |
| `3º Ano/Back-End/Registro da Aula (S25A1) OAuth Univo-Sync/TESTAR_OAUTH.bat` | chcp 65001 >nul |
| `3º Ano/Back-End/Registro da Aula (S25A1) OAuth Univo-Sync/oauth_univo.py` | Pydroid run terminal |
| `3º Ano/Back-End/Registro da Aula (S26A1) Patches Univo-Sync/TESTAR_PATCHES.bat` | chcp 65001 >nul |
| `3º Ano/Back-End/Registro da Aula (S26A1) Patches Univo-Sync/patches_univo.py` | Pydroid run terminal |
| `3º Ano/Back-End/Registro da Aula (S27A2) Flask ARENA/TESTAR_FLASK.bat` | chcp 65001 >nul |
| `3º Ano/Back-End/Registro da Aula (S27A2) Flask ARENA/flask_arena.py` | Pydroid run terminal |
| `3º Ano/Back-End/Registro da Aula (S28A1) Testes de integração ARENA/TESTAR_INTEGRACAO.bat` | chcp 65001 >nul |
| `3º Ano/Back-End/Registro da Aula (S28A1) Testes de integração ARENA/integracao_arena.py` | Pydroid run terminal |
| `3º Ano/Banco de Dados/Registro da Aula (S22A2) SQL e NoSQL ARENA/TESTAR_SQL_NOSQL.bat` | if not exist "servidor\python\python.exe" ( |
| `3º Ano/Banco de Dados/Registro da Aula (S22A2) SQL e NoSQL ARENA/sql_nosql_arena.py` | Pydroid run terminal |
| `3º Ano/Banco de Dados/Registro da Aula (S23A3) Redis ARENA/TESTAR_REDIS.bat` | chcp 65001 >nul |
| `3º Ano/Banco de Dados/Registro da Aula (S23A3) Redis ARENA/redis_arena.py` | Pydroid run terminal |
| `3º Ano/Banco de Dados/Registro da Aula (S24A2) Agregação MongoDB ARENA/TESTAR_AGREGACAO.bat` | chcp 65001 >nul |
| `3º Ano/Banco de Dados/Registro da Aula (S24A2) Agregação MongoDB ARENA/agregacao_techshop.py` | Pydroid run terminal |
| `3º Ano/Banco de Dados/Registro da Aula (S25A2) Sharding MongoDB ARENA/TESTAR_SHARDING.bat` | chcp 65001 >nul |
| `3º Ano/Banco de Dados/Registro da Aula (S25A2) Sharding MongoDB ARENA/sharding_shopwide.py` | Pydroid run terminal |
| `3º Ano/Banco de Dados/Registro da Aula (S26A2) Backup MongoDB ARENA/TESTAR_BACKUP.bat` | chcp 65001 >nul |
| `3º Ano/Banco de Dados/Registro da Aula (S26A2) Backup MongoDB ARENA/backup_mongo_arena.py` | Pydroid run terminal |
| `3º Ano/Banco de Dados/Registro da Aula (S27A2) Otimização MongoDB ARENA/TESTAR_OTIMIZACAO.bat` | chcp 65001 >nul |
| `3º Ano/Banco de Dados/Registro da Aula (S27A2) Otimização MongoDB ARENA/otimizacao_mongo_arena.py` | Pydroid run terminal |
| `3º Ano/Banco de Dados/Registro da Aula (S28A1) Aplicações MongoDB ARENA/TESTAR_APLICACOES.bat` | chcp 65001 >nul |
| `3º Ano/Banco de Dados/Registro da Aula (S28A1) Aplicações MongoDB ARENA/aplicacoes_mongo_arena.py` | Pydroid run terminal |
| `3º Ano/Front-End/Registro da Aula (S22A3) Login OAuth JWT ARENA/TESTAR_LOGIN.bat` | chcp 65001 >nul |
| `3º Ano/Front-End/Registro da Aula (S22A3) Login OAuth JWT ARENA/login_jwt_arena.py` | Pydroid run terminal |
| `3º Ano/Front-End/Registro da Aula (S23A1) Pipeline CI-CD ARENA/TESTAR_PIPELINE.bat` | chcp 65001 >nul |
| `3º Ano/Front-End/Registro da Aula (S23A1) Pipeline CI-CD ARENA/pipeline_arena.py` | Pydroid run terminal |
| `3º Ano/Front-End/Registro da Aula (S24A3) Animações e transições ARENA/VER_ANIMACOES.bat` | chcp 65001 >nul |
| `3º Ano/Front-End/Registro da Aula (S24A3) Animações e transições ARENA/animacoes_arena.py` | Pydroid run terminal |
| `3º Ano/Front-End/Registro da Aula (S25A3) Lighthouse ARENA/TESTAR_LIGHTHOUSE.bat` | chcp 65001 >nul |
| `3º Ano/Front-End/Registro da Aula (S25A3) Lighthouse ARENA/lighthouse_arena.py` | Pydroid run terminal |
| `3º Ano/Front-End/Registro da Aula (S26A3) ESLint e Prettier ARENA/TESTAR_ESLINT.bat` | chcp 65001 >nul |
| `3º Ano/Front-End/Registro da Aula (S26A3) ESLint e Prettier ARENA/eslint_prettier_arena.py` | Pydroid run terminal |
| `3º Ano/Front-End/Registro da Aula (S27A3) CI-CD e Firebase ARENA/TESTAR_CICD.bat` | chcp 65001 >nul |
| `3º Ano/Front-End/Registro da Aula (S27A3) CI-CD e Firebase ARENA/cicd_firebase_arena.py` | Pydroid run terminal |
| `3º Ano/Front-End/Registro da Aula (S28A1) Testes E2E ARENA/TESTAR_E2E.bat` | chcp 65001 >nul |
| `3º Ano/Front-End/Registro da Aula (S28A1) Testes E2E ARENA/e2e_cadastro_arena.py` | Pydroid run terminal |
| `SALVAR-NO-GITHUB.bat` | chcp 65001 >nul |
| `SALVAR-NO-GITHUB.sh` | Salva as aulas práticas no GitHub (repositório PRIVADO RafaParise/aulas-praticas): a versão Linux do |
| `ferramentas/aulas/adaptado_ageis_s22a3_terraform.py` | Registro da aula ADAPTADO de ageis_s22a3_terraform (três versões A/B/C saem deste mesmo dicionário). Escrito pelo |
| `ferramentas/aulas/adaptado_ageis_s24a2_kubernetes.py` | Registro da aula ADAPTADO de ageis_s24a2_kubernetes (estudantes com diagnóstico). Rascunho das IAs gratuitas, revisado pelo Claude |
| `ferramentas/aulas/adaptado_ageis_s25a3_error_budget.py` | Registro da aula ADAPTADO de ageis_s25a3_error_budget (estudantes com diagnóstico). Rascunho das IAs gratuitas, revisado pelo Claude |
| `ferramentas/aulas/adaptado_ageis_s26a3_zap_checkov.py` | Registro da aula ADAPTADO de ageis_s26a3_zap_checkov (três versões A/B/C saem deste mesmo dicionário). Escrito pelo |
| `ferramentas/aulas/adaptado_back_s23a1_express.py` | Registro da aula ADAPTADO de back_s23a1_express (estudantes com diagnóstico). Escrito pelo Claude em 18/11/2026. |
| `ferramentas/aulas/adaptado_back_s24a1_servidor_seguro.py` | Registro da aula ADAPTADO de back_s24a1_servidor_seguro (estudantes com diagnóstico). Rascunho das IAs gratuitas, revisado pelo Claude |
| `ferramentas/aulas/adaptado_back_s25a1_oauth.py` | Registro da aula ADAPTADO de back_s25a1_oauth (estudantes com diagnóstico). Rascunho das IAs gratuitas, revisado pelo Claude |
| `ferramentas/aulas/adaptado_back_s26a1_patches.py` | Registro da aula ADAPTADO de back_s26a1_patches (três versões A/B/C saem deste mesmo dicionário). Escrito pelo |
| `ferramentas/aulas/adaptado_bd_s23a3_redis.py` | Registro da aula ADAPTADO de bd_s23a3_redis (estudantes com diagnóstico). Escrito pelo Claude em 18/11/2026. |
| `ferramentas/aulas/adaptado_bd_s24a2_agregacao.py` | Registro da aula ADAPTADO de bd_s24a2_agregacao (estudantes com diagnóstico). Rascunho das IAs gratuitas, revisado pelo Claude |
| `ferramentas/aulas/adaptado_bd_s25a2_sharding.py` | Registro da aula ADAPTADO de bd_s25a2_sharding (estudantes com diagnóstico). Rascunho das IAs gratuitas, revisado pelo Claude |
| `ferramentas/aulas/adaptado_bd_s26a2_backup.py` | Registro da aula ADAPTADO de bd_s26a2_backup (três versões A/B/C saem deste mesmo dicionário). Escrito pelo Claude |
| `ferramentas/aulas/adaptado_ccm_s19a3_cliente.py` | Registro da aula ADAPTADO de ccm_s19a3_cliente (estudantes com diagnóstico). Escrito pelo Claude em 19/11/2026 |
| `ferramentas/aulas/adaptado_ccm_s20a3_posvenda.py` | Registro da aula ADAPTADO de ccm_s20a3_posvenda (estudantes com diagnóstico). Escrito pelo Claude em 19/11/2026 |
| `ferramentas/aulas/adaptado_ccm_s21a3_metas.py` | Registro da aula ADAPTADO de ccm_s21a3_metas (estudantes com diagnóstico). Escrito pelo Claude em 19/11/2026 |
| `ferramentas/aulas/adaptado_ccm_s22a3_dividas.py` | Registro da aula ADAPTADO de ccm_s22a3_dividas (estudantes com diagnóstico). Escrito pelo Claude em 19/11/2026 |
| `ferramentas/aulas/adaptado_ccm_s23a3_pdi.py` | Registro da aula ADAPTADO de ccm_s23a3_pdi (estudantes com diagnóstico). Escrito pelo Claude em 19/11/2026 |
| `ferramentas/aulas/adaptado_ccm_s24a3_apresentacoes.py` | Registro da aula ADAPTADO de ccm_s24a3_apresentacoes (estudantes com diagnóstico). Escrito pelo Claude em |
| `ferramentas/aulas/adaptado_front_s22a3_oauth_jwt.py` | Registro da aula ADAPTADO de front_s22a3_oauth_jwt (três versões A/B/C saem deste mesmo dicionário). Escrito pelo |
| `ferramentas/aulas/adaptado_front_s23a1_cicd.py` | Registro da aula ADAPTADO de front_s23a1_cicd (estudantes com diagnóstico). Escrito pelo Claude em 18/11/2026. |
| `ferramentas/aulas/adaptado_front_s24a3_animacoes.py` | Registro da aula ADAPTADO de front_s24a3_animacoes (estudantes com diagnóstico). Rascunho das IAs gratuitas, revisado pelo Claude |
| `ferramentas/aulas/adaptado_front_s25a3_lighthouse.py` | Registro da aula ADAPTADO de front_s25a3_lighthouse (estudantes com diagnóstico). Rascunho das IAs gratuitas, revisado pelo Claude |
| `ferramentas/aulas/adaptado_front_s26a3_eslint_prettier.py` | Registro da aula ADAPTADO de front_s26a3_eslint_prettier (três versões A/B/C saem deste mesmo dicionário). Escrito |
| `ferramentas/aulas/adaptado_logica_s22a4_listagem.py` | Registro da aula ADAPTADO de logica_s22a4_listagem (três versões A/B/C saem deste mesmo dicionário). Escrito pelo |
| `ferramentas/aulas/adaptado_logica_s23a4_ranking.py` | Registro da aula ADAPTADO de logica_s23a4_ranking (estudantes com diagnóstico). Escrito pelo Claude em 18/11/2026. |
| `ferramentas/aulas/adaptado_logica_s24a4_quiz.py` | Registro da aula ADAPTADO de logica_s24a4_quiz (estudantes com diagnóstico). Rascunho das IAs gratuitas, revisado pelo Claude |
| `ferramentas/aulas/adaptado_logica_s25a4_vendas.py` | Registro da aula ADAPTADO de logica_s25a4_vendas (estudantes com diagnóstico). Rascunho das IAs gratuitas, revisado pelo Claude |
| `ferramentas/aulas/adaptado_logica_s26a3_refatoracao.py` | Registro da aula ADAPTADO de logica_s26a3_refatoracao (três versões A/B/C saem deste mesmo dicionário). Escrito |
| `ferramentas/aulas/adaptado_redes_s22a3_lgpd.py` | Registro da aula ADAPTADO de redes_s22a3_lgpd (três versões A/B/C saem deste mesmo dicionário). Escrito pelo |
| `ferramentas/aulas/adaptado_redes_s24a3_mtls.py` | Registro da aula ADAPTADO de redes_s24a3_mtls (estudantes com diagnóstico). Escrito pelo Claude a partir do |
| `ferramentas/aulas/adaptado_redes_s25a1_logs.py` | Registro da aula ADAPTADO de redes_s25a1_logs (estudantes com diagnóstico). Escrito pelo Claude a partir do |
| `ferramentas/aulas/adaptado_redes_s26a3_cloudfront.py` | Registro da aula ADAPTADO de redes_s26a3_cloudfront (três versões A/B/C saem deste mesmo dicionário). Escrito pelo |
| `ferramentas/aulas/agregacao_techshop.py` | Pydroid run terminal |
| `ferramentas/aulas/animacoes_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/aplicacoes_mongo_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/apresentacao_pdi.py` | Pydroid run terminal |
| `ferramentas/aulas/aula_ageis_s22a3_terraform.py` | Ágeis S22A3: Laboratório — Stack 2-tier completa com módulos Terraform (rede, banco, compute, ALB), com a bancada |
| `ferramentas/aulas/aula_ageis_s24a2_kubernetes.py` | Ágeis S24A2: Deployment, Service e ConfigMap (Kubernetes Essentials), com a bancada Univo-Sync. |
| `ferramentas/aulas/aula_ageis_s25a3_error_budget.py` | Ágeis S25A3: Error Budget Policy, com a API de sincronização da bancada Univo-Sync. |
| `ferramentas/aulas/aula_ageis_s26a3_zap_checkov.py` | Ágeis S26A3: DAST + IaC Scanning (OWASP ZAP na aplicação em execução e Checkov no Terraform) no pipeline de CI/CD, |
| `ferramentas/aulas/aula_back_s23a1_express.py` | Back-End S23A1: Desenvolvimento com Express.js (rotas, middlewares e gestão de erros), com a API do Univo-Sync. |
| `ferramentas/aulas/aula_back_s24a1_servidor_seguro.py` | Back-End S24A1: Configurando servidores seguros (HTTPS, firewall e hardening), com a bancada Univo-Sync. |
| `ferramentas/aulas/aula_back_s25a1_oauth.py` | Back-End S25A1: Implementação de OAuth (Authorization Code Flow + PKCE), com a bancada Univo-Sync. |
| `ferramentas/aulas/aula_back_s26a1_patches.py` | Back-End S26A1: Atualizações e patches de segurança (identificar, aplicar na homologação, validar), com a bancada |
| `ferramentas/aulas/aula_back_s27a2_flask.py` | Back-End S27A2: Desenvolvimento com Flask (rotas, middleware e testes de unidade), com a API de fichas do ARENA. |
| `ferramentas/aulas/aula_back_s28a1_integracao.py` | Back-End S28A1: Testes de integração com APIs (ferramentas, cenários e análise), com a loja de fichas do ARENA e |
| `ferramentas/aulas/aula_bd_s23a3_redis.py` | Banco de Dados S23A3: Introdução ao Redis (banco em memória), com o contador de partidas do ARENA. |
| `ferramentas/aulas/aula_bd_s24a2_agregacao.py` | BD S24A2: Consultas avançadas no MongoDB (índice e Aggregation Framework), com o ARENA e a ponte para o Redis. |
| `ferramentas/aulas/aula_bd_s25a2_sharding.py` | BD S25A2: Sharding no MongoDB (e replicação), com o ARENA. |
| `ferramentas/aulas/aula_bd_s26a2_backup.py` | Banco de Dados S26A2: Backup e recuperação no MongoDB (mongodump, mongorestore, falha simulada, integridade e |
| `ferramentas/aulas/aula_bd_s27a2_otimizacao.py` | Banco de Dados S27A2: Otimização de consultas no MongoDB (profiler, explain(), índices e pipeline de agregação), |
| `ferramentas/aulas/aula_bd_s28a1_aplicacoes.py` | Banco de Dados S28A1: Aplicações do MongoDB (casos de uso: perfis flexíveis na web e logs de big data), com o |
| `ferramentas/aulas/aula_ccm_s19a3_cliente.py` | CCM S19A3: O Cliente (Interno e Externo), com o Mapa da Empatia de um cliente fictício da loja da Lia. |
| `ferramentas/aulas/aula_ccm_s20a3_posvenda.py` | CCM S20A3: Excelência no Atendimento e Pós-Venda (NPS e PDCA na loja da Lia, personagem fictícia). |
| `ferramentas/aulas/aula_ccm_s21a3_metas.py` | CCM S21A3: Metas Financeiras (salário líquido, desejo x necessidade e metas da Lia, personagem fictícia). |
| `ferramentas/aulas/aula_ccm_s22a3_dividas.py` | CCM S22A3: Prevenção de Dívidas e Juros (o primeiro salário da Lia, personagem fictícia). |
| `ferramentas/aulas/aula_ccm_s23a3_pdi.py` | CCM S23A3: Oficina de PDI (Mão na Massa), com o PDI da Lia (personagem fictícia) como modelo. |
| `ferramentas/aulas/aula_ccm_s24a3_apresentacoes.py` | CCM S24A3: Apresentações Finais e Fechamento (o PDI em 3 minutos, com a rubrica dos colegas). |
| `ferramentas/aulas/aula_front_s22a3_oauth_jwt.py` | Front-End S22A3: Autenticação com OAuth e JWT (análise do login com Google e melhoria de erros/carregamento), com |
| `ferramentas/aulas/aula_front_s23a1_cicd.py` | Front-End S23A1: Configuração de pipelines CI/CD (GitHub Actions), com o site do ARENA. |
| `ferramentas/aulas/aula_front_s24a3_animacoes.py` | Front-End S24A3: Animações e transições com CSS e JavaScript (+ SASS), com o menu do ARENA. |
| `ferramentas/aulas/aula_front_s25a3_lighthouse.py` | Front-End S25A3: Análise de performance com Lighthouse (e lazy loading), com a vitrine do ARENA. |
| `ferramentas/aulas/aula_front_s26a3_eslint_prettier.py` | Front-End S26A3: Configuração de ESLint e Prettier (padronização de código), com o painel web do ARENA. |
| `ferramentas/aulas/aula_front_s27a3_cicd_firebase.py` | Front-End S27A3: Configuração de CI/CD com GitHub Actions (com Firebase para autenticação e banco), com o site do |
| `ferramentas/aulas/aula_front_s28a1_e2e.py` | Front-End S28A1: Implementação de testes end-to-end (Cypress) no cadastro de jogadores do ARENA. Escrito pelo |
| `ferramentas/aulas/aula_logica_s22a4_listagem.py` | Lógica S22A4: Ampliando o cadastro com listagem (Papelaria Ponto Certo): opção 3, apresentação, lista vazia, |
| `ferramentas/aulas/aula_logica_s23a4_ranking.py` | Lógica S23A4: Ampliando com ranking (Papelaria Ponto Certo), com o modelo dos jogos do ARENA. |
| `ferramentas/aulas/aula_logica_s24a4_quiz.py` | Lógica S24A4: Ampliando com o quiz temático (ciências), com um modelo do ARENA em outro tema. |
| `ferramentas/aulas/aula_logica_s25a4_vendas.py` | Lógica S25A4: Completando as opções do sistema (Papelaria Ponto Certo), com o modelo das partidas do ARENA. |
| `ferramentas/aulas/aula_logica_s26a3_refatoracao.py` | Lógica S26A3: Deixando o projeto mais claro (refatoração da Papelaria Ponto Certo com formatar_produto, |
| `ferramentas/aulas/aula_redes_s22a3_lgpd.py` | Redes S22A3: Aplicando direitos do titular — consentimento e aviso de privacidade (LGPD), com o formulário de |
| `ferramentas/aulas/aula_redes_s24a3_mtls.py` | Redes S24A3: Laboratório de TLS mútuo (mTLS) em Nginx, com a bancada Univo-Sync. |
| `ferramentas/aulas/aula_redes_s25a1_logs.py` | Redes S25A1: Fundamentos de logs e métricas de aplicação, com a telemetria da bancada Univo-Sync. |
| `ferramentas/aulas/aula_redes_s26a3_cloudfront.py` | Redes S26A3: Hands-on CloudFront (origens, comportamentos de cache, publicação de site estático, TTFB, cache-hit |
| `ferramentas/aulas/backup_mongo_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/cicd_firebase_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/cloudfront_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/devsecops_univo.py` | Pydroid run terminal |
| `ferramentas/aulas/dividas_lia.py` | Pydroid run terminal |
| `ferramentas/aulas/e2e_cadastro_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/empatia_lia.py` | Pydroid run terminal |
| `ferramentas/aulas/error_budget_univo.py` | Pydroid run terminal |
| `ferramentas/aulas/eslint_prettier_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/express_univo.py` | Pydroid run terminal |
| `ferramentas/aulas/flask_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/integracao_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/k8s_univo.py` | Pydroid run terminal |
| `ferramentas/aulas/lgpd_formulario_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/lighthouse_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/listagem_papelaria.py` | Pydroid run terminal |
| `ferramentas/aulas/login_jwt_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/logs_univo.py` | Pydroid run terminal |
| `ferramentas/aulas/metas_lia.py` | Pydroid run terminal |
| `ferramentas/aulas/mtls_univo.py` | Pydroid run terminal |
| `ferramentas/aulas/oauth_univo.py` | Pydroid run terminal |
| `ferramentas/aulas/otimizacao_mongo_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/partidas_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/patches_univo.py` | Pydroid run terminal |
| `ferramentas/aulas/pdi_lia.py` | Pydroid run terminal |
| `ferramentas/aulas/pipeline_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/posvenda_lia.py` | Pydroid run terminal |
| `ferramentas/aulas/quiz_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/ranking_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/redis_arena.py` | Pydroid run terminal |
| `ferramentas/aulas/refatoracao_papelaria.py` | Pydroid run terminal |
| `ferramentas/aulas/servidor_seguro_univo.py` | Pydroid run terminal |
| `ferramentas/aulas/sharding_shopwide.py` | Pydroid run terminal |
| `ferramentas/aulas/terraform_stack_univo.py` | Pydroid run terminal |
| `ferramentas/cdp_eval.ps1` | Roda um script (função JS que recebe params) na aba do Edge do Ordoc cujo endereço contém -Aba e grava o |
| `ferramentas/conferir_celular.py` | Confere se o script de cada aula roda IGUAL no PC e no celular (Android, num app de Python como o Pydroid 3 ou o |
| `ferramentas/conferir_documentacao.py` | Confere a documentação do professor numa pasta (a pasta compartilhada da escola, sincronizada ou baixada, ou |
| `ferramentas/conferir_registros.py` | Confere se cada Registro da Aula diz ao aluno o que fazer e responder, como a plataforma EP pede. |
| `ferramentas/docx_aula.py` | Peças para montar os documentos das aulas práticas (python-docx). |
| `ferramentas/enviar_escola.py` | Sobe o pacote _envio-escola/ (gerar_plano_semanal.py) para a pasta da escola no OneDrive, UM arquivo por vez, com |
| `ferramentas/escopo.py` | Lê as planilhas oficiais da SEDUC-SP (escopo-sequência e afins) sem instalar nada. |
| `ferramentas/gerar_aulas.py` | Gerador das aulas práticas, versão 2 (15/11/2026). |
| `ferramentas/gerar_pei_modelo.py` | Gera o MODELO do PEI (Plano Educacional Individualizado) de cada turma e disciplina do professor, já com as |
| `ferramentas/gerar_plano_semanal.py` | Plano de Aula SEMANAL de cada componente e semana do bimestre, com o texto OFICIAL da planilha de escopo-sequência |
| `ferramentas/ler_oficial.py` | Texto do material oficial de uma aula (para conferir e escrever a aula prática). |
| `ferramentas/montar_nuvem.py` | Monta a cópia para a NUVEM de cada escola, organizada para quem não é da área (pedido do Rafael, 25/11/2026: "todo o |
| `ferramentas/nuvem_compartilhados.js` | OneDrive da SEDUC (aba seducsp-my.sharepoint.com): os itens "Compartilhados comigo" pela API do próprio OneDrive |
| `ferramentas/nuvem_enviar.js` | Envia UM arquivo para uma pasta do OneDrive/Teams da SEDUC pela API REST do SharePoint (a mesma da página web), |
| `ferramentas/nuvem_pasta.js` | Lista uma pasta do OneDrive/Teams da SEDUC (aba seducsp-my.sharepoint.com), com as subpastas, pela API do próprio |
| `ferramentas/pacote_semana.ps1` | Pacote de UMA aula da plataforma EP (material + roteiro/apoio + Registro + Pause e Responda) para a pasta da aula. |
| `ferramentas/telas.py` | As "prints" da tela: a saída REAL do script, logo abaixo do passo do Registro que manda rodar ou digitar. |
| `ferramentas/v1/adaptado_ageis_s21a3_dora.py` | Registro da aula ADAPTADO de ageis_s21a3_dora (aula antiga). Rascunho das IAs gratuitas revisado |
| `ferramentas/v1/adaptado_ageis_s23a2_dockerfile.py` | Registro da aula ADAPTADO de ageis_s23a2_dockerfile (aula antiga). Rascunho das IAs gratuitas revisado |
| `ferramentas/v1/adaptado_back_s22a3_nuvem.py` | Registro da aula ADAPTADO de back_s22a3_nuvem (aula antiga). Rascunho das IAs gratuitas revisado |
| `ferramentas/v1/adaptado_bd_s22a2_sql_nosql.py` | Registro da aula ADAPTADO de bd_s22a2_sql_nosql (aula antiga). Rascunho das IAs gratuitas revisado |
| `ferramentas/v1/adaptado_logica_s21a4_campeonato.py` | Registro da aula ADAPTADO de logica_s21a4_campeonato (aula antiga). Rascunho das IAs gratuitas revisado |
| `ferramentas/v1/adaptado_redes_s19a3_tls.py` | Registro da aula ADAPTADO de redes_s19a3_tls (aula antiga). Rascunho das IAs gratuitas revisado |
| `ferramentas/v1/adaptado_redes_s21a3_sdn.py` | Registro da aula ADAPTADO de redes_s21a3_sdn (aula antiga). Rascunho das IAs gratuitas revisado |
| `ferramentas/v1/adaptado_redes_s23a3_carga.py` | Registro da aula ADAPTADO de redes_s23a3_carga (aula antiga). Rascunho das IAs gratuitas revisado |
| `ferramentas/v1/anexo_codigo_v1.py` | Põe o CÓDIGO COMPLETO e a SAÍDA REAL de cada programa no Registro do aluno (e nos ADAPTADOS A/B/C) das aulas |
| `ferramentas/v1/aula_ageis_dora.py` | Conteúdo da aula de Processos e Metodologias Ágeis S21A3: Métricas DevOps (DORA) com o ARENA. |
| `ferramentas/v1/aula_backend_nuvem.py` | Conteúdo da aula de Back-End S22A3: configuração de serviços na nuvem com o ARENA. |
| `ferramentas/v1/aula_bd_sql_nosql.py` | Conteúdo da aula de Banco de Dados S22A2: comparação entre SQL e NoSQL com o ARENA e o TechMarket. |
| `ferramentas/v1/aula_logica_campeonato.py` | Conteúdo da aula de Lógica S21A4: ampliando o sistema com validação e consulta (campeonato do ARENA). |
| `ferramentas/v1/aula_redes_sdn.py` | Conteúdo da aula de Redes S21A3: Laboratório Mininet (SDN) com o ARENA. |
| `ferramentas/v1/completar_registros_v1.py` | Deixa os Registros das aulas antigas (S19 a S23, feitos antes do gerador v2) autoexplicativos, como os novos. |
| `ferramentas/v1/gerar_adaptados_v1.py` | Registro da aula ADAPTADO das aulas antigas (S19 a S23, feitas antes do gerador v2). |
| `ferramentas/v1/gerar_aulas_s21_s22.py` | Gera os documentos das aulas práticas das semanas 21 e 22 (4º bimestre). |
| `ferramentas/v1/telas_ageis_s21a3_dora.py` | Prints da tela da S21A3 (Diagnóstico DORA): o que o dora_arena.py mostra em cada missão. Ver v1/telas_v1.py. |
| `ferramentas/v1/telas_ageis_s23a2_dockerfile.py` | Prints da tela da S23A2 (Dockerfile multi-stage): o que o dockerfile_arena.py mostra em cada missão. |
| `ferramentas/v1/telas_back_s22a3_nuvem.py` | Prints da tela da S22A3 (Nuvem ARENA): o que o nuvem_arena.py mostra em cada missão. Ver v1/telas_v1.py. |
| `ferramentas/v1/telas_bd_s22a2_sql_nosql.py` | Prints da tela da S22A2 (SQL e NoSQL): o que o sql_nosql_arena.py mostra em cada missão. Ver v1/telas_v1.py. |
| `ferramentas/v1/telas_logica_s21a4_campeonato.py` | Prints da tela da S21A4 (Campeonato ARENA): o que o campeonato_arena.py mostra antes e depois das 3 lacunas. |
| `ferramentas/v1/telas_redes_s19a3_tls.py` | Prints da tela da S19A3 (TLS): o que o tls_arena.py mostra em cada missão. Ver v1/telas_v1.py. |
| `ferramentas/v1/telas_redes_s21a3_sdn.py` | Prints da tela da S21A3 (SDN e Mininet): o que o sdn_arena.py mostra em cada missão. Ver v1/telas_v1.py. |
| `ferramentas/v1/telas_redes_s23a3_carga.py` | Prints da tela da S23A3 (Teste de Carga): o que o carga_arena.py mostra em cada missão. Ver v1/telas_v1.py. |
| `ferramentas/v1/telas_v1.py` | Põe as prints da tela (saída REAL do script) nos Registros das aulas antigas (S19 a S23, feitos antes do gerador |

## Skills De IA

| Script | O que faz |
|---|---|
| `SINCRONIZAR_ARENA.bat` | echo ========================================== |
| `claude_code_unification_script.sh` | ============================================================================= |
| `exemplo_codigo.py` | Cálculo da média de duas notas |
| `gerar_atividades_docx.py` | GERADOR DE ATIVIDADES DIDATICAS ARENA - 6 aulas praticas em .docx |
| `kit-ia-professor/CONECTAR-CONTAS.cmd` | pwsh -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\conectar_contas.ps1 |
| `kit-ia-professor/CONECTAR-CONTAS.sh` | CONECTAR-CONTAS no Linux (no Windows: CONECTAR-CONTAS.cmd): conecta suas contas gratuitas ao OmniRoute |
| `kit-ia-professor/VERIFICAR-IA.cmd` | pwsh -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\verificar_ia.ps1 |
| `kit-ia-professor/VERIFICAR-IA.sh` | VERIFICAR-IA no Linux (no Windows: VERIFICAR-IA.cmd) |
| `kit-ia-professor/scripts/atualizar_combos.py` | Monta (ou remonta) os combos do OmniRoute por tarefa, testando cada modelo antes. |
| `kit-ia-professor/scripts/claude-conta.ps1` | claude-conta: abre o Claude Code numa das suas contas SEM logout/login (13/11/2026). |
| `kit-ia-professor/scripts/claude-economia.cmd` | claude-economia: abre o Claude Code (sua conta Claude) passando pelo Headroom, |
| `kit-ia-professor/scripts/claude-livre.cmd` | claude-livre: abre o Claude Code usando os modelos GRATUITOS do OmniRoute |
| `kit-ia-professor/scripts/claude-otimizado.cmd` | claude-otimizado: Claude Code com compressao de contexto E modelos do OmniRoute. |
| `kit-ia-professor/scripts/conectar_contas.ps1` | Conecta as SUAS contas aos provedores gratuitos do OmniRoute, uma de cada vez. |
| `kit-ia-professor/scripts/configurar_hermes.py` | Liga o Hermes ao OmniRoute e fecha o modo perigoso de aprovações. |
| `kit-ia-professor/scripts/corrigir_document_skills.py` | Corrige as skills de documentos (docx/pptx/xlsx) da Anthropic para rodarem no Windows. |
| `kit-ia-professor/scripts/ligar_compressao_omniroute.py` | Liga o interruptor global de compressão do OmniRoute, mantendo o modo padrão "off". |
| `kit-ia-professor/scripts/medir_combos.py` | Mede, com testes OBJETIVOS (codigo executado, JSON exato, conta com resposta certa), quanto cada combo gratuito do OmniRoute acerta de 6 tarefas tipic |
| `kit-ia-professor/scripts/registrar_tarefas.ps1` | Registra as tarefas agendadas do kit (sem administrador; só para o usuário atual). |
| `kit-ia-professor/scripts/verificar_ia.ps1` | Verifica toda a estrutura de IA do kit e mostra o que está OK e o que precisa de atenção. |
| `kit-ia-professor/scripts/verificar_ia.sh` | Verifica toda a estrutura de IA do kit no LINUX (30/11/2026; no Windows: verificar_ia.ps1) e mostra o que está OK |
| `replica-brand/sweep.py` | Rebrand sweep for replica-brand and replica-deploy. Standard library only. |
| `replica-design/contrast.py` | Contrast check for replica-design tokens. Standard library only. |
| `replica-diff/imgdiff.py` | Screenshot diff for replica-diff. Standard library only. |
| `replica-diff/parity.py` | Feature parity score for replica-diff. Standard library only. |
| `replica-entrepreneur/reviews.py` | Feedback ranker for replica-entrepreneur. Standard library only. |
| `replica-launch/listing.py` | Store listing linter for replica-launch. Standard library only. |
| `unificar_hermes_claude_code.sh` | ============================================================================= |

## Windows 10 Embeeded

| Script | O que faz |
|---|---|
| `00_Baseline.ps1` | MÓDULO   : 00_Baseline |
| `01_Appx.ps1` | MÓDULO   : 01_Appx |
| `02_Servicos.ps1` | MÓDULO   : 02_Servicos |
| `03_Registro.ps1` | MÓDULO   : 03_Registro |
| `04_Energia.ps1` | MÓDULO   : 04_Energia |
| `05_Update.ps1` | MÓDULO   : 05_Update |
| `06_Acesso.ps1` | MÓDULO   : 06_Acesso |
| `07_Integridade.ps1` | MÓDULO   : 07_Integridade |
| `08_Perfis.ps1` | MÓDULO   : 08_Perfis |
| `09_Disco.ps1` | MÓDULO   : 09_Disco |
| `10_Grafico.ps1` | MÓDULO   : 10_Grafico |
| `11_Perfis.ps1` | MÓDULO   : 11_Perfis |
| `12_TimerResolution.ps1` | MÓDULO   : 12_TimerResolution |
| `13_Privacidade.ps1` | MÓDULO   : 13_Privacidade |
| `14_Defender.ps1` | MÓDULO   : 14_Defender |
| `15_Classico.ps1` | MÓDULO   : 15_Classico |
| `16_Edge.ps1` | MÓDULO   : 16_Edge |
| `17_Recursos.ps1` | MÓDULO   : 17_Recursos |
| `18_DriverStore.ps1` | MÓDULO   : 18_DriverStore |
| `19_Firewall.ps1` | MÓDULO   : 19_Firewall |
| `20_OpenShell.ps1` | MÓDULO   : 20_OpenShell |
| `23_Logon.ps1` | MÓDULO   : 23_Logon |
| `24_Sons.ps1` | MÓDULO   : 24_Sons |
| `25_Bandeja98.ps1` | MÓDULO   : 25_Bandeja98 |
| `26_ExplorerClassico.ps1` | MÓDULO   : 26_ExplorerClassico |
| `27_Kodak_Clone.ps1` | MÓDULO   : 27_Kodak_Clone |
| `28_Kodak_Restaurador.ps1` | MÓDULO   : 28_Kodak_Restaurador |
| `29_Faxina.ps1` | MÓDULO   : 29_Faxina |
| `30_Limpeza.ps1` | MÓDULO   : 30_Limpeza |
| `31_EdgeLeve.ps1` | MÓDULO   : 31_EdgeLeve |
| `32_DefenderLeve.ps1` | MÓDULO   : 32_DefenderLeve |
| `33_Espaco.ps1` | MÓDULO   : 33_Espaco |
| `34_FirefoxFora.ps1` | MÓDULO   : 34_FirefoxFora |
| `B11-MOVER-WRB.bat` | ========================================================================== |
| `MEDIR-PORTATIL.bat` | ========================================================================== |
| `MEDIR.bat` | ========================================================================== |
| `NoDamage.bat` | chcp 65001 >nul |
| `RB_01_Appx.ps1` | MÓDULO   : RB_01_Appx |
| `RB_02_Servicos.ps1` | MÓDULO   : RB_02_Servicos |
| `RB_03_Registro.ps1` | MÓDULO   : RB_03_Registro |
| `RB_04_Energia.ps1` | MÓDULO   : RB_04_Energia |
| `RB_05_Update.ps1` | MÓDULO   : RB_05_Update |
| `RB_06_Acesso.ps1` | MÓDULO   : RB_06_Acesso |
| `RB_08_Perfis.ps1` | MÓDULO   : RB_08_Perfis |
| `RB_09_Disco.ps1` | MÓDULO   : RB_09_Disco |
| `RB_10_Grafico.ps1` | MÓDULO   : RB_10_Grafico |
| `RB_11_Perfis.ps1` | MÓDULO   : RB_11_Perfis |
| `RB_12_TimerResolution.ps1` | MÓDULO   : RB_12_TimerResolution |
| `RB_13_Privacidade.ps1` | MÓDULO   : RB_13_Privacidade |
| `RB_14_Defender.ps1` | MÓDULO   : RB_14_Defender |
| `RB_15_Classico.ps1` | MÓDULO   : RB_15_Classico |
| `RB_16_Edge.ps1` | MÓDULO   : RB_16_Edge |
| `RB_17_Recursos.ps1` | MÓDULO   : RB_17_Recursos |
| `RB_18_DriverStore.ps1` | MÓDULO   : RB_18_DriverStore |
| `RB_19_Firewall.ps1` | MÓDULO   : RB_19_Firewall |
| `RB_20_OpenShell.ps1` | MÓDULO   : RB_20_OpenShell |
| `RB_23_Logon.ps1` | MÓDULO   : RB_23_Logon |
| `RB_24_Sons.ps1` | MÓDULO   : RB_24_Sons |
| `RB_25_Bandeja98.ps1` | MÓDULO   : RB_25_Bandeja98 |
| `RB_26_ExplorerClassico.ps1` | MÓDULO   : RB_26_ExplorerClassico |
| `RB_27_Kodak_Clone.ps1` | MÓDULO   : RB_27_Kodak_Clone |
| `RB_28_Kodak_Restaurador.ps1` | MÓDULO   : RB_28_Kodak_Restaurador |
| `RB_29_Faxina.ps1` | MÓDULO   : RB_29_Faxina |
| `RB_30_Limpeza.ps1` | MÓDULO   : RB_30_Limpeza |
| `RB_31_EdgeLeve.ps1` | MÓDULO   : RB_31_EdgeLeve |
| `RB_32_DefenderLeve.ps1` | MÓDULO   : RB_32_DefenderLeve |
| `RB_33_Espaco.ps1` | MÓDULO   : RB_33_Espaco |
| `RB_34_FirefoxFora.ps1` | MÓDULO   : RB_34_FirefoxFora |
| `_incompleto/Win97/payload/retro/src/compilar.cmd` | Compila os utilitarios nativos do visual Win98 (C puro, CRT estatica = sem dependencias). |
| `decisoes/B11_RestosWRB.ps1` | MÓDULO   : B11_RestosWRB (decisão Classe B-11, aprovada pelo Rafael em 05/10/2026: "Faça todas as opções citadas acima: B-09, B-11, B-14, B-18") |
| `decisoes/B28_TimerBoot.ps1` | MÓDULO   : B28_TimerBoot (decisão do Rafael, 29/11/2026: "pode fazer tudo que é recomendado") |
| `decisoes/RB_B11_RestosWRB.ps1` | MÓDULO   : RB_B11_RestosWRB |
| `decisoes/RB_B28_TimerBoot.ps1` | MÓDULO   : RB_B28_TimerBoot |
| `ferramentas/Comparar-Baseline.ps1` | MÓDULO   : Comparar-Baseline (ferramenta da auditoria — não é módulo de domínio) |
| `ferramentas/Inventario.ps1` | MÓDULO   : Inventario (ferramenta da auditoria — não é módulo de domínio) |
| `ferramentas/Medir.ps1` | MÓDULO   : Medir (ferramenta da auditoria — não é módulo de domínio) |
| `ferramentas/RB_Tarefa-Medicao.ps1` | MÓDULO   : RB_Tarefa-Medicao |
| `ferramentas/Tarefa-Medicao.ps1` | MÓDULO   : Tarefa-Medicao (instrumentação temporária da auditoria — não é otimização) |
| `ferramentas/kodak/COPIAR-PARA-O-CARTAO.bat` | Copia para o cartao SD do celular o que falta das pastas do Kodak (so com a tela do celular apagada). |
| `ferramentas/kodak/restaurar.cmd` | ============================================================================================================ |
| `ferramentas/kodak/sd_completar.py` | Completa uma pasta do cartão SD do celular com o que só existe no PC (pedido do Rafael, 28/11/2026: "apenas |
| `ferramentas/kodak/sd_fila.py` | Roda o sd_completar.py SÓ com a tela do celular apagada (29/11/2026: a cópia pelo cabo deixava o Ordoc sem |
| `ferramentas/sync/sincronizar.py` | Sincronizador do projeto com o GitHub (pedido do Rafael, 29/11/2026): |
| `testes/Regressao-DryRun.ps1` | MÓDULO   : Regressao-DryRun (teste da auditoria — não é módulo de domínio) |

## android-embedded

| Script | O que faz |
|---|---|
| `scripts/a12m/src/leitura.rs` | Leitores puros dos arquivos do kernel (texto -> numeros). Sem acesso a disco: os testes usam texto ficticio. |
| `scripts/a12m/src/main.rs` | a12m - sensor nativo do Galaxy A12 (Android Embeeded, 20/11/2026). |
| `scripts/a12m/src/sistema.rs` | Leitura do aparelho: /proc, /sys e propriedades. So leitura; nenhuma escrita no Android. |
| `scripts/adb-remoto.py` | adb do PC com o A12 SEM cabo, pela Tailscale (porta 5555), de qualquer lugar (Wi-Fi ou dados moveis). |
| `scripts/adguard-pc.ps1` | adguard-pc.ps1 - instala e cuida do AdGuard Home no PC (bloqueador de anuncios por DNS para o celular, so pela Tailscale). |
| `scripts/adguard-pc.py` | adguard-pc.py - controla o AdGuard Home do PC (bloqueador de anuncios por DNS do celular, pela Tailscale). So biblioteca padrao. |
| `scripts/ajustes-script.py` | Ajustes de configuracao do script original (Otimizacao Samsung A12.txt) que ainda faltavam, com registro para desfazer. |
| `scripts/antivirus-pc.ps1` | Segunda opiniao de antivirus no PC: ClamAV (codigo aberto), sem modo residente. Nao substitui o Microsoft Defender, que segue ligado em tempo real. |
| `scripts/auditoria-nativos.py` | Revisao dos apps e servicos NATIVOS (de sistema) ainda ativos: quem usa rede, CPU, alarmes, jobs, servicos e wakelocks. |
| `scripts/auditoria.py` | Auditoria do Galaxy A12 pelo ADB (somente leitura; --fumaca abre apps). Confere o que foi feito e o que costuma quebrar: |
| `scripts/backup-cartao.py` | Copia do projeto no cartao PORTATIL do A12, conferida por md5 com o cache descartado. |
| `scripts/backup-drive.py` | Backup dos projetos do PC no Google Drive do Rafael, com o rclone. So COPIA: nada no Drive e apagado nem sobrescrito por pasta vazia. |
| `scripts/celular-kit/bin/caixa` | caixa - recados com o PC (Claude Code, Hermes) por arquivos. De qualquer lugar (inclusive com dados moveis), pela ponte-pc na Tailscale, sem cabo. |
| `scripts/celular-kit/bin/cel` | cel - a mao do Qwen (e do Rafael) no proprio celular, sem root e sem PC: o adb do Termux ligado ao proprio aparelho pela depuracao sem fio. |
| `scripts/celular-kit/bin/controle-tv` | controle-tv: o celular como controle remoto de TVs da REDE (Wi-Fi da escola, de casa ou o hotspot do celular). |
| `scripts/celular-kit/bin/guarda` | guarda - vigia de arquivos do celular. O motor e o MESMO do PC (ClamAV): aqui so se percebe o arquivo novo e ele vai pela ponte, cifrado pela Tailscal |
| `scripts/celular-kit/bin/ia` | ia - o UNICO comando da IA do celular, o UNIVO (agente + modelos + memoria local). Versao 2026-11-13. |
| `scripts/celular-kit/bin/ligar-pc` | ligar-pc: acorda o PC desligado pelo cabo (Wake-on-LAN), a partir do Termux do A12. |
| `scripts/celular-kit/bin/link` | link - compartilha por LINK com QUALQUER aparelho (qualquer marca, sem instalar nada: so o navegador): a tela do |
| `scripts/celular-kit/bin/linux` | Linux (Debian) sem interface, como subsistema do Termux. So roda enquanto voce o usa: ao sair, nao sobra processo. |
| `scripts/celular-kit/bin/memoria` | memoria - a memoria local do Univo no celular: le, busca e guarda o que ele aprende (so texto, so no celular). |
| `scripts/celular-kit/bin/pedidos` | pedidos: a fila dos pedidos do Rafael ao Univo (pedido dele, 05/11: "cada requisicao organizada, sem atrapalhar o que |
| `scripts/celular-kit/bin/projeto` | Cria (se precisar) ~/projetos/<nome> com git e um QWEN.md de projeto, e abre o Qwen Code nele. |
| `scripts/celular-kit/bin/repasse` | repasse - o repasse do ARENA neste celular: partida "Estamos em casas diferentes" entre alunos em casas diferentes, |
| `scripts/celular-kit/bin/saida` | saida - liga e desliga a SAIDA DE INTERNET PELO PC (Tailscale "exit node") e VIGIA: se o PC some, ou se a internet para de |
| `scripts/celular-kit/bin/sentinela` | sentinela - o vigia deste celular (univo-sync): temperatura, bateria, memoria, tempo ligado e ping ao gateway, uma |
| `scripts/celular-kit/bin/telemetria` | telemetria - o Univo Core mede aparelhos (hardware, software, rede e o que o ARENA precisa), sem dado pessoal. |
| `scripts/celular-kit/boot/iniciar-a12` | Termux:Boot roda isto quando o celular liga (copiado para ~/.termux/boot/): sobe o sshd (so 127.0.0.1) e o guarda da saida de internet, se ela estiver |
| `scripts/celular-kit/papel/compilar.ps1` | Compila o papel de parede rolante em papel.apk (sem Android Studio, sem Gradle). |
| `scripts/celular-kit/status/status_univo.py` | Mensagens de status do Univo: uma logica so para o PC (Hermes) e o celular (Qwen Code e `ia qwen`). 18/11/2026. |
| `scripts/celular-kit/tela/compilar.ps1` | Compila Tela.java em tela.dex. Ferramentas portateis em C:\Projetos\ferramentas\compilar-dex (JDK e R8 oficiais, com hash conferido); nada e instalado |
| `scripts/celular-obs.cmd` | Celular no OBS do PC: camera da aula, gravar camera ou tela, live. Perto ou longe (cabo, Wi-Fi ou dados moveis pela Tailscale). |
| `scripts/checklist-script.py` | Checklist do script original (Otimizacao Samsung A12.txt), item por item, lendo o estado REAL do aparelho pelo ADB. |
| `scripts/controle-medir.py` | Mede o intervalo entre os pacotes de cada controle no A12: serve para comparar Bluetooth, cabo USB-C e Wi-Fi ligado ou desligado. |
| `scripts/copia-a12.cmd` | title Copia local do celular |
| `scripts/copia-a12.py` | Copia local do Galaxy A12 e restauracao por cima do firmware original. Guia completo: memoria/COPIA-E-RESTAURAR.md. |
| `scripts/cruzar-uad.py` | Cruza pacotes com a lista UAD-ng e com o estado do aparelho (ultima sonda em diagnostico/). |
| `scripts/dados-moveis.py` | Quem gastou dados MOVEIS (e Wi-Fi) no aparelho: soma o historico que o proprio Android guarda, por aplicativo. |
| `scripts/depuracao-sem-fio.py` | Religa a Depuracao por Wi-Fi do A12 pelo cabo (o Android a desliga sozinho ao trocar de rede ou reiniciar). |
| `scripts/fdroid-baixar.py` | Baixa APKs da F-Droid conferindo a cadeia de confianca do repositorio e, com --instalar, instala por ADB. |
| `scripts/fortigate-bancada.cmd` | Duplo clique: a porta 2 do FortiGate (switch da bancada) ganha internet e o PC acessa o aparelho. Digite usuario e senha quando pedir. |
| `scripts/fortigate-bancada.ps1` | fortigate-bancada.ps1 - aplica (ou desfaz) no FortiGate 60D a "porta 2 de bancada": o aparelho ligado no switch da |
| `scripts/fortigate-portas.cmd` | Duplo clique: todas as entradas do FortiGate (portas 1 e 3-7, porta 2 e DMZ) dao internet a qualquer aparelho e o PC alcanca o que estiver ligado. Dig |
| `scripts/fortigate-portas.ps1` | fortigate-portas.ps1 - deixa TODAS as entradas do FortiGate 60D versateis (pedido do Rafael, 20/11/2026): qualquer |
| `scripts/fortigate-recuperar-senha.cmd` | Recupera a senha do admin do FortiGate pelo cabo de console (conta de manutencao). Siga o que a janela pedir. |
| `scripts/fortigate-recuperar-senha.ps1` | fortigate-recuperar-senha.ps1 - recupera a senha do "admin" do FortiGate 60D pela conta de manutencao. |
| `scripts/fortigate-wol.cmd` | Duplo clique: aplica no FortiGate a regra do celular acordar o PC. Digite usuario e senha quando pedir. |
| `scripts/fortigate-wol.ps1` | fortigate-wol.ps1 - aplica (ou desfaz) no FortiGate 60D a regra que deixa o celular acordar o PC (Wake-on-LAN). |
| `scripts/gerar-guia-ia.py` | Poe no guia memoria/GUIA-IA-NO-CELULAR.md o texto ATUAL de scripts/celular-kit/bin/ia, no bloco que o Rafael cola no Termux |
| `scripts/guarda.cmd` | title Guarda - antivirus |
| `scripts/guarda.ps1` | Liga a vigia de arquivos (guarda.py) a cada login, sem janela e com prioridade baixa. Nao mexe em Defender, firewall, VPN ou DNS. |
| `scripts/guarda.py` | guarda: vigia de arquivos com o motor ClamAV, o mesmo para o PC e o celular (`celular-kit/bin/guarda` manda os arquivos do celular para ca). |
| `scripts/ia-celular.py` | Conversa com a IA local do celular (Qwen2.5 0.5B no Termux, llama-server em 127.0.0.1:8080 DENTRO do aparelho). |
| `scripts/ia-do-pc.cmd` | Duplo clique: confere o que o celular usa no PC (Tailscale) e liga o que faltar (OmniRoute, Ollama, ponte). Detalhes em ia-do-pc.ps1. |
| `scripts/ia-do-pc.ps1` | Confere (e liga, se estiver desligado, menos a Tailscale: essa o Rafael conecta pelo icone dela) o que o celular usa no PC: Tailscale, OmniRoute, a po |
| `scripts/icone-fantasma.ps1` | Tira da tela inicial da Samsung um icone "fantasma": um "instale depois" do OMC ou de operadora para um app que |
| `scripts/icones-univo.py` | Icones estilo Univo (pedido do Rafael, 05/11/2026): todos os apps do A12 em pixel, verde puro sobre preto. |
| `scripts/inventario.py` | Inventario do Galaxy A12 (somente leitura): pacotes x classe UAD-ng x ultimo uso x permissoes sensiveis x INTERNET. |
| `scripts/kit-celular.ps1` | Monta e, com -Enviar, manda ao Termux do A12 (pelo cabo, scripts\termux.ps1) o kit completo do Qwen Code: |
| `scripts/limpar-temp.cmd` | title Limpar a pasta TEMP |
| `scripts/limpar-temp.ps1` | Mostra o que sobrou na pasta TEMP do Windows e, so depois de o Rafael digitar APAGAR, apaga. Quem roda e ele: nenhuma IA apaga por este script. |
| `scripts/lote-pacotes.py` | Desativa (ou reativa) um lote de pacotes do A12 pelo ADB, com travas. Padrao = simulacao. |
| `scripts/mapas-lugares.py` | Listas KML de LUGARES para o Organic Maps do A12 (so biblioteca padrao). Cada lista importa OCULTA (<visibility>0</visibility>): sem pinos no mapa; |
| `scripts/mapas-overture/baixar.py` | Passo 1: baixa do Overture Maps (Places) SO os lugares dentro do bbox de cada regiao, gravando um Parquet local. |
| `scripts/mapas-overture/comum.py` | Constantes e funcoes comuns dos scripts desta pasta (Overture Maps Places -> listas KML do Organic Maps). |
| `scripts/mapas-overture/exportar-jsonl.py` | Passo 3: exporta o recorte (places-recorte.parquet) para JSONL, um lugar por linha, so com os campos que o scripts/mapas-lugares.py usa. |
| `scripts/mapas-overture/recorte.py` | Passo 2: atribui a cada lugar o MUNICIPIO por poligono (malha municipal do IBGE, SP_Municipios_2025) e junta os dois extratos sem repetir id. |
| `scripts/medir.py` | Mede o desempenho do Galaxy A12 pelo ADB de forma repetivel, para comparar ANTES x DEPOIS de uma mudanca. |
| `scripts/microfone-bt.py` | Microfone do fone Bluetooth no celular, fora de chamada, e bloqueio do microfone do proprio celular (A12). |
| `scripts/modos.py` | Modos do A12 por ADB, sem root e reversiveis (so usam comandos do proprio Android 12; nada fica instalado nem rodando). |
| `scripts/monitor-virtual.ps1` | Monitor virtual do PC (Virtual Display Driver) para usar o celular como 2o monitor pelo Moonlight. |
| `scripts/navegador-a12.py` | navegador-a12.py - navegador de TESTE no proprio celular: comanda o Fennec do A12 pelo cabo (Marionette, o protocolo de depuracao do Firefox). So bibl |
| `scripts/navegador.py` | navegador.py - navegador de TESTE comum a todas as IAs: abre uma pagina num Chromium do PC, sem tela e com perfil descartavel, e devolve titulo e text |
| `scripts/obs-controle.py` | Controla o OBS ABERTO por comando (obs-websocket 5, que vem dentro do OBS 28+), so neste PC (127.0.0.1). |
| `scripts/obs-estudio.py` | Monta o estudio do OBS para esta maquina (Ryzen 5 5600G sem placa dedicada, monitor 1440x900 a 60 Hz). Regra do Rafael: fluido acima de bonito. |
| `scripts/olhar-a12.py` | Olhos e mão no A12 com a TELA ESCURA (tela-apagada.py), pela depuração sem fio (14/11/2026). |
| `scripts/om-lugares.py` | Lugares no Organic Maps do A12: valida, importa (listas KML OCULTAS) e mede o custo (abertura a frio e memoria). |
| `scripts/omniroute-celular.ps1` | omniroute-celular.ps1 - ativa a RESERVA do OmniRoute do celular com as chaves de provedor que o Rafael copia (memoria/OMNIROUTE-CELULAR.md). |
| `scripts/omniroute-celular/omni-local.sh` | omni-local - cuida do OmniRoute LOCAL do celular (a reserva do comando ia; memoria/OMNIROUTE-CELULAR.md). |
| `scripts/organizar-armazenamento.py` | Organiza arquivos (fotos, downloads, midia) entre a memoria interna e o cartao PORTATIL |
| `scripts/padroes-segredo.ps1` | Padroes de segredo e de arquivo proibido varridos ANTES de enviar (sync-memoria.ps1) ou de integrar (nuvem-integrar.ps1) qualquer coisa. So ASCII. |
| `scripts/papel-rolante.py` | Papel de parede rolante no A12 (pedido do Rafael, 05/11/2026), como nos Samsung antigos. |
| `scripts/pc-baixa-latencia.ps1` | Ajustes do PC para o MENOR atraso de imagem e som ao projetar na TV (Miracast) ou no celular (Moonlight). |
| `scripts/pc-permissoes-aula.ps1` | Permissoes do Windows que a aula ao vivo (CMSP Web / Sala do Futuro, Meet, Teams) precisa: CAMERA e CAPTURA DE TELA. |
| `scripts/persona.py` | Persona do Univo: uma fonte só para o celular e o PC (17/11/2026). |
| `scripts/ponte-pc.ps1` | PONTE-PC: liga, confere e desliga o servidor do PC (scripts\ponte-pc.py) que deixa o Qwen Code do celular, de qualquer lugar |
| `scripts/ponte-pc.py` | ponte-pc: servidor MCP + REST do PC para o Qwen Code do celular (so Python padrao, so 127.0.0.1; a Tailscale expoe so para a tailnet). |
| `scripts/privacidade.py` | Permissoes minimas por ADB, com registro para desfazer (pm revoke/grant e appops). So o que o Rafael nao usa ou nao precisa: |
| `scripts/proteger-bateria.cmd` | title Proteger a bateria do celular |
| `scripts/publicar.py` | Publica a parte publica do projeto no GitHub (repositorio RafaParise/android-embedded). |
| `scripts/recuperar-arquivos.cmd` | Dois cliques: abre o PhotoRec (recuperador de arquivos, codigo aberto) como administrador. Guia: memoria\WEBCAM-E-RECUPERACAO.md |
| `scripts/reiniciar.py` | Reinicia o A12 e espera ele voltar: boot completo e usuario destravado (o Rafael digita o PIN/biometria). |
| `scripts/restaurar-a12.cmd` | title Restaurar o celular a partir da copia |
| `scripts/rotina-a12.ps1` | Rotina do Galaxy A12: estado, ajustes do projeto, auditoria e metricas, num comando so. |
| `scripts/saude.py` | Saude do A12 AGORA, em uma tela: bateria, termica, memoria e pressao, o que mais pesa, espaco livre, mortes de apps, |
| `scripts/sd-adotar.py` | Formata o cartao SD como PORTATIL exFAT (APAGA O CARTAO). Sem --confirmo-apagar so faz as checagens. |
| `scripts/segunda-tela-instalar.cmd` | Quem roda e o Rafael, UMA vez: botao direito > Executar como administrador. |
| `scripts/segunda-tela.cmd` | Segunda tela entre o PC e o celular (menu). Cabo, Wi-Fi ou dados moveis (pela Tailscale). |
| `scripts/segunda-tela.py` | Segunda tela entre o PC e o A12 (pedido do Rafael, 05/11/2026), com cabo, Wi-Fi ou dados moveis. |
| `scripts/sonda-a12.py` | Sonda SOMENTE LEITURA do Galaxy A12 por ADB. |
| `scripts/status_sync.py` | Mensagens de status do Univo: espelha o catalogo e a logica da casa-mae no Hermes do PC (18/11/2026). |
| `scripts/suspender.py` | Suspende (pm suspend/unsuspend) apps que o Rafael usa de vez em quando, sem desativar: o app para |
| `scripts/tela-apagada.cmd` | title Tela do celular |
| `scripts/tela-apagada.py` | Escurece a tela do A12 sem bloquear, com a depuracao ativa, com ou sem cabo. Camada preta + brilho temporario 0: nenhum ajuste salvo muda. |
| `scripts/tela-vigia.sh` | Roda no A12, como shell. Nao fica instalado: some ao reiniciar (depois disso, ligar de novo com o cabo: scripts/tela-apagada.py). |
| `scripts/termux-ssh-preflight.ps1` | Confere no PC, numa rodada so, o que falta para o SSH Termux->Tailscale (memoria\nuvem\termux-ssh-tailscale.md) |
| `scripts/termux-ssh-setup.sh` | Prepara o Termux para SSH ao PC pela Tailscale. Este script so prepara o SSH e NAO instala IA |
| `scripts/termux-verifica-conexao.sh` | Confere se o Termux tem internet de verdade (nao so Wi-Fi conectado sem saida): mesmo |
| `scripts/termux.ps1` | Fala com o Termux do A12 pelo cabo: abre a ponte do SSH (adb forward 8022 = SSH do Termux, so em 127.0.0.1) e |
| `scripts/teste-fumaca.py` | Teste de fumaca do Galaxy A12 pelo ADB. Abre os apps que importam (pula os desativados ou ausentes), confere o primeiro |
| `scripts/teste-gravacao.py` | Testa se uma gravacao no celular chega INTEIRA ao disco (a conferencia de md5 logo apos gravar NAO prova nada). |
| `scripts/testes-py.ps1` | Roda os testes Python (scripts\tests, pytest com ADB falso) no WSL (Ubuntu), como a nuvem roda no Linux dela. |
| `scripts/tv-sem-fio.ps1` | TV sem fio (Miracast, Win+K) com a melhor imagem e o menor atraso possiveis. Pedido do Rafael (05/11/2026). |
| `scripts/vpn-celular.py` | vpn-celular.py - VPN sempre ativa e SAIDA DE INTERNET PELO PC (Tailscale) no Galaxy A12. |
| `scripts/webcam-celular.cmd` | Dois cliques: celular como webcam do PC (scrcpy + camera virtual do OBS). Veja webcam-celular.py. |
| `scripts/webcam-celular.py` | Usa a camera do A12 como webcam do PC, com ou sem cabo: scrcpy (camera direta, sem app no celular) + camera virtual do OBS. |
| `scripts/webcam-frontal.cmd` | Dois cliques: webcam do celular com a camera FRONTAL, para aula online. Na chamada, escolha "OBS Virtual Camera". Veja webcam-celular.py. |

## arena-console

| Script | O que faz |
|---|---|
| `ARENA.bat` | =========================================================================== |
| `ARENA.sh` | =========================================================================== |
| `COLETAR.bat` | =========================================================================== |
| `CRIAR-ATALHO.bat` | Cria o atalho do ARENA, com o icone do supercontrole, na area de trabalho. |
| `PARTIDA.bat` | =========================================================================== |
| `PARTIDA.sh` | =========================================================================== |
| `RODAR_TESTES.bat` | =========================================================================== |
| `RODAR_TESTES.sh` | =========================================================================== |
| `SINCRONIZAR.bat` | =========================================================================== |
| `SINCRONIZAR.sh` | =========================================================================== |
| `VERIFICAR.bat` | =========================================================================== |
| `VERIFICAR.sh` | =========================================================================== |
| `docs/arena-blueprints/frontend/arena_realtime_ui.js` | ============================================================================ |
| `docs/arena-blueprints/rust/events.rs` | ws::{Message, WebSocket, WebSocketUpgrade}, |
| `docs/arena-blueprints/rust/main.rs` | extract::FromRef, |
| `docs/arena-blueprints/rust/storage.rs` | extract::{Query, State}, |
| `docs/arena-blueprints/scripts/build_arena_web.ps1` | Compila o servidor Rust arena-web para Android ARM64 (aarch64-linux-android) no Windows |
| `docs/arena-blueprints/scripts/build_arena_web.sh` | echo "[ARENA-BUILD] Iniciando compilação do backend Rust para Android (aarch64)... |
| `docs/arena-blueprints/scripts/publish_release.ps1` | Protege o .gitignore, cria commit e envia tag anotada (ex: 2026.11.14) para |
| `docs/arena-blueprints/scripts/publish_release.sh` | TAG="${1:?Informe a tag da release (ex: 2026.11.14)} |
| `docs/arena-blueprints/scripts/setup_github_labels.ps1` | Registra as labels oficiais (rust, android, linux, emulator, ci) no GitHub via gh CLI. |
| `docs/arena-blueprints/scripts/setup_github_labels.sh` | gh label create "rust" --color "dea584" --description "Alterações no servidor Axum e crates Rust" --force |
| `docs/arena-blueprints/scripts/test_adb_tvbox.ps1` | Checklist automatizado de validação ADB na TV Box / Dispositivo Android |
| `docs/arena-blueprints/scripts/test_adb_tvbox.sh` | PKG="${1:-com.arena.console} |
| `docs/arena-blueprints/scripts/validate_api_endpoints.ps1` | Valida todos os endpoints HTTP da API Rust do ARENA (/api/storage/sync, /api/storage, |
| `docs/arena-blueprints/scripts/validate_api_endpoints.sh` | BASE_URL="${1:-http://127.0.0.1:8080} |
| `ferramentas/acentuar_textos.py` | Auditoria 2, Fase 7: acentua as frases que o servidor manda para a TELA. |
| `ferramentas/afinar_no_celular.py` | Mede o ARENA num celular de verdade, console por console (auditoria 4, 23/10/2026). |
| `ferramentas/atualizar_recomps.py` | Atualiza o catalogo de recomps do ARENA (servidor\recomps.json). |
| `ferramentas/auditoria_celular.py` | Auditoria do ARENA DENTRO do celular (adb, depuracao USB ligada), com os mesmos criterios da auditoria do PC. |
| `ferramentas/auditoria_estatica.py` | Auditoria estatica do ARENA, so com a biblioteca padrao (sem pip): confere o que se acha lendo o codigo. |
| `ferramentas/auditoria_front.py` | Auditoria do front-end do ARENA, sem pip e sem janela: mede em vez de opinar. |
| `ferramentas/baixar_capas.py` | Baixa a capa de TODOS os jogos da lista que ainda nao tem capa. |
| `ferramentas/baixar_vigem_client.py` | Baixa o ViGEmClient.dll para servidor\vigem\ (so para o gamepad Xbox virtual do celular, que e' OPCIONAL). |
| `ferramentas/chaves_bios_nucleos.py` | Lista as chaves de opcao ligadas a BIOS/regiao que cada nucleo declara |
| `ferramentas/coletar_maquina.py` | Retrato da maquina para o perfil-alvo do ARENA. |
| `ferramentas/compilar_nativo.py` | Compila o servidor nativo do ARENA (Rust, pasta nativo\) para todos os sistemas e poe cada um no lugar. |
| `ferramentas/compilar_retroarch_android.py` | Compila o RetroArch 1.22.2 do Android com o remendo do ARENA (item 14). |
| `ferramentas/conferir_acessorios.py` | Confere o catalogo de acessorios (servidor\\acessorios.json) com o que os nucleos libretro dizem de si mesmos. |
| `ferramentas/conferir_antes_de_publicar.py` | Confere, ANTES de enviar ao GitHub (que e' publico), tudo o que vai junto: |
| `ferramentas/conferir_bios_neogeo.py` | Confere se o neogeo.zip tem os arquivos que o FBNeo exige, com o CRC certo. |
| `ferramentas/conferir_mapa_multitap.py` | Confere o servidor\multitap.json contra os nucleos que estao NESTA pasta. |
| `ferramentas/conferir_servidor.py` | Confere um ARENA que JA ESTA ABERTO, so lendo: a tela, as rotas principais, a capa e a seguranca. |
| `ferramentas/converter_fliperama_decriptado.py` | Converte um jogo de fliperama "decriptado para emulador antigo" para o |
| `ferramentas/criar_atalho.ps1` | Cria o atalho do ARENA, com o icone do supercontrole (launcher\arena.ico), na area de |
| `ferramentas/gerar_icone.py` | Gera o icone oficial do ARENA, o SUPERCONTROLE, em todas as versoes. |
| `ferramentas/gerar_toque_consoles.py` | Desenha as imagens dos controles de toque de cada console (servidor\toque\consoles\*.png), a partir da lista |
| `ferramentas/gif_animado.py` | GIF animado em Python puro (so a biblioteca padrao), para o ARENA gravar os |
| `ferramentas/gravar_fundo_gif.py` | Grava os fundos animados do ARENA (o ceu do modo escuro e o campo do modo |
| `ferramentas/imagem_do_github.py` | Gera a imagem da pagina do ARENA no GitHub a partir do proprio fundo |
| `ferramentas/instalar_no_celular.py` | Instala o ARENA num celular Android pelo cabo USB (auditoria 4, 22/10/2026). |
| `ferramentas/inventario_jogos.py` | Lista, por console, os jogos que o ARENA reconhece agora: titulo, |
| `ferramentas/jack_vazio.py` | Escreve a libjack.so.0 "vazia" que o RetroArch do Linux pede (item 13). |
| `ferramentas/levantar_opcoes_dos_nucleos.py` | Pergunta aos nucleos libretro do ARENA quais opcoes e quais tipos de controle eles oferecem. |
| `ferramentas/limpar_botoes_retroarch_cfg.py` | Troca por "nul" os botoes e eixos de CONTROLE que ficaram gravados no |
| `ferramentas/limpar_registros_de_teste.py` | Registros que TESTES deixaram no dados\arena.db de verdade. |
| `ferramentas/lista_de_terceiros.py` | Escreve o TERCEIROS.md: os programas de outros projetos que o pacote do |
| `ferramentas/matriz_de_paridade.py` | Matriz de paridade dos CONSOLES entre as versoes do ARENA (Windows, Linux, Android arm64 e x86_64, navegador). |
| `ferramentas/medir_abertura_no_celular.py` | Mede a abertura do ARENA num celular de verdade e confere o servidor nativo (14/11/2026). |
| `ferramentas/medir_arena.py` | Medicoes do ARENA nesta maquina, para o perfil-alvo. |
| `ferramentas/medir_escala.py` | Medidor da escala da tela (item 10 dos pedidos de 15/10/2026). |
| `ferramentas/medir_parado.py` | Quanto o servidor do ARENA gasta PARADO -- e quando ele assenta. |
| `ferramentas/metricas_de_codigo.py` | Metricas do codigo do ARENA, so com a biblioteca padrao (sem pip): mede em vez de opinar. |
| `ferramentas/modo_alvo.py` | Modo alvo: o ARENA aberto NESTE computador com os limites do notebook-alvo. |
| `ferramentas/montar_android.py` | Monta o APK do ARENA para Android (item 14 do plano de 15/10/2026). |
| `ferramentas/montar_navegador.py` | Gera launcher\navegador\dados.js: o que o ARENA no navegador precisa saber. |
| `ferramentas/montar_site.py` | Monta a versao do ARENA para a internet (GitHub Pages) -- auditoria 4. |
| `ferramentas/montar_versao_alunos.py` | Monta a VERSAO DOS ALUNOS do ARENA: limpa, enxuta, so o que faz o ARENA |
| `ferramentas/opcoes_do_nucleo.py` | Mostra as chaves de opcao que um nucleo conhece (lidas de dentro do .dll), |
| `ferramentas/papel_de_parede.py` | Papel de parede do ARENA: o ceu de galaxia em pixel art |
| `ferramentas/paridade_de_funcoes.py` | Paridade das FUNCOES entre as versoes, medida por busca no codigo (sem pip, sem agentes): |
| `ferramentas/preparar_android.py` | Monta o Android de testes do ARENA neste computador (item 14 do plano). |
| `ferramentas/preparar_dolphin_sys.py` | Poe em retroarch\system\dolphin-emu os arquivos de apoio do nucleo Dolphin |
| `ferramentas/preparar_java.py` | Monta o Java pequeno que vai em emuladores\Java (o do Java ME). |
| `ferramentas/preparar_linux.py` | Prepara o ARENA para Linux: o RetroArch, os nucleos e o Python (item 13). |
| `ferramentas/preparar_nucleos_navegador.py` | Prepara os nucleos do RetroArch para navegador (a versao do Chromebook). |
| `ferramentas/prova_rust/medir_python.py` | O gemeo em Python da prova em Rust (ferramentas/prova_rust/src/main.rs, Fase 3 do docs/PLANO-DE-ACAO-RUST.md). |
| `ferramentas/prova_rust/src/main.rs` | Prova da Fase 3 do docs/PLANO-DE-ACAO-RUST.md (14/11/2026): o mesmo trabalho da |
| `ferramentas/python_android.py` | O Python do ARENA no Android (item 14): o mesmo Python 3.13.16 do Linux |
| `ferramentas/rascunho_da_release.py` | Monta o RASCUNHO da nota da proxima versao do ARENA, em portugues, a partir dos commits desde a ultima etiqueta. |
| `ferramentas/revisar_visitas.py` | Revisa as visitas dos fundos animados (os personagens de 16 bits que |
| `ferramentas/rodada_final.py` | Fase 8 da auditoria: roda TODOS os testes uma ultima vez, em sequencia. |
| `ferramentas/sincronizar_github.py` | Sincroniza esta pasta com o repositorio do ARENA no GitHub: puxa o que os |
| `ferramentas/site/sw.js` | -------------------------------------------------------------------------- |
| `ferramentas/testar_controles.py` | Mostra em qual numero o Windows colocou cada controle. |
| `ferramentas/teste_aceite_pasta_movida.py` | Teste de aceite: ARENA copiado pra outra pasta se conserta sozinho. |
| `ferramentas/textos_do_nucleo.py` | Lista os textos de dentro do .dll de um nucleo que batem com um filtro. |
| `launcher/app.js` | ========================================================================== |
| `launcher/controle/controle.js` | A tela do celular como controle (servidor\controle_remoto.py). |
| `launcher/field-background.js` | ========================================================================== |
| `launcher/galaxy-background.js` | ========================================================================== |
| `launcher/navegador/android.js` | -------------------------------------------------------------------------- |
| `launcher/navegador/banco.js` | -------------------------------------------------------------------------- |
| `launcher/navegador/dados.js` | Gerado por ferramentas\montar_navegador.py a partir do servidor: nao edite a mao. |
| `launcher/navegador/jogo.js` | -------------------------------------------------------------------------- |
| `launcher/navegador/partida.js` | -------------------------------------------------------------------------- |
| `launcher/navegador/pasta.js` | -------------------------------------------------------------------------- |
| `launcher/navegador/rotas.js` | -------------------------------------------------------------------------- |
| `launcher/navegador/servidor.js` | -------------------------------------------------------------------------- |
| `launcher/navegador/tela.js` | -------------------------------------------------------------------------- |
| `launcher/navegador/toque.js` | -------------------------------------------------------------------------- |
| `launcher/pixel-sprites.js` | ========================================================================== |
| `nativo/src/capas.rs` | As capas dos jogos (/api/capa), entregues pelo nativo (etapa R2 de docs/MIGRACAO-RUST.md, 14/11/2026). |
| `nativo/src/http.rs` | O pedaco do HTTP/1.1 que o ARENA usa: ler um pedido (linha, cabecalhos e corpo) e escrever uma resposta. |
| `nativo/src/main.rs` | ARENA nativo: o servidor em Rust que vai NA FRENTE do servidor em Python (docs/MIGRACAO-RUST.md, etapa R1). |
| `nativo/src/sistema.rs` | O pouco que o servidor nativo pede direto ao sistema (sem biblioteca de fora): nao morrer com o Ctrl+C (quem |
| `servidor/acervo.py` | Instalacao de jogos de um manifesto autorizado pelo responsavel. |
| `servidor/acessorios.py` | Acessorios dos consoles: VMU, Rumble Pak, multitap, pistola de luz, cartuchos de expansao... |
| `servidor/achar_python.sh` | =========================================================================== |
| `servidor/adb_aparelho.py` | ARENA - o celular ligado no cabo, visto pelo computador. |
| `servidor/android_inicio.py` | ARENA - a abertura do servidor no Android (item 14). |
| `servidor/arena.py` | ARENA - Servidor local |
| `servidor/armazenamento.py` | ARENA - o armazenamento do celular: a memoria interna e o cartao SD, juntos. |
| `servidor/arrumar.py` | ARENA - o arquivo do jogo no lugar certo, com um clique ("Arrumar"). |
| `servidor/baixados.py` | Achar os jogos que a pessoa baixou e leva-los para a prateleira certa. |
| `servidor/baixar.py` | ARENA - baixar da internet, do mesmo jeito no Windows e no Linux. |
| `servidor/barreiras.py` | O que esta deixando ESTE computador lento -- e o que fazer. |
| `servidor/biblioteca_livre.py` | ARENA - a biblioteca de jogos livres, para mais consoles alem do MS-DOS. |
| `servidor/bios.py` | ARENA - as BIOS dos consoles: onde ficam, qual e' a versao certa e como o |
| `servidor/bios_catalogo.py` | ARENA - o catalogo de todas as BIOS que os consoles do ARENA usam. |
| `servidor/capas_do_disco.py` | O que da para tirar de DENTRO do arquivo do jogo para achar a capa. |
| `servidor/capas_online.py` | Busca a capa (box art) de um jogo no libretro-thumbnails - o mesmo |
| `servidor/cartao_de_jogos.py` | ARENA - a pasta de jogos do ARENA no cartao SD, e levar para ela os jogos da memoria do aparelho. |
| `servidor/cheats.py` | ARENA - Cheats e save states |
| `servidor/como_colocar.py` | Como colocar os jogos de cada console: que arquivo serve, onde vai, se pode |
| `servidor/companheiros.py` | Programas que abrem JUNTO com o jogo e fecham com ele. |
| `servidor/continuar.py` | Continuar de onde parou (pedido do Rafael, 10/11/2026: "para ser mais facil de voltar, mas revise muito bem os |
| `servidor/controle_remoto.py` | O celular como controle do computador, pelo Wi-Fi (Etapa 3 de docs\\PLANO-CELULAR.md). |
| `servidor/controle_usb.py` | ARENA - o celular como controle PELO CABO USB (o caminho de menor atraso). |
| `servidor/controles.py` | ARENA - Mapear teclas e botoes |
| `servidor/desempenho.py` | Desempenho que aprende: o ARENA percebe o jogo pesado demais e deixa o |
| `servidor/diagnostico.py` | ARENA - Verificar e reparar |
| `servidor/driver_video.py` | O painel do driver da placa de video (AMD Software: Adrenalin Edition; o da Intel), lido pelo ARENA. |
| `servidor/equipamentos.py` | Equipamentos do ARENA: tudo o que o ARENA tem, o que falta e o botao que resolve (13/11/2026). |
| `servidor/exportar.py` | ARENA - exportar jogos para o cartao SD (ou pen drive), no computador. Pedido do Rafael (13/11/2026): "deve ter a |
| `servidor/gamepad_virtual.py` | ARENA - o celular como gamepad XInput (Xbox 360) VIRTUAL no Windows, para qualquer jogo (como o DroidJoy). |
| `servidor/graficos.py` | ARENA - Graficos, controles e partida a dois |
| `servidor/hardware.py` | ARENA - Identificacao da maquina |
| `servidor/identificador.py` | ARENA - Identificar o console pelo conteudo do arquivo |
| `servidor/indexador.py` | ARENA - Indexador de jogos |
| `servidor/integridade.py` | ARENA - zip de fliperama danificado. |
| `servidor/internet_archive.py` | Catalogo de jogos livres do Internet Archive. |
| `servidor/internet_de_casa.py` | A internet de casa serve para partida entre casas? (13/11/2026, pedido do Rafael: o ARENA confere sozinho.) |
| `servidor/janela_preta.py` | A janela preta do ARENA e o que fazer quando o servidor cai. |
| `servidor/java_do_arena.py` | ARENA - o Java que vem junto, para o emulador do Java ME (celular antigo). |
| `servidor/jeitos_de_abrir.py` | ARENA - os jeitos de abrir um console: o de fora, o original e o livre. |
| `servidor/jogadores.py` | Quantos jogadores cada JOGO aceita -- quem diz e' o professor. |
| `servidor/jogos_pc.py` | Jogos de PC no ARENA (12/11/2026): os jogos de computador, de qualquer sistema. |
| `servidor/lossless.py` | Lossless Scaling: o ARENA usa o programa de quem comprou. |
| `servidor/mfg.py` | MFG Super Motion: quadros a mais, criados entre os do jogo, pelo programa gratis da NODIX-TECH. |
| `servidor/motivo_do_erro.py` | ARENA - por que o jogo nao abriu, nas palavras do proprio emulador. |
| `servidor/navegadores.py` | Em que navegador a tela do ARENA abre (item 11 dos pedidos de 15/10/2026). |
| `servidor/nomes_arcade.py` | ARENA - o nome de verdade de um jogo de fliperama. |
| `servidor/painel_do_aparelho.py` | ARENA - o painel "Este celular" do ARENA do Android (Ajustes -> Maquina). |
| `servidor/partida.py` | ARENA - Por que a partida a dois nao conecta |
| `servidor/plataforma.py` | ARENA - em que sistema o ARENA esta rodando, e os nomes que mudam de um para |
| `servidor/pokketsx.py` | ARENA - o PokketSX: o PlayStation 1 com o PocketStation de verdade (so Windows). |
| `servidor/ponte_android.py` | ARENA - a conversa do servidor com o app do Android (item 14). |
| `servidor/ponte_sem_acento.py` | ARENA - a ponte sem acento: para o nucleo que nao abre arquivo de pasta com |
| `servidor/portas.py` | ARENA - as portas que o Windows reservou e que o ARENA precisa. |
| `servidor/processos.py` | ARENA - prioridade e economia de energia dos processos (Windows). |
| `servidor/quadros_dolphin.py` | Os 60 quadros de verdade no GameCube e no Wii: os codigos "60fps" que o proprio Dolphin traz. |
| `servidor/quadros_ps2.py` | Os 60 quadros de verdade no PS2: os patches "60 FPS" que o proprio PCSX2 traz. |
| `servidor/recomps.py` | Recomps: o jogo de console que virou programa de PC (12/11/2026). |
| `servidor/repasse_proprio.py` | O repasse proprio do ARENA (10/11/2026): partida entre casas diferentes sem a lista publica da internet. |
| `servidor/repasse_publico.py` | Partida entre casas pelo retransmissor publico do RetroArch, sem lista publica (13/11/2026). |
| `servidor/repetidos.py` | ARENA - os jogos repetidos (pedido do Rafael, 13/11/2026: "o ARENA deve ser capaz de identificar roms ou jogos |
| `servidor/toque_consoles.py` | ARENA - o controle de toque com a cara de cada console (Android). |
| `servidor/waydroid.py` | Os jogos de Android no ARENA do Linux, pelo Waydroid (13/11/2026). |
| `testes/abrir_dois_arenas.py` | Dois ARENAs isolados num computador so, para VER a tela do Jogar Junto. |
| `testes/abrir_para_teste_manual.py` | Multitap, Fase E (parte com o professor): abre um jogo com N jogadores |
| `testes/apertar_teclas.ps1` | Traz a janela de um processo para a frente e aperta teclas nela (para |
| `testes/celular_arena.py` | O ARENA que roda NO celular, pelo computador: abre o app, chama as rotas da API dele e abre jogos. |
| `testes/celular_mao.py` | A "mao" e os "olhos" no celular Android, pelo adb (depuracao USB ligada). |
| `testes/celular_pagina.py` | A "mao" DENTRO da tela do ARENA no celular: roda JavaScript na pagina do app e le o que ela mostra. |
| `testes/cliente_controle.py` | Um "celular de mentira" para os testes do controle remoto (servidor\\controle_remoto.py): faz o que a tela do |
| `testes/comparar_linhas_produto.py` | Fase 8 da auditoria: compara linhas de codigo DO PRODUTO entre dois commits. |
| `testes/controle_virtual_android.py` | Controles virtuais no celular Android: o que uma pessoa faria com o controle na mao. |
| `testes/controles_detectados.py` | Quais controles o RetroArch enxerga agora, e em qual porta. |
| `testes/copia_do_arena.py` | Uma COPIA do ARENA numa pasta temporaria, para os testes que abrem jogo |
| `testes/experiencia_sgsr_celular.py` | Experiencia (13/11/2026): o SGSR chega ao RetroArch do celular pelo preset automatico (global.slangp)? |
| `testes/firefox_bidi.py` | O Firefox sem janela, controlado pelo WebDriver BiDi (item 11, 17/10/2026). |
| `testes/foto_pcsx2_janela.ps1` | Add-Type -AssemblyName System.Windows.Forms, System.Drawing |
| `testes/foto_rpcs3.ps1` | Abre um jogo de PS3 no RPCS3 (sem a tela de lista) e tira fotos da tela |
| `testes/foto_tela.ps1` | Tira uma foto da tela principal. Uso (pwsh): -File testes |
| `testes/funcoes_js_mortas.py` | Auditoria 2, Fase 1: funcoes do app.js definidas e nunca usadas. |
| `testes/fuzz_rotas.py` | Fase 3 da auditoria: fuzz das rotas da API. |
| `testes/ids_da_tela.py` | Auditoria 2, Fase 1: os ids que o app.js procura existem no index.html? |
| `testes/inventario.py` | Inventario do ARENA lido direto do codigo (auditorias 2 e 3). |
| `testes/jogos_de_teste.py` | Acha um jogo de teste na pasta do console, mesmo dentro de subpasta. |
| `testes/limpeza.py` | Apagar de verdade as pastas temporarias dos testes. |
| `testes/linha_base.py` | Linha de base do ARENA: tamanho, linhas, abertura, parado, tela e portas. |
| `testes/linux/bateria.sh` | A bateria de testes do ARENA no Linux, dentro do conteiner (item 13 do |
| `testes/medidas_virtuais.py` | As medidas do item 15, iguais em todo sistema (o Windows de verdade, o |
| `testes/medir_cache_ps1.py` | Auditoria 2, Fase 2: o cache de video do PS1 (vulkan_pipelines.bin, ~50 MB |
| `testes/medir_controle_usb.py` | Liga o celular como controle PELO CABO USB (servidor\\controle_usb.py) e mede a ida e volta que a pagina informa. |
| `testes/medir_fundos.py` | Quanto o fundo animado pesa na tela parada, em cada jeito de mostrar. |
| `testes/medir_gravacoes_parado.py` | Quantas gravacoes em disco o ARENA faz parado (cartao SD e pen drive se gastam). |
| `testes/medir_mais_quadros.py` | Medida (11/11/2026): o que cada programa de quadros a mais entrega NESTA maquina, no PS2 do PCSX2. |
| `testes/medir_nativo.py` | Quanto custa cada pedido com o servidor nativo na frente (docs\MIGRACAO-RUST.md): o mesmo pedido direto no Python |
| `testes/medir_tela.ps1` | Revisao pos-auditoria: RAM da tela do ARENA e custo do fundo animado. |
| `testes/navegadores_de_teste.py` | Navegadores de teste (item 11 dos pedidos de 15/10/2026): o Chrome for |
| `testes/neogeo_bios_registro.py` | Neo Geo: o que o RetroArch/FBNeo diz da BIOS ao abrir um jogo. |
| `testes/pc_mao.py` | A "mao" e os "olhos" no computador (Windows), so com a biblioteca padrao (ctypes): foto da tela ou de uma janela, |
| `testes/porta_de_comando.py` | A porta dos comandos de rede do RetroArch nos testes (network_cmd_port). |
| `testes/protege_cfg.py` | Protege os arquivos DE VERDADE enquanto um teste abre um emulador. |
| `testes/proxy_rede_ruim.py` | Fase 4: simulador de rede ruim entre o hospedeiro e um convidado do |
| `testes/servir_controle_remoto.py` | Liga o controle remoto (servidor\\controle_remoto.py) SOZINHO, sem o resto do ARENA, para testar com o celular de |
| `testes/tela_sem_janela.py` | Fotos e conferencias da TELA do ARENA sem abrir janela nenhuma. |
| `testes/teste_60_dolphin.py` | O Dolphin liga um codigo por jogo pelo User\GameSettings\<ID>.ini? (11/11/2026) |
| `testes/teste_60_ps2_celular.py` | O PS2 a 60 quadros de verdade NO CELULAR (11/11/2026): o irmao do testes\teste_mais_quadros.py. |
| `testes/teste_abaixo_do_original.py` | Niveis ABAIXO do grafico original: leve e minimo ("bonecos de papelao"). |
| `testes/teste_abrir_todos.py` | Abre CADA jogo do catalogo que roda pelo RetroArch, sozinho, e confere: |
| `testes/teste_acervo_download_real.py` | Revisao pos-auditoria: download REAL do acervo, com internet. |
| `testes/teste_acervo_sha256.py` | Fase 3: confere que acervo.py recusa de verdade um download cujo |
| `testes/teste_acessibilidade_tela.py` | Acessibilidade da tela, conferida na tela de verdade (os dois temas). |
| `testes/teste_acesso_de_rede.py` | Fase 3, achado maior: confere que a lista ROTAS_REDE_EXTERNA de verdade |
| `testes/teste_adaptadores_sem_laco.py` | Nomes dos adaptadores de rede: o PowerShell nao pode ficar em laco. |
| `testes/teste_adaptadores_vpn.py` | Revisao pos-auditoria: classificacao de endereco pelo NOME do adaptador. |
| `testes/teste_alcas_sem_vazamento.py` | O servidor nao deixa alcas (handles) do Windows abertas a cada pedido. |
| `testes/teste_android.py` | O ARENA no Android, no emulador (item 14 do plano de 15/10/2026). |
| `testes/teste_android_estresse.py` | Estresse do ARENA no Android, no emulador (auditoria 4, Fase 1). |
| `testes/teste_arquivos_corrompidos.py` | Fase 6: config.json, controles.json e arena.db corrompidos de |
| `testes/teste_arrumar_jogos.py` | O botao "Arrumar" de ponta a ponta, com o Killer Instinct de verdade. |
| `testes/teste_atualizar_por_cima.py` | Atualizar copiando o pacote COMPLETO por cima, sem perder nada (22/10/2026). |
| `testes/teste_atualizar_versao_alunos.py` | A versao dos alunos em uso: montar recusa, --atualizar troca so o programa. |
| `testes/teste_backup_rodizio.py` | O rodizio da copia de seguranca mantem SO as 3 mais recentes, de verdade. |
| `testes/teste_barreiras_api.py` | Auditoria 2 (extra): o diagnostico de lentidao pela API do ARENA. |
| `testes/teste_barreiras_modo_restrito.py` | Auditoria 2: o diagnostico de lentidao funciona com o PowerShell em "modo |
| `testes/teste_biblioteca_busca.py` | Biblioteca online: busca pelo NOME e jogo baixado no console certo. |
| `testes/teste_biblioteca_livre.py` | A biblioteca de jogos livres pelo ARENA de verdade (15/10/2026): numa COPIA |
| `testes/teste_bios_consoles.py` | As BIOS que o organizador instala abrem os jogos de verdade? |
| `testes/teste_bios_organizador.py` | A pasta BIOS do ARENA funciona de ponta a ponta, com o servidor de verdade? |
| `testes/teste_caminho_comprido.py` | Revisao pos-auditoria: o VERIFICAR.bat avisa quando o caminho do save |
| `testes/teste_caminho_fora_no_cfg.py` | Revisao pos-auditoria: retroarch.cfg com caminho para FORA do ARENA. |
| `testes/teste_capas_miniaturas.py` | Miniaturas das capas: a lista abre leve, e a rota nova nao vira brecha. |
| `testes/teste_capas_todos_os_consoles.py` | Capas para os consoles que ainda nao tinham (pedido do Rafael, 02/10/2026). |
| `testes/teste_cenarios_sala.py` | Fase 4: cenarios reais de sala de aula, com RetroArch de verdade. |
| `testes/teste_cfg_sem_linha_repetida.py` | A correcao do retroarch.cfg nao acrescenta linha repetida a cada abertura. |
| `testes/teste_chaves_graficos.py` | Auditoria 2, Fase 2: toda chave de opcao que o graficos.json manda para um |
| `testes/teste_cheats_no_jogo.py` | O cheat cadastrado pela tela do ARENA chega ao jogo? E a gaveta "Saves e |
| `testes/teste_chromebook.py` | O ARENA no Chromebook: a versao do navegador (item 12 do plano de 15/10/2026). |
| `testes/teste_coletar_regua.py` | COLETAR.bat: a regua e' a dos tetos APROVADOS (MAQUINA-ALVO.md, secao 7). |
| `testes/teste_comecar_do_zero.py` | 'Comecar do zero' so apaga depois de uma copia de seguranca que deu certo. |
| `testes/teste_como_colocar.py` | Como colocar jogos: o guia de cada console diz a verdade? |
| `testes/teste_concorrencia.py` | Fase 3: 50 pedidos ao mesmo tempo, sem travar e sem corromper arquivo. |
| `testes/teste_consoles_livres.py` | Consoles livres: cada jogo de testes\jogos_livres abre no nucleo de |
| `testes/teste_continuar_pelo_arena.py` | Continuar de onde parou pelo ARENA de verdade (10/11/2026), com o RetroArch e um jogo livre de MSX. |
| `testes/teste_dados_tortos.py` | Arquivos de dados\ com JSON valido mas de FORMATO errado nao derrubam nada. |
| `testes/teste_descanso_do_fundo.py` | Descanso do fundo animado (11/11/2026): no "Automatico", com a tela parada ha 3 minutos, o fundo para; no |
| `testes/teste_descoberta_30_maquinas.py` | Fase 4: descoberta de colegas com muitos aparelhos -- simula 30 |
| `testes/teste_descoberta_pacote_torto.py` | Descoberta de colegas: um pacote torto nao pode matar quem escuta, e a |
| `testes/teste_descoberta_rede_fechada.py` | A descoberta de colegas so escuta a rede quando deve (achado de |
| `testes/teste_disco_amostras.py` | Teste de velocidade do disco na abertura: so insiste perto da divisa. |
| `testes/teste_disco_cheio.py` | Revisao pos-auditoria: disco cheio no meio de uma gravacao. |
| `testes/teste_dns_rebinding.py` | Fase 8: protecao contra DNS rebinding. |
| `testes/teste_dolphin_config.py` | Dolphin (GameCube e Wii): o ARENA escreve a imagem, nao so os controles? |
| `testes/teste_dreampotato_pelo_arena.py` | O DreamPotato pelo ARENA de verdade (10/11/2026): o VMU do Dreamcast numa janela a parte, aberto JUNTO com o jogo e |
| `testes/teste_emuladores_de_fora.py` | Fase 5 da auditoria 3: os consoles dos emuladores de fora (GameCube e |
| `testes/teste_estresse_catalogo.py` | Fase 2 da auditoria: teste de estresse do catalogo (5.000 jogos falsos). |
| `testes/teste_fase7.py` | Fase 7: conquistas com varios jogadores (bug do sorted em sqlite3.Row) e |
| `testes/teste_fat32_arquivo_grande.py` | Fase 6: confere a deteccao de FAT32 + arquivo maior que 4GB no |
| `testes/teste_filtro_de_tela.py` | Escala da tela (o filtro que estica o jogo ate a tela): chega de verdade |
| `testes/teste_fliperama_nomes.py` | Fliperama reconhecido pelo nome, avisos do jogo e identificador sem chute. |
| `testes/teste_fundos_animados.py` | Fundos da tela (ceu e campo): sempre aparecem; so se mexem quando devem. |
| `testes/teste_imagem_ps1.py` | Qual opcao de imagem do SwanStation quebra o CTR (cores trocadas, texto |
| `testes/teste_internet_archive_download.py` | Fase 3: confere as correcoes em internet_archive.instalar(): |
| `testes/teste_internet_ruim.py` | Internet ruim: as funcoes online falham com frase clara, rapido, sem |
| `testes/teste_java_me_pelo_arena.py` | Java ME pelo ARENA de verdade (15/10/2026): o caminho inteiro, como o aluno |
| `testes/teste_jeito_dreamcast.py` | Os jeitos de abrir do Dreamcast pelo ARENA de verdade (16/10/2026): com a |
| `testes/teste_jeitos_pelo_arena.py` | Os jeitos de abrir pelo ARENA de verdade (pedido do Rafael, 15/10/2026): |
| `testes/teste_jogar_junto_pc_celular.py` | Jogar Junto ENTRE VERSOES: o celular (ARENA do Android) hospeda e o computador (RetroArch do Windows) entra, no mesmo |
| `testes/teste_kof2002_convertido.py` | O KOF 2002 convertido abre no FBNeo, com o nome certo na lista. |
| `testes/teste_linux.py` | O ARENA de verdade no Linux, num conteiner (item 13 do plano de 15/10/2026). |
| `testes/teste_lista_partidas.js` | Confere a logica da lista "Entrar na partida do amigo" (launcherpp.js) |
| `testes/teste_local_4_jogadores.py` | Fase 4: multiplayer local (GoldenEye 007, N64) -- confere que a |
| `testes/teste_longa_duracao.py` | Fase 3: teste de longa duracao acelerado. |
| `testes/teste_mais_quadros.py` | Mais quadros de verdade (11/11/2026): o patch de 60 quadros do PS2 e o motor do MFG Super Motion. |
| `testes/teste_mala_validacao.py` | Fase 3: confere a correcao do /api/mala -- achado real de escrita em |
| `testes/teste_matriz_consoles.py` | Fase 5 (auditoria 3): matriz de jogos -- um jogo de CADA console que roda |
| `testes/teste_matriz_jogos.py` | Fase 5: matriz de jogos -- para cada console com nucleo nativo do |
| `testes/teste_matriz_multitap.py` | Multitap, Fase E: matriz por console com os jogos da pasta. |
| `testes/teste_motivo_fliperama.py` | Por que o fliperama nao abriu -- com o MAME e o FBNeo DE VERDADE. |
| `testes/teste_multitap_5_jogadores_arena.py` | Multitap, Fase D (teste 2): 1 hospedeiro + 4 convidados no mesmo |
| `testes/teste_multitap_opcao_nucleo_real.py` | Multitap, Fase B: o RetroArch de verdade obedece a COPIA das opcoes de |
| `testes/teste_multitap_por_console.py` | Multitap, Fase D (teste 1): para cada console do mapa, o arquivo da |
| `testes/teste_multitap_regra_de_ouro.py` | Multitap, Fase B: a regra de ouro. |
| `testes/teste_nativo.py` | O servidor nativo (Rust, nativo\) na frente do Python, numa COPIA do ARENA (docs\MIGRACAO-RUST.md, etapa R1). |
| `testes/teste_navegadores.py` | A tela do ARENA em cada navegador: funciona igual e quanto pesa (item 11). |
| `testes/teste_netplay_5_jogadores.py` | Fase 4: "Jogar Junto" com 5 jogadores (Multitap) -- Super Bomberman 4 |
| `testes/teste_netplay_isolamento.py` | Teste isolado: host + SO o jogador 5 (pula 2,3,4), pra saber se o |
| `testes/teste_netplay_sexto_jogador.py` | Jogar Junto: o SEXTO jogador tentando entrar numa partida de 5. |
| `testes/teste_opcoes_nucleo_ponta_a_ponta.py` | Revisao pos-auditoria: o ajuste de imagem do ARENA chega ao nucleo? |
| `testes/teste_orcamentos_modo_alvo.py` | Teste que REPROVA: os orcamentos do notebook-alvo, medidos no modo alvo. |
| `testes/teste_papel_de_parede.py` | Testa o papel de parede do ARENA (ferramentas\papel_de_parede.py). |
| `testes/teste_partida_aparece.py` | Jogar Junto: a partida hospedada pelo amigo APARECE para o convidado? |
| `testes/teste_partida_colega.py` | Fase 8: o PARTIDA.bat ainda confere a versao e o codigo do aparelho do |
| `testes/teste_partida_testar_timing.py` | Fase 3: mede o tempo real de /api/partida/testar com endereco invalido |
| `testes/teste_pasta_somente_leitura.py` | Fase 6: dados\\config.json marcado como somente-leitura (Windows) -- |
| `testes/teste_pasta_system_pelo_arena.py` | O N64 e o VICE numa pasta com acento, pelo ARENA de verdade (achado da |
| `testes/teste_pcsx2_bissecao.py` | Qual parte da configuracao do ARENA faz o PCSX2 ficar em "Velocidade 0%"? |
| `testes/teste_pcsx2_inicia.py` | O PS2 chega a rodar o jogo com a configuracao que o ARENA escreve? |
| `testes/teste_pcsx2_motor.py` | PCSX2 (PS2): motor de video escolhido pela tela do ARENA. |
| `testes/teste_pcsx2_placa.py` | PCSX2 (PS2): imagem pela placa de video -- integrada fica leve. |
| `testes/teste_pcsx2_portatil.py` | O PCSX2 usa a pasta do ARENA (modo portatil) e nao Documentos? |
| `testes/teste_pcsx2_seguro.py` | PCSX2 sem configuracao que "pode quebrar a renderizacao". |
| `testes/teste_perfil_apelido.py` | Perfil (tarefa 6): gaveta propria com "Meu perfil" e "Amigos", e o |
| `testes/teste_pocketstation_pelo_arena.py` | O console PocketStation pelo ARENA de verdade (10/11/2026), com um minijogo de verdade: o nucleo Pokket abre o jogo, |
| `testes/teste_pokketsx_pelo_arena.py` | O PokketSX pelo ARENA de verdade (24/10/2026): o PlayStation 1 com o PocketStation ligado, como UM JEITO A MAIS de |
| `testes/teste_procurar_em_outra_pasta.py` | Procurar jogos e BIOS numa pasta escolhida, pelo ARENA de verdade (10/11/2026). |
| `testes/teste_ps2_sem_bios.py` | PS2 sem BIOS: o ARENA avisa antes, e o cartao fica amarelo. |
| `testes/teste_ps2_todos_os_jogos.py` | Fase 5 da auditoria 3: o PS2 com os jogos que estao na pasta e o seletor |
| `testes/teste_ps3_sem_firmware.py` | Revisao pos-auditoria: jogo de PS3 sem o firmware no RPCS3. |
| `testes/teste_psp_pulo_de_quadros.py` | PSP no "Grafico original": pulo de quadros automatico chega ao nucleo. |
| `testes/teste_qual_opcao_de_nucleo_vale.py` | Revisao pos-auditoria: o RetroArch usa as opcoes de nucleo que o ARENA |
| `testes/teste_quebrar_api.py` | Tentando QUEBRAR a API do ARENA (pedido do Rafael, 01/10/2026). |
| `testes/teste_queda_no_meio_da_gravacao.py` | Fase 6: mata o processo NO MEIO da gravacao de config/banco e confere |
| `testes/teste_rede_ruim.py` | Fase 4: o Jogar Junto (SNES, Super Bomberman 4) passando pelo simulador |
| `testes/teste_rede_sem_reabrir.py` | Revisao pos-auditoria (aprovado pelo Rafael): "Aceitar conexoes da rede |
| `testes/teste_repasse_proprio_pelo_arena.py` | Estamos em casas diferentes" pelo ARENA de verdade, com o repasse proprio (10/11/2026). |
| `testes/teste_repasse_proprio_retroarch.py` | Partida entre casas pelo REPASSE PROPRIO, com dois RetroArch de verdade (10/11/2026). |
| `testes/teste_repasse_publico_retroarch.py` | Partida entre casas pelo RETRANSMISSOR PUBLICO do RetroArch, com dois RetroArch de verdade (13/11/2026). |
| `testes/teste_rpcs3_controles.py` | O RPCS3 aceita os controles que o ARENA escreve? |
| `testes/teste_satellaview_aviso.py` | Jogo de Satellaview sem a BIOS BS-X: o cartao avisa antes de abrir. |
| `testes/teste_servidor_que_cai.py` | O servidor que caia ou travava (pedido do Rafael, 02/10/2026). |
| `testes/teste_sinc_migracao_e_lotes.py` | Revisao pos-auditoria: a troca da marca de sincronizacao (data -> numero |
| `testes/teste_sinc_sem_relogio.py` | Revisao pos-auditoria: a sincronizacao nao pode depender do relogio. |
| `testes/teste_sistemas_virtuais.py` | Os testes do ARENA nos sistemas virtuais, com numeros e descontando a |
| `testes/teste_tela_4k.py` | Degrau "tela 4K": com placa dedicada e tela de 4K, os 3D leves sobem. |
| `testes/teste_tela_motivo.py` | A tela conta por que o jogo nao abriu, e de onde vem o numero de jogadores. |
| `testes/teste_tela_responde_indexando.py` | A tela continua respondendo enquanto o ARENA rele 5.000 jogos. |
| `testes/teste_temp_esparso.py` | O verificador conta o que os temporarios OCUPAM, nao o tamanho de fachada. |
| `testes/teste_travessia_capa.py` | Fase 3: confere de verdade se /api/capa recusa sair da pasta permitida. |
| `testes/teste_ultra_promessas.py` | O ultra desempenho faz o que promete? Conferido de FORA, pelo Windows. |
| `testes/teste_varios_discos.py` | Jogo de varios discos vira um cartao so e abre por uma lista .m3u. |
| `testes/teste_ver_animacao.py` | O botao "Visualizar animacao" (pedido do Rafael, 12/10/2026): esconde a tela |
| `testes/teste_verificador_arquivos.py` | Auditoria 2: o VERIFICAR.bat acusa a falta de um modulo sem o qual o |
| `testes/teste_versao_web.py` | A versao web do ARENA (a da internet, GitHub Pages) num celular -- auditoria 4. |
| `testes/teste_vulkan_de_verdade.py` | Motor automatico: Vulkan so quando o Vulkan enxerga uma placa de verdade. |
| `testes/teste_windows_32_bits.py` | Fase 6 (auditoria 3): o ARENA.bat percebe o Windows de 32 bits ANTES de |
| `testes/teste_xenia_abre.py` | O jogo de Xbox 360 chega a rodar no Xenia? (isolar travas por eliminacao) |
| `testes/teste_zip_danificado.py` | Zip de fliperama danificado: o ARENA descobre e avisa. |
| `testes/textos_sem_acento.py` | Auditoria 2, Fase 7: frases que o servidor manda para a TELA do aluno e |
| `testes/varredura_auditoria3.py` | Auditoria 3, Fase 1: varredura de codigo morto e de codigo errado. |
| `testes/varredura_fase1.py` | Fase 1 da auditoria: varredura de codigo morto e problemas conhecidos. |
| `testes/varredura_fase2_css.py` | Fase 2 da auditoria: candidatos a CSS nao usado. |

## carro-diag

| Script | O que faz |
|---|---|
| `ferramentas/identificar_cabo.ps1` | Diz qual chip veio no cabo KKL e em qual porta COM ele ficou. Só lê (Get-PnpDevice); não instala nem muda nada. |
| `ferramentas/primeiro_teste.ps1` | Primeiro teste no carro pelo PC/notebook: SÓ LEITURA, com o kw1281test conferido (terceiros\kw1281test). |

## hermes-trabalho

| Script | O que faz |
|---|---|
| `android-embeeded/celular.cmd` | Porta do Hermes para o celular: so leitura e manutencao reversivel (ver celular.ps1 e AGENTS.md). Sem argumento mostra a ajuda. |
| `android-embeeded/celular.ps1` | Porta do Hermes para o celular (liberada pelo Rafael em 28/10/2026): SO leitura e manutencao reversivel, sempre pelos scripts do projeto. |
| `android-embeeded/hermes-automatico.cmd` | Abre o Hermes e ja manda executar todos os pedidos pendentes de entrada\ (ROTINA.txt). Equivale a: iniciar-hermes.cmd -Auto |
| `android-embeeded/ia-celular.cmd` | Porta do Hermes para a IA pequena do celular (Qwen2.5 0,5B no Termux, via cabo USB). So texto: pergunta -> resposta. |
| `android-embeeded/iniciar-hermes.cmd` | Abre o Hermes com as travas do projeto (ver iniciar-hermes.ps1). Parametros: -Yolo  -SoVerificar |
| `android-embeeded/iniciar-hermes.ps1` | Inicia o Hermes nesta pasta isolada, com as travas ligadas. Padrao: SEM --yolo. |
| `android-embeeded/navegador.cmd` | Porta do Hermes para o navegador de teste do PC (so paginas publicas; titulo e texto, depois de rodar o JavaScript). |
| `android-embeeded/saida/scripts/nuvem-iniciar.cmd` | chcp 65001 >nul |
| `android-embeeded/scripts/ajustes-script.py` | Script de persistência — Ajustes de desenvolvedor pós-reboot (Android 12) |

## ordoc

| Script | O que faz |
|---|---|
| `SINCRONIZAR.bat` | Ordoc - sincronizar com o GitHub PRIVADO (RafaParise/ordoc). Mesmo modelo do ARENA: |
| `SINCRONIZAR.sh` | Ordoc - sincronizar com o GitHub PRIVADO (RafaParise/ordoc): a versão Linux do SINCRONIZAR.bat (30/11/2026). |
| `crates/ia-nucleo/src/error.rs` | Erros do núcleo de IA. |
| `crates/ia-nucleo/src/esquema.rs` | Saída presa a um esquema: o motor recebe o JSON Schema (`response_format` json_schema) e a resposta é |
| `crates/ia-nucleo/src/higiene.rs` | Higienização de texto antes de qualquer motor online e antes de gravar memória (desenho, seção 7). |
| `crates/ia-nucleo/src/lib.rs` | ia-nucleo: núcleo genérico de IA do Ordoc e do Univo (docs/desenho-ordoc-ia.md, seção 4). |
| `crates/ia-nucleo/src/licao.rs` | Lição aprendida: `Licao` <-> linha "ERRO: ... / CERTO: ..." (o mesmo formato das lições do Hermes/Qwen). |
| `crates/ia-nucleo/src/memoria.rs` | Memória da IA (desenho, seção 5.2): tabelas `ia_receitas`, `ia_textos`, `ia_licoes` (as três com FTS5), |
| `crates/ia-nucleo/src/motor.rs` | Motores de geração: a trait `Motor`, o `MotorOpenAiCompat` (qualquer servidor com |
| `crates/ia-nucleo/src/receita.rs` | Formato da receita (desenho, seções 4 e 6) e importação de uma pasta de receitas `.md`. |
| `crates/ia-nucleo/src/roteador.rs` | Roteamento online/offline (desenho, seção 4.1). |
| `crates/ordoc-coleta/src/atribuicao.rs` | Atalhos da atribuição de aulas na SED (pedido de 24/11/2026): o Ordoc lê do menu da SED os itens de atribuição, |
| `crates/ordoc-coleta/src/avaliacao.rs` | Avaliação de Desempenho da SED (o "farol" do professor: Diário de Classe, Formação, Metas, Avaliação dos |
| `crates/ordoc-coleta/src/bonus.rs` | Bonificação por Resultados na SED (P6, 24/11/2026): o ciclo e as atribuições com meta do professor, lidos de |
| `crates/ordoc-coleta/src/caixa.rs` | Caixa do Outlook (@professor) na web: a lista visível (receita `email-acompanhar-caixa`). |
| `crates/ordoc-coleta/src/contracheques.rs` | Contracheques do SOU SP (P6, 24/11/2026): quais meses estão disponíveis em "Meus contracheques" e quais faltam |
| `crates/ordoc-coleta/src/diario.rs` | Diário de Classe do professor (Sala do Futuro Professor, `saladofuturoprofessor...`): frequência e registro de |
| `crates/ordoc-coleta/src/documentacao.rs` | Pasta da escola no OneDrive/Teams da SEDUC (receita `documentacao-escola-avaliacao`): os CAMINHOS dos arquivos |
| `crates/ordoc-coleta/src/efape.rs` | Semanas da jornada de formação no AVA-EFAPE (receita `efape-progresso-e-semanas`). |
| `crates/ordoc-coleta/src/ep.rs` | Tarefas da Educação Profissional com envio esperando avaliação (receita `ep-mapa-e-entregas`, passos 1 a 3). |
| `crates/ordoc-coleta/src/ep_correcao.rs` | Correção da EP DENTRO do app: envios de uma tarefa (texto, documento e imagem para o professor ver). |
| `crates/ordoc-coleta/src/ep_pacote.rs` | O pacote de UMA aula da plataforma EP dentro do app (pedido de 18/11/2026: "o app deve saber pegar os materiais |
| `crates/ordoc-coleta/src/erro.rs` | Erros da coleta. As mensagens vão para a tela: nunca levam o conteúdo da página. |
| `crates/ordoc-coleta/src/falasp.rs` | Protocolos do Fala.SP na "Minha área" (receita `falasp-acompanhar-protocolos`, passos 1 a 3). |
| `crates/ordoc-coleta/src/lib.rs` | Coleta dos portais para a tela do Ordoc (botão "Atualizar"). |
| `crates/ordoc-coleta/src/moodle.rs` | Chamada de serviço do Moodle (EP e AVA-EFAPE) pela sessão da aba: `scripts/moodle_servico.js`. |
| `crates/ordoc-coleta/src/multiplica.rs` | Situação da pesquisa de cada pauta do Multiplica SP (SED > EFAPE > Programa Multiplica SP > Pesquisa). |
| `crates/ordoc-coleta/src/pei.rs` | PEI da pasta da escola (OneDrive/Teams da SEDUC) -> qual versão do registro adaptado (A, B ou C) sugerir para |
| `crates/ordoc-coleta/src/portal_alunos.rs` | Painel do aluno: lê, na aba logada da plataforma EP, a situação de cada aluno em cada disciplina (script |
| `crates/ordoc-coleta/src/presente.rs` | Calendário do Professor Presente (receita `professor-presente-diagnostico`, passo 1): a cor de cada dia do mês. |
| `crates/ordoc-coleta/src/reunioes.rs` | Reuniões da semana no calendário do Outlook (@professor) na web, para a tela Outlook mostrar as do Teams com o botão |
| `crates/ordoc-coleta/src/tarefasp.rs` | Tarefa SP (Gerenciador de Atividades da Sala do Futuro, `cmsp.ip.tv`): o que o professor publicou e o que falta |
| `crates/ordoc-coleta/src/tarefasp_correcao.rs` | Correção do Tarefa SP DENTRO do app (pedido de 16/11/2026: tocar na atividade e já ver a resposta, com "IA |
| `crates/ordoc-core/examples/aula_eventual.rs` | Aula de última hora do escopo oficial: `cargo run -p ordoc-core --example aula_eventual -- COMPONENTE [AAAA-MM-DD] [aula]` |
| `crates/ordoc-core/examples/painel.rs` | Painel "o que falta para ficar 100%" a partir de um JSON local (fora do git). |
| `crates/ordoc-core/examples/planos_apoio.rs` | Gera os planos de recuperação e de compensação de ausências (Markdown) numa pasta: |
| `crates/ordoc-core/examples/registro.rs` | Mostra o registro de aula que o Ordoc monta para uma aula do escopo-sequência (texto público da SEDUC; sem dado de |
| `crates/ordoc-core/src/alert_rules.rs` | Motor de alertas locais (`alert-rules` no CLAUDE.md): cruza a frequência do Diário de Classe com |
| `crates/ordoc-core/src/atalhos.rs` | Atalhos da IA por tela (pedido do Rafael, 27/11/2026: "a IA realizar ações referentes àquela tela ou aba"). A |
| `crates/ordoc-core/src/chamada.rs` | Replicar a chamada do dia: o professor fez a chamada em UMA aula da turma e as outras aulas da mesma turma no |
| `crates/ordoc-core/src/concursos.rs` | Concursos que o professor acompanha ("Vou me inscrever"): estado da inscrição, prazos (inscrição, boleto, |
| `crates/ordoc-core/src/conector.rs` | Padrão Adapter: cada plataforma externa (DC, Sala do Futuro, BI) entra no Ordoc por um conector |
| `crates/ordoc-core/src/desempenho.rs` | Desempenho do aluno: síntese bimestral, discrepâncias, frequência, risco de reprovação e o |
| `crates/ordoc-core/src/documentacao.rs` | Documentação do professor na pasta da escola (OneDrive/Teams da SEDUC): para cada turma, componente e semana |
| `crates/ordoc-core/src/error.rs` | Erros de validação do domínio (modelos canônicos, telemetria e regras de alerta). |
| `crates/ordoc-core/src/escopo.rs` | Escopo-sequência oficial 2026 do técnico em Desenvolvimento de Sistemas (texto público da SEDUC, copiado sem |
| `crates/ordoc-core/src/lib.rs` | ordoc-core: o domínio do Ordoc. |
| `crates/ordoc-core/src/modelos.rs` | Modelos canônicos unificados: a forma única que o Ordoc usa para Diário de Classe (DC), |
| `crates/ordoc-core/src/pei.rs` | PEI (Plano Educacional Individualizado) -> qual versão do REGISTRO ADAPTADO entregar a cada estudante. |
| `crates/ordoc-core/src/planos_apoio.rs` | Planos de RECUPERAÇÃO e de COMPENSAÇÃO DE AUSÊNCIAS por componente e bimestre (25/11/2026), montados só com o |
| `crates/ordoc-core/src/plataformas.rs` | Plataformas educacionais da SEDUC e para quem elas servem (pedido do Rafael, 27/11/2026: "o Ordoc deve saber pelas |
| `crates/ordoc-core/src/portal_aluno.rs` | Painel do aluno: tudo o que ele fez e o que falta nas plataformas, por matéria e por número do registro de |
| `crates/ordoc-core/src/presenca_professor.rs` | Presença do professor (Professor Presente da SED), calculada a partir do Diário de Classe. |
| `crates/ordoc-core/src/registro_aula.rs` | Registro de aula gerado pelo Ordoc, no modelo que o professor usa no Diário de Classe: a aula oficial da semana |
| `crates/ordoc-core/src/relatorio_aluno.rs` | Relatório de acompanhamento de UM estudante (pedido do professor em 17/11/2026: "um relatório sobre tudo o que |
| `crates/ordoc-core/src/relatorio_turma.rs` | Relatório do ano por turma (pedido do Rafael em 25/11/2026: "não deixar eles reprovarem de faltas ou notas"): |
| `crates/ordoc-core/src/situacao_funcional.rs` | Situação funcional do professor: o painel do que falta para ele ficar 100% regularizado. |
| `crates/ordoc-core/src/visao.rs` | Contrato entre o back (comandos Tauri) e a interface (Leptos/WASM): dados já prontos para mostrar. |
| `crates/ordoc-crypto/src/cipher.rs` | aead::{Aead, AeadCore, KeyInit, OsRng, Payload}, |
| `crates/ordoc-crypto/src/error.rs` | [derive(Debug, Error)] |
| `crates/ordoc-crypto/src/keys.rs` | pub const MASTER_KEY_LEN: usize = 32; |
| `crates/ordoc-crypto/src/lib.rs` | pub mod cipher; |
| `crates/ordoc-crypto/src/portal.rs` | Painel do aluno por link cifrado (pedido do professor em 16/11/2026, opção "link cifrado"). |
| `crates/ordoc-crypto/src/sqlcipher.rs` | error::{CryptoError, Result}, |
| `crates/ordoc-crypto/src/vault.rs` | error::{CryptoError, Result}, |
| `crates/ordoc-extract/examples/aulas_pagas.rs` | Lista as aulas pagas de contracheques do SOU SP (PDF), sem mostrar valores em R$. |
| `crates/ordoc-extract/src/client.rs` | clock::DefaultClock, |
| `crates/ordoc-extract/src/efape.rs` | Parsers puros (sem rede) do **AVA-EFAPE** (Moodle de formação da SEDUC-SP), na conta do |
| `crates/ordoc-extract/src/email_resposta.rs` | Parsers puros (sem rede) da LISTA de mensagens do **Outlook web** e do **Gmail**, e o detector |
| `crates/ordoc-extract/src/ep_moodle.rs` | Parsers puros (sem rede) da plataforma **Educação Profissional Paulista** (Moodle 4) dos |
| `crates/ordoc-extract/src/error.rs` | [derive(Debug, Error)] |
| `crates/ordoc-extract/src/falasp.rs` | Parsers puros (sem rede) do **Fala.SP** (`fala.sp.gov.br`, ouvidoria do Estado), na conta do |
| `crates/ordoc-extract/src/formulario.rs` | Oportunidade que chega por LINK (WhatsApp, e-mail): formulário público do Google (cadastro de interesse, |
| `crates/ordoc-extract/src/html_util.rs` | Utilitários internos dos parsers de HTML (puros, sem rede). |
| `crates/ordoc-extract/src/lib.rs` | pub mod client; |
| `crates/ordoc-extract/src/oportunidades.rs` | Oportunidades para o professor em páginas PÚBLICAS do Estado de SP (sem login, sem dado pessoal): |
| `crates/ordoc-extract/src/parsers.rs` | [derive(Debug, Clone, Serialize, Deserialize)] |
| `crates/ordoc-extract/src/sdf_relatorio.rs` | Parser puro (sem rede) do relatório **"Frequência e Registro de Aulas"** da Sala do |
| `crates/ordoc-extract/src/sed_avaliacao.rs` | Parser puro (sem rede) do **"Painel de Resultados - Avaliação de Desempenho"** da SED |
| `crates/ordoc-extract/src/sed_bonus.rs` | Parser puro (sem rede) da página **"Consultar Metas por Docente"** da Bonificação por |
| `crates/ordoc-extract/src/sed_presente.rs` | Parsers puros (sem rede) do **Professor Presente** da SED. |
| `crates/ordoc-extract/src/sousp.rs` | Parser puro (sem rede) da página **"Meus contracheques"** do SOU SP |
| `crates/ordoc-extract/src/sousp_holerite.rs` | Leitura (sem rede) do **contracheque em PDF** do SOU SP (professor contratado SEDUC-SP). |
| `crates/ordoc-extract/src/vault.rs` | collections::HashMap, |
| `crates/ordoc-ia/src/avaliacao.rs` | IA ajuda a avaliar": sugere nota e comentário para o envio de um aluno (texto, OCR de foto, PDF, docx, link) |
| `crates/ordoc-ia/src/cadastro.rs` | Cadastros em formulário (fase 3 da IA em toda tela, 27/11/2026; teste real do Rafael: aplicador de provas sem |
| `crates/ordoc-ia/src/canva.rs` | Canva Educação (26/11/2026): o que a IA do Ordoc sabe fazer com o Canva. |
| `crates/ordoc-ia/src/confirmacao.rs` | O "sim" do professor (regra 7 da seção 5 do CLAUDE.md): toda escrita em portal passa por aqui, uma por |
| `crates/ordoc-ia/src/conhecimento.rs` | Conhecimento do próprio Ordoc para a IA consultar antes de responder (busca + contexto, sem treino). |
| `crates/ordoc-ia/src/duvidas.rs` | Dúvidas do professor (intenção `perguntar`): a IA do Ordoc responde em texto, online quando há motor de pé |
| `crates/ordoc-ia/src/error.rs` | Erros da IA do Ordoc. |
| `crates/ordoc-ia/src/executor.rs` | Executor de receitas (docs/desenho-ordoc-ia.md, seção 5.3) sobre o [`NavegadorPortal`]. |
| `crates/ordoc-ia/src/intencao.rs` | Intenções do pedido (desenho, seção 3.1) e o classificador da seção 4.2. |
| `crates/ordoc-ia/src/lib.rs` | pub mod confirmacao; |
| `crates/ordoc-ia/src/normas.rs` | Normas (desenho, seção 5): a IA só cita norma da tabela, e só a que tem fonte pública (https). |
| `crates/ordoc-ia/src/ponte.rs` | Ponte com outros apps (o Univo), seção 3.1 do docs/desenho-ordoc-ia.md. |
| `crates/ordoc-ia/src/ponte_pipe.rs` | Protocolo do pipe nomeado da ponte (Windows: `\\.\pipe\ordoc-ponte`), seção 3.1 do docs/desenho-ordoc-ia.md. |
| `crates/ordoc-ia/src/preenchimento.rs` | Assistente de preenchimento (pedido do professor em 16/11/2026): para qualquer recurso (réplica, chamado, |
| `crates/ordoc-ia/src/replicas.rs` | Réplicas R1..R7 (docs/receitas/textos/replicas-gerais.md, embutido no binário). |
| `crates/ordoc-ia/src/textos.rs` | Modelos de texto de `docs/receitas/textos` com marcadores (`[ALUNO]`, `[PROTOCOLO]`, `[DATA]`...) e |
| `crates/ordoc-ia/src/tutor.rs` | Tutor das perguntas da EFAPE (pedido do Rafael, 15/11 e 20/11/2026): para cada pergunta do vídeo interativo, a |
| `crates/ordoc-infra/src/error.rs` | [derive(Debug, Error)] |
| `crates/ordoc-infra/src/lib.rs` | pub mod error; |
| `crates/ordoc-infra/src/manifest.rs` | Papel de cada nó na topologia do Bancada-Sync (PC principal, Android embarcado, nó LAN). |
| `crates/ordoc-infra/src/provisioner.rs` | error::{InfraError, Result}, |
| `crates/ordoc-infra/src/switch_lab.rs` | Perfis do switch da LAN2 (`internal2`, 10.0.30.0/24) da bancada e o gerador das políticas |
| `crates/ordoc-infra/src/telemetry.rs` | error::{InfraError, Result}, |
| `crates/ordoc-portais/scripts/baixar_base64.js` | Baixa um arquivo DENTRO da sessão da página (fetch same-origin com os cookies dela) e devolve em base64. |
| `crates/ordoc-portais/scripts/diario_cartao.js` | Diário do professor: na lista de turmas da página (Frequência ou Registro de Aulas), abre o cartão da turma e |
| `crates/ordoc-portais/scripts/diario_escola.js` | Diário do professor (saladofuturoprofessor.educacao.sp.gov.br): escolhe o PERFIL (Professor / Professor Eventual) e a |
| `crates/ordoc-portais/scripts/diario_frequencia.js` | Diário do professor, "Lançamento de Frequências" com o cartão da turma aberto. Nome de estudante só volta na ação |
| `crates/ordoc-portais/scripts/diario_registro.js` | Diário do professor, "Registro de Aulas" com o cartão da turma aberto. Sem dado de estudante. |
| `crates/ordoc-portais/scripts/efape_pip.js` | Janela flutuante (Picture-in-Picture) do vídeo de uma atividade mod_interactivevideo do AVA-EFAPE, SEM trocar |
| `crates/ordoc-portais/scripts/ep_correcao_coletar.js` | Educação Profissional (Moodle), página logada da plataforma: lê os envios de UMA tarefa (assign) para a tela |
| `crates/ordoc-portais/scripts/ep_correcao_lancar.js` | Educação Profissional: lança nota, comentário e "permitir outro envio" numa tarefa (assign), pelo mesmo caminho do |
| `crates/ordoc-portais/scripts/ep_correcao_midia.js` | Educação Profissional: entrega UMA imagem guardada na memória da página pelo ep_correcao_coletar, para a tela |
| `crates/ordoc-portais/scripts/ep_pacote_semana.js` | Plataforma EP (Moodle): o "pacote" de UMA aula, para tudo falar a mesma língua (pedido do professor, 18/11/2026): |
| `crates/ordoc-portais/scripts/ep_portal_alunos.js` | Plataforma EP (Moodle): situação de CADA aluno numa disciplina, para o Painel do aluno (link cifrado). |
| `crates/ordoc-portais/scripts/formulario_ler.js` | Formulário aberto no navegador do Ordoc (Google Forms; outro site: rótulos <label>). SOMENTE LEITURA: devolve as |
| `crates/ordoc-portais/scripts/formulario_preencher.js` | Preenche o formulário aberto (mesma ordem de formulario_ler.js) com os valores que o PROFESSOR conferiu. |
| `crates/ordoc-portais/scripts/h5p_conteudo.js` | Conteúdo de uma atividade H5P (h5pactivity) do Moodle: abre a atividade pela sessão do professor, acha o |
| `crates/ordoc-portais/scripts/moodle_progresso.js` | Progresso oficial (%) dos cursos do professor no Moodle, pelo mesmo serviço do painel |
| `crates/ordoc-portais/scripts/moodle_servico.js` | Chama um serviço web do Moodle pela sessão da página (o mesmo /lib/ajax/service.php que o painel usa). |
| `crates/ordoc-portais/scripts/multiplica_pesquisas.js` | Situação da pesquisa de cada pauta do Multiplica SP na SED (EfapeMultiplicaSP/EfapePesquisaNps/Index). |
| `crates/ordoc-portais/scripts/nuvem_baixar.js` | OneDrive/Teams da SEDUC (aba seducsp-my.sharepoint.com): baixa UM arquivo de uma pasta compartilhada, com a sessão |
| `crates/ordoc-portais/scripts/nuvem_compartilhados.js` | OneDrive da SEDUC (aba seducsp-my.sharepoint.com): os itens "Compartilhados comigo" pela API do próprio OneDrive |
| `crates/ordoc-portais/scripts/nuvem_enviar.js` | Envia UM arquivo para uma pasta do OneDrive/Teams da SEDUC pela API REST do SharePoint (a mesma da página web), |
| `crates/ordoc-portais/scripts/nuvem_escolher.js` | Escolher a pasta da escola no OneDrive da SEDUC com toques (aba seducsp-my.sharepoint.com): só as PASTAS, para o |
| `crates/ordoc-portais/scripts/nuvem_pasta.js` | Lista uma pasta do OneDrive/Teams da SEDUC (aba seducsp-my.sharepoint.com), com as subpastas, pela API do próprio |
| `crates/ordoc-portais/scripts/outlook_caixa.js` | Lista de mensagens VISÍVEL na caixa do Outlook na web (outlook.cloud.microsoft/mail). Não abre mensagem, não marca |
| `crates/ordoc-portais/scripts/outlook_reunioes.js` | Reuniões da semana no calendário do Outlook na web (outlook.cloud.microsoft/calendar), para a tela Outlook do Ordoc mostrar as |
| `crates/ordoc-portais/scripts/presente_calendario.js` | Calendário do mês do Professor Presente (SED), pela página /SedProfessorPresente/PresencaAula/Index já aberta. |
| `crates/ordoc-portais/scripts/presente_dia.js` | Aulas de UM dia no Professor Presente (SED): o mesmo POST que a página faz quando o professor toca num dia do |
| `crates/ordoc-portais/scripts/sdf_ir_diario.js` | Sala do Futuro (saladofuturo.educacao.sp.gov.br, logada): abre o Diário do professor. |
| `crates/ordoc-portais/scripts/sed_atribuicao_menu.js` | Atalhos da atribuição de aulas no menu da SED (pedido de 24/11/2026). SOMENTE LEITURA: lê os links do menu (texto da |
| `crates/ordoc-portais/scripts/sed_avaliacao.js` | Avaliação de Desempenho da SED ("Painel de Resultados", /sedcredenciamento/avaliacaodesempenho/servidor), com a |
| `crates/ordoc-portais/scripts/sed_bonus.js` | Bonificação por Resultados na SED ("Consultar Metas por Docente", /SedBonusH/ConsultarMetasPorDocente/Index), com a |
| `crates/ordoc-portais/scripts/sousp_competencias.js` | Meus contracheques" do SOU SP (servidor.sou.sp.gov.br/esc?id=sousp_pay_stub, ServiceNow + AngularJS), com a página |
| `crates/ordoc-portais/scripts/tarefasp_aluno.js` | Tarefa SP (Gerenciador de Atividades, aba https://cmsp.ip.tv logada): situação de UM estudante em cada tarefa que |
| `crates/ordoc-portais/scripts/tarefasp_correcao_coletar.js` | Tarefa SP (Gerenciador de Atividades, aba https://cmsp.ip.tv logada): coleta as questões ABERTAS (tipo text*) |
| `crates/ordoc-portais/scripts/tarefasp_correcao_lancar.js` | Tarefa SP: lança a correção do professor do mesmo jeito que o botão "Finalizar correção" da plataforma: |
| `crates/ordoc-portais/scripts/tarefasp_resumo.js` | Tarefa SP (Gerenciador de Atividades da Sala do Futuro, cmsp.ip.tv): RESUMO das tarefas que o professor publicou. |
| `crates/ordoc-portais/src/cdp.rs` | `NavegadorPortal` pelo Chrome DevTools Protocol: Edge aberto com `--remote-debugging-port` |
| `crates/ordoc-portais/src/erro.rs` | Tamanho máximo do texto de erro vindo da página ou do navegador. A mensagem de uma exceção |
| `crates/ordoc-portais/src/lib.rs` | Navegador de portal do Ordoc: o professor faz login no navegador e o Ordoc roda scripts de |
| `crates/ordoc-portais/src/navegador.rs` | Uma aba (página) aberta no navegador do Ordoc. |
| `crates/ordoc-portais/src/portal.rs` | Portais que o Ordoc conhece. O padrão casa com o começo da URL da aba (esquema + host + `/`), |
| `crates/ordoc-portais/src/scripts.rs` | Scripts de página (scripts/*.js), iguais no PC e no celular. Cada arquivo é UMA expressão de |
| `crates/ordoc-storage/src/error.rs` | [derive(Debug, Error)] |
| `crates/ordoc-storage/src/frequencia.rs` | Frequência lida no Diário de Classe (20/11/2026, tela "Notas e frequência"): cada vez que o app lê a chamada de |
| `crates/ordoc-storage/src/lib.rs` | ordoc-storage: o banco local cifrado do Ordoc (SQLCipher) e a fila Outbox. |
| `crates/ordoc-storage/src/migracoes.rs` | Migrações do esquema do banco local, idempotentes. |
| `crates/ordoc-storage/src/outbox.rs` | Fila Outbox (offline-first). |
| `crates/ordoc-storage/src/p2p.rs` | Pares confiáveis e números de sequência do canal P2P PC <-> Android (`ordoc-sync::p2p`). |
| `crates/ordoc-storage/src/repositorios.rs` | Repositórios tipados dos modelos do ordoc-core. |
| `crates/ordoc-storage/src/riscos.rs` | Resumos por aluno (a entrada do motor `alert_rules` do ordoc-core) e os indicadores de risco. |
| `crates/ordoc-storage/src/sql.rs` | Pequenos ajudantes de SQL usados pelos repositórios. |
| `crates/ordoc-storage/src/telemetria.rs` | Telemetria dos conectores (o último estado de cada plataforma, para o Modo Diagnóstico) e os |
| `crates/ordoc-sync/src/backoff.rs` | Espera entre tentativas: exponencial com "full jitter" (aleatório em [1, min(teto, base * 2^tentativa)] ms), para |
| `crates/ordoc-sync/src/error.rs` | Erros do worker e do canal P2P. Nenhuma variante leva o conteúdo de um quadro (dado de aluno trafega só |
| `crates/ordoc-sync/src/lib.rs` | ordoc-sync: o worker da fila Outbox. |
| `crates/ordoc-sync/src/p2p/canal.rs` | O canal com UM par já confiável (desenho c.3 e c.6): envia e recebe quadros selados, com anti-replay |
| `crates/ordoc-sync/src/p2p/identidade.rs` | A identidade do aparelho no canal P2P (desenho c.4): um par de chaves X25519 próprio de cada aparelho, |
| `crates/ordoc-sync/src/p2p/mod.rs` | Canal P2P cifrado entre o PC e o Android do mesmo professor (docs/desenho-ordoc-sync.md, itens c.2 a c.5). |
| `crates/ordoc-sync/src/p2p/pareamento.rs` | Pareamento (desenho c.5): os dois aparelhos trocam a chave pública e o PROFESSOR confere que o mesmo código |
| `crates/ordoc-sync/src/p2p/quadro.rs` | O quadro cifrado do canal (desenho c.3): duas camadas, remetente autenticado e cabeçalho amarrado no AAD. |
| `crates/ordoc-sync/src/p2p/repasse.rs` | Repasse da Outbox pelo canal P2P (docs/desenho-ordoc-sync.md c.7): o celular passa ao PC a fila feita offline |
| `crates/ordoc-sync/src/p2p/transporte.rs` | Transporte dos quadros (desenho c.2): prefixo `u32` (big-endian) com o tamanho e depois os bytes, com prazo. |
| `crates/ordoc-sync/src/worker.rs` | Worker da Outbox: envia em ordem, uma rodada por vez, e dorme até a próxima tentativa ou até ser acordado. |
| `crates/ordoc-ui/src/cadastro.rs` | Preencher cadastro com o Ordoc (fase 3 da IA em toda tela, 27/11/2026). O formulário fica aberto no navegador do |
| `crates/ordoc-ui/src/canva.rs` | Tela Canva Educação (26/11/2026): pedir design à IA do Canva pela IA do Ordoc e abrir cada recurso do Canva aqui |
| `crates/ordoc-ui/src/concursos.rs` | Meus concursos": o professor toca em "Vou me inscrever" numa oportunidade (ou acompanha outro concurso, de |
| `crates/ordoc-ui/src/correcao.rs` | Tela "Corrigir" no jeito da correção da Sala do Futuro, mais simples (pedido do Rafael, 21/11/2026): |
| `crates/ordoc-ui/src/diario.rs` | Tela "Diário": o professor escolhe o dia (setas ou calendário do celular) e toca na turma; as aulas do dia vêm do |
| `crates/ordoc-ui/src/documentos.rs` | Central de documentos (redesign v2, fase 5): 3 toques, tipo → turma → pronto (Word, PDF, planilha, slides ou |
| `crates/ordoc-ui/src/fechamento.rs` | Fechamento do bimestre (pedido do Rafael, 25/11/2026: "já se prepare para o fechamento de notas"). Uma lista |
| `crates/ordoc-ui/src/fila.rs` | Faixa "Envios guardados" (fila offline): o que o professor confirmou e ainda não chegou ao portal. Some quando a |
| `crates/ordoc-ui/src/foto_chamada.rs` | Foto do caderno de chamada da AOE (pedido do Rafael, 28/11/2026): o professor aproxima a foto, risca com o lápis a |
| `crates/ordoc-ui/src/link_oportunidade.rs` | Recebeu um link?" (25/11/2026): o professor cola o link de uma oportunidade que chegou pelo WhatsApp ou |
| `crates/ordoc-ui/src/main.rs` | Interface do Ordoc (Leptos CSR). Só desenha o que os comandos do back devolvem |
| `crates/ordoc-ui/src/notas.rs` | Tela "Notas e frequência" (20/11/2026): as faltas por NÚMERO da chamada, por turma e componente (Res. SE 62/2019, |
| `crates/ordoc-ui/src/pacote.rs` | Cartão "Pacote da aula (EP)": escolher a disciplina, a semana e a aula (botões, nada de digitar) e baixar da |
| `crates/ordoc-ui/src/pareamento.rs` | Cartão "PC e celular": liga o Ordoc do PC e o do celular do mesmo professor por um canal cifrado, com poucos toques |
| `crates/ordoc-ui/src/pecas.rs` | Peças comuns do redesign (26/11/2026, `PLANO_UI_ORDOC.md`): o cartão padrão no estilo dos Aplicativos da Sala do |
| `crates/ordoc-ui/src/pei.rs` | Cartão "Estudantes com PEI": o Ordoc lê os PEI da pasta da escola NO APARELHO e diz qual versão do registro |
| `crates/ordoc-ui/src/pilares.rs` | Redesign, fase 2 (26/11/2026, `PLANO_UI_ORDOC.md`): os 19 itens do menu viram 5 pilares; cada pilar abre uma |
| `crates/ordoc-ui/src/planos.rs` | Planos e aulas (25/11/2026): plano de recuperação, plano de compensação de ausências e aula de última hora, do |
| `crates/ordoc-ui/src/ponte.rs` | Ponte com o back: `window.__TAURI__.core.invoke` (o Tauri expõe com `withGlobalTauri`). |
| `crates/ordoc-ui/src/preencher.rs` | Assistente de preenchimento na tela: para um modelo de texto com [MARCADORES] (réplica, chamado, e-mail), pede |
| `crates/ordoc-ui/src/relatorio.rs` | Tela "Relatório do aluno": tudo o que UM estudante fez e o que falta nas plataformas, pronto para copiar |
| `crates/ordoc-ui/src/relatorio_turmas.rs` | Relatório do ano por turma (25/11/2026): quem está em risco de reprovar por falta (presença abaixo de 75%) ou por |
| `crates/ordoc-ui/src/sala_futuro.rs` | Tela Sala do Futuro no formato da original (pedido do Rafael em 25/11/2026: "layout igual ou semelhante à Sala do |
| `crates/ordoc-ui/src/tarefas.rs` | Tarefas em segundo plano: o que demora (ler a SED, conferir e lançar no Diário) corre sem prender a tela. Uma |
| `ferramentas/apk_android.ps1` | Compila, assina e (opcional) instala o Ordoc no Android. Uso: |
| `ferramentas/auditoria.py` | Auditoria do Ordoc em um comando (pedido do Rafael, 21/11/2026): o que dá para MEDIR, sem opinião. |
| `ferramentas/celular/ordoc-ia.sh` | ordoc-ia: liga/desliga o assistente sem internet do Ordoc no Termux do celular (26/11/2026). |
| `ferramentas/conferir_antes_de_publicar.py` | Confere o que vai para o GitHub ANTES de enviar. Qualquer achado = nada é enviado. |
| `ferramentas/ep/ocr_lote.ps1` | OCR local (Windows.Media.Ocr, pt-BR) de imagens que chegam pela ENTRADA PADRÃO, sem tocar no disco. |
| `ferramentas/ep/ocr_lote.py` | OCR local (Tesseract, português) de imagens que chegam pela ENTRADA PADRÃO, sem tocar no disco: a versão Linux do |
| `ferramentas/ep/pdf_imagens.py` | Lê um PDF pela ENTRADA PADRÃO, sem disco. Devolve JSON {"texto": texto das 8 primeiras páginas, |
| `ferramentas/ep/salvar_img.py` | Recebe uma imagem pela ENTRADA PADRÃO e grava uma cópia reduzida (até 1600 px, JPEG) no caminho do argumento. |
| `ferramentas/exportar_escopo.py` | Completa o escopo-sequência embutido no Ordoc (crates/ordoc-core/dados/escopo-2026.json) com TODAS as colunas |
| `ferramentas/gerar_icone.py` | Gera o ícone "O Nó Convergente" do Ordoc (CLAUDE.md, seção 4). |
| `ferramentas/gerar_qr_pix.py` | Gera o QR Code do Pix de doação do Ordoc como SVG estático (sem biblioteca JS na página de pagamento). |
| `ferramentas/ia_prestar_contas.py` | IA do Ordoc prestando contas ao Claude (pedido do Rafael em 25/11/2026). |
| `ferramentas/manter_celular_acordado.ps1` | Mantém o celular de testes acordado e a depuração sem fio ligada durante a noite (trabalho sem o professor por perto). |
| `ferramentas/memoria_para_ias.py` | A memória do projeto vira a memória das IAs (pedido do Rafael, 28/11/2026: "a memória do projeto deve ser a |
| `ferramentas/ndk_linux_wsl.sh` | Refaz o NDK com os links simbólicos (o zipfile do Python grava link como arquivo de texto). |
| `ferramentas/openssl_android_wsl.sh` | Compila a libcrypto/libssl ESTÁTICAS do OpenSSL para Android arm64 ou armv7 (só para o SQLCipher do Ordoc), |
| `ferramentas/publicar_nucleo.py` | Monta a cópia PÚBLICA do Ordoc (o "núcleo") a partir deste repositório privado, por lista PERMITIDA. |
| `ferramentas/publicar_painel.py` | Publica o site do Painel do aluno no GitHub Pages (pedido e escolha do Rafael, 24/11/2026: GitHub Pages). |
| `ferramentas/relatorio_autoria.py` | Relatório de AUTORIA do Ordoc para a consulta jurídica (Lei 9.609/1998, art. 4º): quando os commits foram feitos. |
| `ferramentas/sincronizar_github.py` | Sincroniza o Ordoc com o repositório PRIVADO RafaParise/ordoc (mesmo modelo do ARENA). |
| `ferramentas/teste_a12.py` | Teste de ponta a ponta do Ordoc no celular (A12 pela DMZ), pedido do Rafael em 21/11/2026: "automatize todos os testes". |
| `ferramentas/teste_link_oportunidade.py` | Teste no A12 (25/11/2026): Oportunidades > "Recebeu um link?" lê um formulário público e mostra a ficha. |
| `ferramentas/tocar_a12.py` | Toques automáticos no Ordoc do celular pelo cabo/rede (adb), para testes: acha um botão pelo TEXTO e toca nele. |
| `infra/bancada-sync/bench-network-check.ps1` | [string]$TargetHost = "127.0.0.1", |
| `infra/bancada-sync/bench-telemetry.ps1` | Telemetria limpa da bancada (sem credenciais ou historico privado - RafaParise/univo-sync-publico) |
| `infra/bancada-sync/deploy-win10-hdd/conferir-professor.ps1` | Confere (SO LEITURA) se este Windows tem o que o professor precisa: Teams, rede SEDUC, plataformas, impressora, |
| `infra/bancada-sync/deploy-win10-hdd/host-pxe-smb.ps1` | Sobe no PC da bancada o servidor do deploy do Windows 10 pela LAN2: SMB (com usuario) e HTTP. |
| `infra/bancada-sync/deploy-win10-hdd/inject-winpe-usblan.ps1` | Injeta no boot.wim (indices 1 = WinPE e 2 = Setup) os drivers de rede USB (Realtek RTL8153, |
| `infra/bancada-sync/deploy-win10-hdd/optimize-win10-extreme-hdd.ps1` | Otimizacao EXTREMA para notebook com HD 5400 RPM e 4 GB de RAM (ex.: ASUS X515JA). |
| `infra/bancada-sync/deploy-win10-hdd/optimize-win10-hdd.ps1` | Tira o Windows 10 do "disco em 100%" em notebook com HD mecanico. |
| `infra/bancada-sync/deploy-win10-hdd/preparar-midia-externa.ps1` | Transforma um disco externo (SSD SATA num adaptador USB, HD externo) em midia de instalacao do |
| `src-tauri/build.rs` | Manifesto de comandos (ACL): cada comando do Ordoc só funciona onde uma capacidade o libera |
| `src-tauri/gen/android/gradlew` | Copyright © 2015 the original authors. |
| `src-tauri/gen/android/gradlew.bat` | @rem Copyright 2015 the original author or authors. |
| `src-tauri/portal-aluno/app.js` | Painel do aluno (Ordoc). Lê a chave do próprio link (depois do #, que o navegador nunca manda ao servidor), |
| `src-tauri/src/android.rs` | Só no Android: abre o cofre da chave-mestra. |
| `src-tauri/src/android_portal.rs` | Só no Android: `NavegadorPortal` sobre a WebView de portal DENTRO do Ordoc (`Portais.kt`). |
| `src-tauri/src/aula.rs` | Aula de hoje": ocorrências anotadas na hora (cifradas no aparelho) e o registro de aula montado pelo |
| `src-tauri/src/cadastro_form.rs` | Preencher cadastro com o Ordoc (fase 3 da IA em toda tela, 27/11/2026). O formulário fica aberto no navegador do |
| `src-tauri/src/canva_conta.rs` | Fase 4 do Estúdio Ordoc (27/11/2026): a conta do Canva do professor pela Connect API (app "Ordoc" no portal de |
| `src-tauri/src/coleta.rs` | Botão "Atualizar": lê os portais na aba já logada do navegador do Ordoc (Edge com CDP só em 127.0.0.1) |
| `src-tauri/src/comandos.rs` | Comandos que a interface chama (`invoke`). Finos: leem os dados locais, chamam os crates e devolvem |
| `src-tauri/src/conversas.rs` | Histórico das conversas com a IA do Ordoc (pedido do Rafael, 25/11/2026: "ter históricos de chats e memória |
| `src-tauri/src/correcao.rs` | Correção DENTRO do app (pedido de 16/11/2026): tocar na atividade e já ver a resposta do estudante, com "IA |
| `src-tauri/src/dados.rs` | Dados locais que a interface mostra. |
| `src-tauri/src/diario.rs` | Diário de Classe do professor de dentro do app (tela "Diário"): as aulas do dia vêm do Professor Presente (cor de |
| `src-tauri/src/documento.rs` | Documento pronto na hora (pedido do Rafael, 25/11/2026: "a IA deve dar documentos prontos para baixar na hora, |
| `src-tauri/src/erro.rs` | Erros do host. Vão para a tela como texto curto: nunca o conteúdo do arquivo nem dado pessoal. |
| `src-tauri/src/estudio.rs` | Estúdio Ordoc v1 (fase 2 de `docs/desenho-ordoc-estudio.md`, 27/11/2026): os modelos do kit da gincana |
| `src-tauri/src/estudio/figura.rs` | Figuras exatas do Estúdio Ordoc (v2, 27/11/2026): uma linha `[figura: ...]` no texto do documento vira um |
| `src-tauri/src/fila.rs` | Fila offline do app (pedido de 16/11/2026: "tudo que é feito offline fica salvo e, quando a internet volta e o |
| `src-tauri/src/formularios.rs` | Oportunidade que chega por LINK (formulário do Google: cadastro de fiscal, aplicador, curso). O Ordoc lê a |
| `src-tauri/src/ia.rs` | Motores da IA do Ordoc, pela configuração local `<dados do app>/ia.json` (fora do git): |
| `src-tauri/src/lib.rs` | Ordoc: host nativo (Tauri v2). A janela `main` mostra a interface Leptos (crates/ordoc-ui/dist); |
| `src-tauri/src/main.rs` | Ordoc no Windows: só chama o `run()` da biblioteca (o Android entra por ela também). |
| `src-tauri/src/oportunidades.rs` | Tela "Oportunidades": concursos, processos seletivos (ETEC/FATEC, SEDUC), Banco de Talentos, aplicação de |
| `src-tauri/src/pacote.rs` | Cartão "Pacote da aula (EP)": o professor escolhe a disciplina, a semana e a aula, e o Ordoc baixa da plataforma |
| `src-tauri/src/pareamento.rs` | Cartão "PC e celular pareados" (desenho c.5): o PC espera, o celular disca, os dois mostram o MESMO código de |
| `src-tauri/src/pei.rs` | PEI da pasta da escola lidos NO APARELHO -> versão do registro adaptado (A = TEA, B = deficiência intelectual, |
| `src-tauri/src/ponte.rs` | Ponte com o Univo no host: liga o servidor do pipe (Windows) com a chave da ponte derivada do cofre |
| `src-tauri/src/ponte_servidor.rs` | Servidor do pipe nomeado da ponte no Windows (`\\.\pipe\ordoc-ponte`), sobre o protocolo de `ordoc_ia::ponte_pipe`. |
| `src-tauri/src/portais.rs` | Janelas dos portais oficiais dentro do Ordoc. |
| `src-tauri/src/portal_aluno.rs` | Painel do aluno por link cifrado (pedido do professor em 16/11/2026). |
| `src-tauri/src/preferencias.rs` | Preferências do professor guardadas no aparelho (`preferencias.json`, sem dado de aluno): o perfil com que ele |
| `src-tauri/src/relatorio.rs` | Relatório de acompanhamento de UM estudante (pedido de 17/11/2026): tudo o que ele fez e o que falta nas |
| `src-tauri/src/sessoes.rs` | Estado do login de cada portal (tela Portais: verde, cinza ou vermelho) APRENDIDO PELO USO: o Ordoc nunca consulta |
| `src-tauri/src/telemetria.rs` | Telemetria do próprio app (pedido do professor em 16/11/2026): o que foi usado, quanto demorou, o que deu |

## ordoc-alunos-site

| Script | O que faz |
|---|---|
| `app.js` | Painel do aluno (Ordoc). Lê a chave do próprio link (depois do #, que o navegador nunca manda ao servidor), |

## ordoc-publico

| Script | O que faz |
|---|---|
| `crates/ia-nucleo/src/error.rs` | Erros do núcleo de IA. |
| `crates/ia-nucleo/src/esquema.rs` | Saída presa a um esquema: o motor recebe o JSON Schema (`response_format` json_schema) e a resposta é |
| `crates/ia-nucleo/src/higiene.rs` | Higienização de texto antes de qualquer motor online e antes de gravar memória (desenho, seção 7). |
| `crates/ia-nucleo/src/lib.rs` | ia-nucleo: núcleo genérico de IA do Ordoc e do Univo (documentação interna, seção 4). |
| `crates/ia-nucleo/src/licao.rs` | Lição aprendida: `Licao` <-> linha "ERRO: ... / CERTO: ..." (o mesmo formato das lições do Hermes/Qwen). |
| `crates/ia-nucleo/src/memoria.rs` | Memória da IA (desenho, seção 5.2): tabelas `ia_receitas`, `ia_textos`, `ia_licoes` (as três com FTS5), |
| `crates/ia-nucleo/src/motor.rs` | Motores de geração: a trait `Motor`, o `MotorOpenAiCompat` (qualquer servidor com |
| `crates/ia-nucleo/src/receita.rs` | Formato da receita (desenho, seções 4 e 6) e importação de uma pasta de receitas `.md`. |
| `crates/ia-nucleo/src/roteador.rs` | Roteamento online/offline (desenho, seção 4.1). |
| `crates/ordoc-core/examples/painel.rs` | Painel "o que falta para ficar 100%" a partir de um JSON local (fora do git). |
| `crates/ordoc-core/src/alert_rules.rs` | Motor de alertas locais (`alert-rules` no regras do projeto): cruza a frequência do Diário de Classe com |
| `crates/ordoc-core/src/conector.rs` | Padrão Adapter: cada plataforma externa (DC, Sala do Futuro, BI) entra no Ordoc por um conector |
| `crates/ordoc-core/src/desempenho.rs` | Desempenho do aluno: síntese bimestral, discrepâncias, frequência, risco de reprovação e o |
| `crates/ordoc-core/src/error.rs` | Erros de validação do domínio (modelos canônicos, telemetria e regras de alerta). |
| `crates/ordoc-core/src/lib.rs` | ordoc-core: o domínio do Ordoc. |
| `crates/ordoc-core/src/modelos.rs` | Modelos canônicos unificados: a forma única que o Ordoc usa para Diário de Classe (DC), |
| `crates/ordoc-core/src/portal_aluno.rs` | Painel do aluno: tudo o que ele fez e o que falta nas plataformas, por matéria e por número do registro de |
| `crates/ordoc-core/src/presenca_professor.rs` | Presença do professor (Professor Presente da SED), calculada a partir do Diário de Classe. |
| `crates/ordoc-core/src/situacao_funcional.rs` | Situação funcional do professor: o painel do que falta para ele ficar 100% regularizado. |
| `crates/ordoc-core/src/visao.rs` | Contrato entre o back (comandos Tauri) e a interface (Leptos/WASM): dados já prontos para mostrar. |
| `crates/ordoc-crypto/src/cipher.rs` | aead::{Aead, AeadCore, KeyInit, OsRng, Payload}, |
| `crates/ordoc-crypto/src/error.rs` | [derive(Debug, Error)] |
| `crates/ordoc-crypto/src/keys.rs` | pub const MASTER_KEY_LEN: usize = 32; |
| `crates/ordoc-crypto/src/lib.rs` | pub mod cipher; |
| `crates/ordoc-crypto/src/portal.rs` | Painel do aluno por link cifrado (pedido do professor em 16/11/2026, opção "link cifrado"). |
| `crates/ordoc-crypto/src/sqlcipher.rs` | error::{CryptoError, Result}, |
| `crates/ordoc-crypto/src/vault.rs` | error::{CryptoError, Result}, |
| `crates/ordoc-storage/src/error.rs` | [derive(Debug, Error)] |
| `crates/ordoc-storage/src/lib.rs` | ordoc-storage: o banco local cifrado do Ordoc (SQLCipher) e a fila Outbox. |
| `crates/ordoc-storage/src/migracoes.rs` | Migrações do esquema do banco local, idempotentes. |
| `crates/ordoc-storage/src/outbox.rs` | Fila Outbox (offline-first). |
| `crates/ordoc-storage/src/repositorios.rs` | Repositórios tipados dos modelos do ordoc-core. |
| `crates/ordoc-storage/src/riscos.rs` | Resumos por aluno (a entrada do motor `alert_rules` do ordoc-core) e os indicadores de risco. |
| `crates/ordoc-storage/src/sql.rs` | Pequenos ajudantes de SQL usados pelos repositórios. |
| `crates/ordoc-storage/src/telemetria.rs` | Telemetria dos conectores (o último estado de cada plataforma, para o Modo Diagnóstico) e os |
| `crates/ordoc-ui/src/correcao.rs` | Tela "Corrigir" (Tarefa SP; a EP entra no mesmo desenho): toca no envio e a resposta aparece; "IA ajudar a |
| `crates/ordoc-ui/src/main.rs` | Interface do Ordoc (Leptos CSR). Só desenha o que os comandos do back devolvem |
| `crates/ordoc-ui/src/ponte.rs` | Ponte com o back: `window.__TAURI__.core.invoke` (o Tauri expõe com `withGlobalTauri`). |

## parise-linux

| Script | O que faz |
|---|---|
| `FAZER-PENDENCIAS.sh` | FAZER-PENDENCIAS.sh - tudo o que só o Rafael pode fazer no Linux, numa vez só (30/11/2026). |
| `kwin/univo-frente/contents/code/main.js` | So o resourceClass (nome do aplicativo). Nunca o titulo da janela. |
| `scripts/RB_configurar-como-root-linha86.sh` | Desfaz o configurar-como-root-linha86.sh: apaga o que ele criou, devolve o que ele trocou e desliga o scx_loader. |
| `scripts/RB_desempenho-5600g.sh` | Desfaz o desempenho-5600g.sh: apaga o MangoHud.conf que ele gravou (só se for dele). Simulação por padrão. |
| `scripts/RB_importar-do-windows.py` | Desfaz o importar-do-windows.py: apaga SÓ os arquivos que ele criou (lista em |
| `scripts/RB_kde-leve.sh` | Desfaz o kde-leve.sh: devolve cada chave ao valor guardado antes (ou apaga a que não existia). Simulação por padrão. |
| `scripts/RB_lsfg-vk.sh` | RB_lsfg-vk.sh — desfaz scripts/lsfg-vk.sh (remove a camada do usuário e volta o conf.toml anterior, se havia). |
| `scripts/RB_obs-importar.sh` | Desfaz o obs-importar.py: apaga a configuração do OBS importada do Windows e devolve a cópia de antes, se havia. |
| `scripts/abrir-firewall.sh` | Janela guiada do firewall: mostra a simulacao, pergunta e aplica. |
| `scripts/abrir-fixar-versao.sh` | Fixa a versao atual (a que funciona) para ela continuar no menu de boot. Nao atualiza nem reinicia. |
| `scripts/abrir-pendencias.sh` | echo; read -rp "Terminou. Aperte Enter para fechar. |
| `scripts/abrir-warp-registro.sh` | Liga o servico do WARP e registra o aparelho. NAO conecta. Desfazer: sudo systemctl disable --now warp-svc |
| `scripts/abrir-warp.sh` | echo "Instalacao do Cloudflare WARP. Digite a senha do Linux (a mesma do login) e aperte Enter; ela nao aparece. |
| `scripts/antivirus-semanal.sh` | antivirus-semanal.sh - o "ClamAV-Semanal" do Windows no Linux: varre e SÓ relata (não move nem apaga nada). |
| `scripts/arena-abrir.sh` | arena-abrir - abre o ARENA com um clique (30/11/2026). Se o servidor dele ainda não estiver ligado, liga (sh ARENA.sh, sem terminal); |
| `scripts/atalhos-celular.sh` | Atalhos "Celular - ..." direto na area de trabalho e no menu (os .lnk/.cmd do Windows nao funcionam no Linux). |
| `scripts/atalhos-pc.sh` | Atalhos "PC - ..." na area de trabalho e no menu: os que o Windows tinha e o Linux tem equivalente. Pode repetir. |
| `scripts/backup-config.sh` | backup-config.sh - cópia LOCAL (no HDD de 1 TB) do que fica fora de ~/Projetos: instruções e memórias do Claude, |
| `scripts/celular.sh` | celular.sh NOME - o que os atalhos "Celular - ..." da area de trabalho abrem. Mesmos menus dos .cmd do Windows. |
| `scripts/compilar-ordoc.sh` | compilar-ordoc.sh - compila o Ordoc de mesa no Linux e instala no menu (30/11/2026). |
| `scripts/conferir-hardware.sh` | conferir-hardware.sh - auditoria SÓ DE LEITURA do PC (30/11/2026): ASUS TUF B550M-Plus, Ryzen 5 5600G (Vega 7, 4 GB de UMA), |
| `scripts/configurar-como-root-gpu.sh` | configurar-como-root-gpu.sh - deixa o modo-jogo fixar o clock da GPU integrada no máximo durante o jogo (01/12/2026). |
| `scripts/configurar-como-root-linha86.sh` | configurar-como-root-linha86.sh — o que a linha 86 (ARENA, OBS, desempenho, boot) precisa de root. 30/11/2026. |
| `scripts/configurar-como-root.sh` | configurar-como-root.sh - a UNICA parte da migracao que precisa da senha (sudo). Rodar uma vez: |
| `scripts/controle-nfsu2.sh` | controle-nfsu2 ps2/gatilhos/status - estilo do controle (GameSir G7 HE, XInput) no NFSU2 de PC, nas duas edições (30/11/2026). |
| `scripts/converter-caminhos.py` | Converte caminhos do Windows para os do Linux em arquivos de texto (md, txt, json). |
| `scripts/desempenho-5600g.sh` | desempenho-5600g.sh — bloco H do ESTADO-LINUX (Ryzen 5 5600G + Vega 7), parte SEM root. 30/11/2026, linha 86. |
| `scripts/firewall-fechar.sh` | firewall-fechar.sh - bloco C.2 do ESTADO-LINUX: a zona padrao do Fedora abre 1025-65535 na rede cabeada e no Wi-Fi. |
| `scripts/gemini-livre` | gemini-livre - Gemini CLI sem o login do Google (encerrado em 30/11/2026 para o plano individual: "UNSUPPORTED_CLIENT"). |
| `scripts/hermes-caminhos-linux.py` | Adapta as copias INSTALADAS do Hermes (~/.hermes) aos caminhos do Linux. O repositorio univo-windows nao muda |
| `scripts/importar-chave-ordoc.py` | Traz para o cofre do Linux a chave-mestra do Ordoc que o exportar-chave-ordoc.ps1 cifrou no Windows (30/11/2026). |
| `scripts/importar-do-windows.py` | Traz do Windows portátil (Kodak) o que não é das IAs nem dos projetos: pastas pessoais, fontes, Sunshine, |
| `scripts/importar-navegador-edge.py` | Leva historico, favoritos e icones do Edge (disco do Windows, so leitura) para um perfil NOVO do Chromium Flatpak. |
| `scripts/importar-segredos-do-windows.py` | Importa no Linux o pacote criptografado que o exportar-para-linux.ps1 gravou no Windows (30/11/2026). |
| `scripts/instalar-kwin-frente.sh` | Instala o script do KWin que alimenta o "app em primeiro plano" da telemetria. Sem root. |
| `scripts/jogo-fps-resumo.py` | jogo-fps-resumo - resume o registro de quadros do MangoHud (~/Jogos/perfis/logs), 01/12/2026. |
| `scripts/jogo-rodar.sh` | jogo-rodar ID comando...  - roda um jogo do Windows (umu-run) com o perfil de qualidade dele (30/11/2026). |
| `scripts/jogos-qualidade.py` | jogos-qualidade.py - perfil de QUALIDADE e fluidez dos jogos do Windows neste PC (Ryzen 5 5600G, Vega 7, 1440x900). |
| `scripts/jogos-windows-arena.sh` | jogos-windows-arena.sh - cria em ~/Jogos/ARENA um lançador por jogo do Windows (30/11/2026). |
| `scripts/kde-leve.sh` | kde-leve.sh — bloco L do ESTADO-LINUX: KDE parecido com o Windows e LEVE (30/11/2026, linha 86). |
| `scripts/login-github.sh` | export PATH="/home/linuxbrew/.linuxbrew/bin:$PATH |
| `scripts/lsfg-vk.sh` | lsfg-vk.sh — Lossless Scaling (geração de quadros) no Linux, bloco F/K do ESTADO-LINUX. 30/11/2026, linha 86. |
| `scripts/modo-jogo.sh` | modo-jogo - durante um jogo (ou gravação), pausa o que pesa e não é usado; ao sair, devolve tudo (30/11/2026). |
| `scripts/montar-hds.sh` | montar-hds.sh - SO os discos: HDDs de 1 TB e 500 GB e KODAK-DADOS no fstab (nofail). Nao copia nem apaga arquivos. |
| `scripts/navegador-claude.sh` | navegador-claude - o MESMO Chromium (Flatpak), num perfil separado sem os logins do dia a dia, com depuracao (CDP) |
| `scripts/nfsu2-ab.sh` | nfsu2-ab.sh - teste A/B de fluidez do NFSU2 (edição W10E): troca UM ajuste, abre o jogo com o medidor, espera você sair |
| `scripts/nfsu2-perfil-unico.sh` | nfsu2-perfil-unico.sh - faz as DUAS edições do NFSU2 usarem o mesmo perfil (RafaParise, com o progresso), 30/11/2026. |
| `scripts/nfsu2-ssaa.sh` | nfsu2-ssaa.sh - supersampling (SSAA) do NFSU2 pelo gamescope: o jogo desenha numa resolução MAIOR e o gamescope reduz para a |
| `scripts/obs-importar.py` | Importa as cenas e os perfis do OBS do Windows (Kodak) para o OBS do Linux (Flatpak). |
| `scripts/portar-caminhos-py.py` | Deixa scripts Python dos projetos valendo no Windows E no Linux, sem mudar o comportamento no Windows. |
| `scripts/pos-atualizacao.sh` | pos-atualizacao.sh - depois de atualizar o Bazzite: repoe as bibliotecas Python do usuario (se a versao mudou), |
| `scripts/repasse-tailnet.py` | repasse-tailnet.py - o PC alcança o A12 pela tailnet enquanto a Tailscale roda SEM root (30/11/2026). |
| `scripts/revezamento-claude.py` | revezamento-claude: o trabalho continua sozinho quando o limite da conta Claude acaba, e o Claude volta quando reinicia. |
| `scripts/tailscale-atalho.sh` | tailscale (atalho, 30/11/2026): fala com a Tailscale do sistema se ela existir; senão com a do usuário |
| `scripts/tailscale-estado-do-windows.py` | Converte o estado da Tailscale do Windows (ProgramData/Tailscale/server-state.conf) para o formato do Linux. |
| `scripts/tailscale-usuario.sh` | tailscale-usuario.sh - a Tailscale do PC SEM root (30/11/2026), até o Rafael rodar o configurar-como-root.sh. |
| `scripts/testar-aula.py` | testar-aula - roda no Linux o mesmo .py que um .bat das aulas roda no Windows (30/11/2026). Nao altera nada. |
| `scripts/testar-ia.sh` | testar-ia.sh - teste FUNCIONAL das IAs: cada uma precisa responder (o VERIFICAR-IA.sh só confere se existe). |
| `scripts/unificar-dados-pessoais.sh` | unificar-dados-pessoais.sh - junta no Linux as pastas pessoais espalhadas pelos discos do Windows (30/11/2026). |
| `scripts/verificar.sh` | verificar.sh - confere a migração Windows -> Linux (só lê; não muda nada). Uso: ~/Projetos/parise-linux/scripts/verificar.sh |
| `scripts/warp-instalar.sh` | warp-instalar.sh - Cloudflare WARP no Bazzite (Fedora 45) com o pacote oficial do Fedora 44 (a Cloudflare ainda |
| `scripts/windows-portatil-vm.sh` | windows-portatil-vm.sh - o SEU Windows portátil (SSD Kodak) numa máquina virtual, sem gravar nada nele (30/11/2026). |
| `windows/EXPORTAR-PARA-LINUX.cmd` | Duplo clique: exporta para o Linux o login do GitHub, as redes Wi-Fi e as chaves de API (criptografado). |
| `windows/exportar-chave-ordoc.ps1` | exportar-chave-ordoc.ps1 - roda NO WINDOWS (duplo clique no EXPORTAR-CHAVE-ORDOC.cmd), no PowerShell que ja vem nele. |
| `windows/exportar-para-linux.ps1` | exportar-para-linux.ps1 - roda NO WINDOWS (Kodak), pelo Claude Code do Windows ou com duplo clique no .cmd. |
| `windows/na-vm.ps1` | na-vm.ps1 - roda ao entrar no Windows (pasta Inicializar). SÓ age dentro da máquina virtual do Linux |
| `windows/parise-linux-na-vm.cmd` | parise-linux (30/11/2026): so age dentro da maquina virtual do Linux (QEMU); no Windows de verdade sai na hora. |

## philco tv sw embedded

| Script | O que faz |
|---|---|
| `01_setup_philco_mod.ps1` | Prepara o ambiente completo em C:\philco-mod para o Claude Code analisar, |
| `02_executar_claude_pipeline.ps1` | Orquestra o Claude Code no Windows (CMD/PowerShell) em 4 etapas para auditar, |
| `03_preparar_pendrive_fat32.ps1` | Audita o pacote .bin gerado em C:\philco-mod\output\, copia para um pendrive FAT32 |
| `04_upgrade_supreme_os_browser.ps1` | Complementa o projeto C:\philco-mod com a arquitetura "Supreme OS + Navegador Nativo Reconstruido": |
| `05_executar_claude_supreme_upgrade.ps1` | Executa o Claude Code para cross-compilar os binarios nativos ARMv7 (tv-web-bridge + libtvshim.so), |
| `06_upgrade_kdeconnect_tailscale_fortigate.ps1` | Adiciona suporte completo a KDE Connect (daemon nativo Rust ARMv7 + uinput), |
| `07_executar_claude_kdeconnect_tailscale.ps1` | Executa o Claude Code para compilar e integrar o daemon nativo KDE Connect (tv-kdeconnectd), |
| `Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass.ps1` | Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass |

## univo-android

| Script | O que faz |
|---|---|
| `kit/skills/android-a12/scripts/otimizar-a12.ps1` | Otimiza o Galaxy A12 (SM-A125M) por ADB, de forma reversivel. Padrao = simulacao. Use -Aplicar para valer. |
| `kit/skills/android-a12/scripts/restaurar-a12.ps1` | Reativa tudo o que o otimizar-a12.ps1 desativou. Uso: restaurar-a12.ps1 -Pasta <pasta de backup> |
| `kit/skills/atividade-pratica/exemplos/simulador_tls.py` | Simulador didático de handshake TLS 1.2 x TLS 1.3 (curso técnico em Desenvolvimento de Sistemas). |
| `kit/skills/delegar/scripts/delegar_hermes.py` | Entrega uma tarefa de leitura/escrita de arquivos ao Hermes, presa a UMA pasta. |
| `kit/skills/delegar/scripts/perguntar_ia.py` | Manda um pedido a um combo GRATUITO do OmniRoute e devolve a resposta. |
| `kit/skills/idea-refine/scripts/idea-refine.sh` | This script helps initialize the ideas directory for the idea-refine skill. |
| `kit/skills/planejamento/scripts/escopo.py` | Lê as planilhas oficiais da SEDUC-SP (escopo-sequência e afins) sem instalar nada. |
| `kit/skills/planejamento/scripts/estrutura_docx.py` | Mostra a estrutura de um .docx (títulos, parágrafos e tabelas) sem instalar nada. |
| `kit/skills/skill-creator/eval-viewer/generate_review.py` | Generate and serve a review page for eval results. |
| `kit/skills/skill-creator/scripts/__init__.py` |  |
| `kit/skills/skill-creator/scripts/aggregate_benchmark.py` | Aggregate individual run results into benchmark summary statistics. |
| `kit/skills/skill-creator/scripts/generate_report.py` | Generate an HTML report from run_loop.py output. |
| `kit/skills/skill-creator/scripts/improve_description.py` | Improve a skill description based on eval results. |
| `kit/skills/skill-creator/scripts/package_skill.py` | Skill Packager - Creates a distributable .skill file of a skill folder |
| `kit/skills/skill-creator/scripts/quick_validate.py` | Quick validation script for skills - minimal version |
| `kit/skills/skill-creator/scripts/run_eval.py` | Run trigger evaluation for a skill description. |
| `kit/skills/skill-creator/scripts/run_loop.py` | Run the eval + improve loop until all pass or max iterations reached. |
| `kit/skills/skill-creator/scripts/utils.py` | Shared utilities for skill-creator scripts. |
| `scripts/salvar.ps1` | Salva este projeto no GitHub privado (commit + push), com varredura de segredos antes. |

## univo-sync

| Script | O que faz |
|---|---|
| `scripts/backup.sh` | Backup de data/ (exceto ROMs pesadas) e configs. Mantém os 7 últimos. |
| `scripts/bootstrap.sh` | Prepara o servidor (Debian/Ubuntu/Raspberry Pi OS) e sobe tudo. |
| `scripts/bot_chat_a12.py` | bot_chat_a12.py - bot de ChatOps no Termux do A12 (parte C da Bancada-Sync). |
| `scripts/compartilhar` | compartilhar - a internet de casa (pela VPN do Tailscale) para quem esta no hotspot deste celular (13/11/2026). |
| `scripts/compartilhar-internet.cmd` | Compartilhar a internet de casa (pela VPN do Tailscale) com quem esta no hotspot deste notebook (13/11/2026). |
| `scripts/diagnostico_desempenho.py` | diagnostico_desempenho.py |
| `scripts/diagnostico_usb.ps1` | diagnostico_usb.ps1 |
| `scripts/dns-rewrite.sh` | Cria a reescrita DNS *.DOMAIN -> IP do servidor via API do AdGuard. |
| `scripts/estado-casa.cmd` | Infraestrutura da casa: painel ao vivo (atualiza a cada 3 s) do FortiGate, da internet, do A12 e do Tailscale. |
| `scripts/estado-casa.sh` | Infraestrutura da casa: painel ao vivo (atualiza a cada 3 s) do FortiGate, da internet, do A12 e do Tailscale. |
| `scripts/estado_casa.py` | estado_casa.py - o que da infraestrutura de casa está de pé (atalho "Infraestrutura da casa", 13/11/2026). |
| `scripts/fortigate_api.py` | fortigate_api.py |
| `scripts/fortigate_reset.py` | fortigate_reset.py |
| `scripts/fortios_console.py` | fortios_console.py |
| `scripts/hardware_casa.py` | hardware_casa.py - o hardware e os sensores dos aparelhos da casa, para o painel "Infraestrutura da casa" (14/11/2026). |
| `scripts/instalar_sentinela_a12.py` | Instala, atualiza ou confere o sentinela do A12 (Termux), pelo cabo USB. |
| `scripts/ligar-pc` | ligar-pc - liga o PC do Rafael pela rede (Wake-on-LAN) a partir deste A12 (univo-sync, 13/11/2026). |
| `scripts/ligar_pc.py` | ligar_pc.py - roda no Termux do A12 (DMZ, IP_DO_CELULAR): liga o PC do Rafael pela rede (Wake-on-LAN), 13/11/2026. |
| `scripts/medir_bufferbloat.py` | medir_bufferbloat.py |
| `scripts/medir_dns.py` | Mede quanto cada servidor de DNS demora para responder (só leitura; nada muda). Pergunta nomes comuns e um nome |
| `scripts/new-project.sh` | Cria um projeto novo plugado na infra: container + subdomínio + registro no Univo. |
| `scripts/otimizar_fortigate.py` | otimizar_fortigate.py |
| `scripts/pc` | Wrapper do docker compose: inclui automaticamente projects/*/compose.yml |
| `scripts/projetos_infra.py` | projetos_infra.py - liga TODOS os projetos do Rafael à infraestrutura da bancada. |
| `scripts/provisionar_fortigate.py` | provisionar_fortigate.py |
| `scripts/provisionar_rede.py` | provisionar_rede.py |
| `scripts/proxy_compartilhado.py` | proxy_compartilhado.py - compartilha a internet de casa (pela VPN do Tailscale) com quem está no hotspot, 13/11/2026. |
| `scripts/religar_dmz.py` | religar_dmz.py - conserta a "rota presa" da DMZ (lição de 13/11/2026, repetida em 14/11/2026). |
| `scripts/repasse_a12.py` | Instala, atualiza ou confere o repasse do ARENA no Galaxy A12 (Termux), pelo cabo USB. |
| `scripts/repasse_pc.py` | repasse_pc.py - o repasse do ARENA também no PC, ao lado do A12 (14/11/2026). |
| `scripts/sentinela_a12.py` | sentinela_a12.py - roda no Termux do Galaxy A12 (DMZ, IP_DO_CELULAR). |
| `scripts/syslog_eventos.py` | syslog_eventos.py - recebe os EVENTOS do FortiGate (syslog, UDP 514) e guarda só o que ajuda a achar defeito. |
| `scripts/telemetria.py` | telemetria.py: a telemetria sutil da bancada (11/11/2026). |
| `scripts/teste_internet.py` | teste_internet.py - teste de internet do painel "Infraestrutura da casa" (14/11/2026). |
| `scripts/vigia_a12_noite.py` | Vigia da noite do Galaxy A12 (14/11/2026, pedido do Rafael: "um vigia que mantém a tela acesa para ele ficar em |
| `services/univo/app/main.py` | Univo — API central. |
| `services/univo/app/static/app.js` | Painel do Univo: monta tudo com textContent (nada de innerHTML com dado do registro). |

## univo-telemetria

| Script | O que faz |
|---|---|
| `src/agregador.rs` | Junta os registros na memória e grava uma vez por minuto (o disco quase não acorda). |
| `src/android.rs` | Fontes do celular pelo adb do PC (ver docs/DESENHO.md, seção "Celular"). |
| `src/banco.rs` | Banco local SQLite (WAL, synchronous=NORMAL): uma escrita em lote por minuto. |
| `src/bin/univo-tel-bg.rs` | O coletor de fundo: subsistema "windows" = NENHUMA janela abre (pedido do Rafael: totalmente invisível). |
| `src/coleta.rs` | O contrato entre as fontes de dados e o agregador. |
| `src/fortigate.rs` | FortiGate 60D e a rede da bancada (pedido do Rafael, 29/11/2026: "DMZ no fortinet ... de ponta a ponta"). |
| `src/lib.rs` | univo-telemetria: coletor leve e invisível de telemetria do PC e do celular (pedido do Rafael, 29/11/2026). |
| `src/main.rs` | univo-tel: linha de comando do coletor (com console). O processo de fundo é o `univo-tel-bg` (sem janela). |
| `src/motor.rs` | O laço do coletor: chama cada fonte no seu intervalo, recebe registros de threads (toques do celular) por canal, |
| `src/pc.rs` | Fontes do PC Windows (docs/DESENHO.md, seção "PC"): Sistema, PrimeiroPlano, Processos e Pdh. |
| `src/pc_dispositivos.rs` | Fontes do PC para "cada recurso e serviço" (pedido do Rafael, 29/11/2026): serviços do Windows, dispositivos USB |
| `src/privacidade.rs` | Travas de privacidade aplicadas ANTES de gravar (regras do Rafael: nada de aluno, senha ou conteúdo em telemetria). |
| `src/resumo.rs` | Escreve os tópicos `tel-<aparelho>.md` para a memória dos dois Univo: números e tendências, nada de linha crua |
| `src/spool.rs` | Leitor do "spool" do celular (01/12/2026): o a12m/a12-daemon e os scripts do Termux gravam JSONL no aparelho e o |

## univo-windows

| Script | O que faz |
|---|---|
| `bin/aulas.py` | aulas - o Claude Code ensina o Univo com o proprio trabalho (pedido do Rafael, 13/11/2026). |
| `bin/contas.py` | contas - a prestacao de contas das IAs do Rafael ao Claude Code (13/11/2026). |
| `bin/linhas.py` | linhas - as 3 linhas de trabalho de cada projeto do Rafael (pedido dele, 13/11/2026). |
| `bin/memoria.py` | memoria - a memoria local do univo-windows: le, busca e guarda o que ele aprende (so texto, so neste PC). |
| `bin/pc.py` | pc — a mao do univo-windows no PC do Rafael (o `cel` do celular, versao Windows). F2 do PLANO, 05/11/2026. |
| `bin/projetos.py` | projetos - o Univo especialista em TODOS os projetos do Rafael: mapa, busca em cada linha, leitura e os limites. |
| `hermes/plugins/univo-status/__init__.py` | univo-status: as mensagens de status do Univo no Hermes (18/11/2026), sincronizadas com o celular. |
| `hermes/plugins/univo-status/status_univo.py` | Mensagens de status do Univo: uma logica so para o PC (Hermes) e o celular (Qwen Code e `ia qwen`). 18/11/2026. |
| `instalar.ps1` | Instala o univo-windows no Hermes deste PC (personalidade, skill, bloqueios do irreversivel). |
| `scripts/salvar.ps1` | Salva este projeto no GitHub privado (commit + push), com varredura de segredos antes. |
