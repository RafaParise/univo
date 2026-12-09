# univo-telemetria — desenho (29/11/2026)

Pedido do Rafael: tudo o que ele usa (PC, celular, depois Linux e root) gera telemetria o tempo todo, invisível, leve
(Rust), para alimentar os bancos offline dos dois Univo. Adaptado às regras dele:

1. **Só números e nomes de processo/pacote.** Nunca título de janela, URL, texto, tecla, área de transferência, tela,
   notificação, nome de arquivo (podem ter nome/nota de aluno: regras 7 e 8 do Ordoc).
2. **Toque no celular = contagem + mapa de calor (grade 6×12) por app**; com o teclado aberto, a tela de bloqueio, a
   tela apagada ou o estado desconhecido, o toque é DESCARTADO (só conta "descartados"). Coordenada crua nunca é gravada.
3. **Invisível:** o coletor é `univo-tel-bg.exe` (subsistema windows, sem console) e todo processo que ele chama (adb)
   sai com `CREATE_NO_WINDOW` (0x08000000). Nenhuma janela pode piscar.
4. **Leve (regra de ouro):** o próprio coletor mede o seu custo (`tel.cpu_pct`, `tel.ram_mb`); meta: média < 0,5 % de
   CPU e < 30 MB de RAM no PC; no celular, no máximo 1 chamada `adb shell` a cada 3 s (estado) + 1 a cada 60 s (básico).
5. **Sem administrador, sem driver, sem serviço.** Tarefa agendada no logon do usuário. WinRing0 nunca (o Defender
   bloqueia). Nada de WARP. Nada dentro do repositório do Ordoc.
6. Banco em `%LOCALAPPDATA%\univo-telemetria\tel.db` (fora do git); tópicos `tel-*.md` na memória do univo-windows,
   levados ao celular pelo ciclo de 2 h (`aulas.py exportar --celular`).

## Contrato (já pronto em `src/coleta.rs`)
`trait Fonte { nome(); intervalo(); coletar(&mut Vec<Registro>) -> Result<(), String> }`, e `Registro::{Valor, Evento,
UsoApp, Toque}`. Chave de métrica: `[a-z0-9._]{1,64}` (ex.: `cpu.total_pct`). Detalhe de evento: objeto raso com
números/bool/textos curtos sem `@` nem `://` (`privacidade::detalhe_seguro`). Nome de app sempre por
`privacidade::nome_app`. O motor (`src/motor.rs`) agrega por minuto e grava; erros viram texto no `tel.log`.

## PC (`src/pc.rs`, `pub fn fontes() -> Vec<Box<dyn Fonte>>`)
| Fonte | Intervalo | Registros |
|---|---|---|
| `Sistema` (crate sysinfo 0.40, `System::new()` devolve Result; refresh_specifics só do necessário) | 10 s | `cpu.total_pct`, `cpu.nucleo_max_pct`, `ram.usada_mb`, `ram.disponivel_mb`, `swap.usada_mb`, `rede.rx_kbs`, `rede.tx_kbs` (soma das interfaces sem loopback, delta/tempo), `disco.leitura_kbs`, `disco.escrita_kbs` (soma do disk_usage dos processos), `proc.total`, `sistema.ligado_h`; **custo próprio** `tel.cpu_pct`, `tel.ram_mb` (o processo atual) |
| `PrimeiroPlano` (windows crate: `GetForegroundWindow`, `GetWindowThreadProcessId`, `OpenProcess` + `QueryFullProcessImageNameW`; NUNCA `GetWindowText`) | 2 s | `UsoApp{app, segundos:2}` se a última entrada (`GetLastInputInfo`) foi há < 120 s, senão `UsoApp{app:"(ocioso)"}`; `Evento app_frente {app, anterior}` quando muda; `Valor entrada.ocioso_s` |
| `Processos` | 10 s | diferença de PIDs: `Evento processo_novo {processo, pai, pid, console:bool}` (console = conhost/cmd/powershell/pwsh/python/wscript/cscript/bash: acha quem faz janela piscar), no máximo 60 por minuto; 1 vez por minuto `Evento top_cpu {p1,c1,p2,c2,p3,c3}` |
| `Pdh` (windows crate, Win32_System_Performance: PdhOpenQueryW, PdhAddEnglishCounterW, PdhCollectQueryData, PdhGetFormattedCounterArrayW) | 10 s | `gpu.uso_pct` (soma por tipo de engine de `\GPU Engine(*)\Utilization Percentage`, o maior tipo), `gpu.mem_dedicada_mb`, `gpu.mem_compartilhada_mb` (`\GPU Adapter Memory(*)\...`), `temp.zona_max_c` (`\Thermal Zone Information(*)\Temperature`, em Kelvin → °C; pode não existir: sem erro) |

## Celular pelo adb do PC (`src/android.rs`, `pub fn fontes(serial, Option<Sender<Registro>>)`)
Todo `adb` com `-s serial`, `CREATE_NO_WINDOW`, tempo limite (10 s; mata o processo), saída limitada. Celular fora do
cabo/depuração: `Err("celular fora")` barato (1 `adb get-state`). Nunca `am start`, `input`, `pm`, `settings put` ou
qualquer comando que mude o aparelho; só leitura.
| Fonte | Intervalo | Registros |
|---|---|---|
| `Basico` (UMA chamada `adb shell` juntando: dumpsys battery; dumpsys thermalservice; /proc/meminfo; /proc/loadavg; 1ª linha de /proc/stat; /proc/net/dev; dumpsys power mWakefulness; dumpsys window mCurrentFocus/mCurrentRotation/keyguard; dumpsys wifi RSSI) | 60 s | `bateria.nivel_pct`, `bateria.temp_c`, `bateria.tensao_v`, `bateria.carregando`, `temp.<nome>_c` (do thermalservice, nome saneado), `ram.disponivel_mb`, `cpu.total_pct` (delta do /proc/stat), `carga.1min`, `rede.rx_kbs`, `rede.tx_kbs`, `tela.ligada`, `tela.rotacao`, `wifi.rssi_dbm`; `UsoApp{app: pacote em frente, segundos:60}` com a tela ligada; `Evento rotacao_mudou {de, para}`, `Evento app_frente {app, anterior}` |
| `Sensores` (`dumpsys sensorservice`, a parte de eventos recentes) | 60 s, só com a tela ligada | `sensor.luz_lux`, `sensor.acel_ms2` (módulo), `sensor.proximidade_cm`, e outros sensores com eventos recentes como `sensor.<nome>` saneado (1º valor) |
| `Episodios` (`/data/local/tmp/a12m/episodios.jsonl`, linhas novas desde a última leitura) | 5 min | `Evento a12m_episodio {...}` só com os campos numéricos/curtos |
| Thread `toques` (`adb shell getevent -l` contínuo; `getevent -pl` uma vez para achar a tela de toque e o máximo X/Y) + thread de estado (a cada 3 s: teclado `dumpsys input_method` mInputShown, bloqueio, tela ligada, app em frente) | contínuo | `Toque{app, celula (grade 6×12 do ponto inicial), tipo: toque/toque_longo/deslize}` e `UsoApp{app, segundos:0, toques:1}`; teclado aberto, bloqueio, tela apagada ou estado com mais de 6 s → descarta e soma `Valor toques.descartados 1`. Reconecta a cada 30 s se o cabo sair |

## Recursos, serviços e dispositivos (29/11, 2º pedido: "hub e suas portas usb, cabo ethernet, DMZ, cada recurso e serviço")
| Fonte | Intervalo | Registros |
|---|---|---|
| `pc.servicos` (`EnumServicesStatusExW`) | 60 s | `servicos.total`, `servicos.rodando`; `Evento servico_mudou {servico, de, para}` (até 30 por coleta; sufixo por usuário tirado) |
| `pc.usb` (CfgMgr: `CM_Get_Device_ID_ListW` "USB" presentes + `DEVPKEY_Device_LocationInfo`) | 15 s | `usb.aparelhos`, `usb.hubs`; `Evento usb_conectado/usb_desconectado {vid, pid, descricao, porta, hub, e_hub}`. Número de série NUNCA sai |
| `pc.adaptadores` (`GetIfTable2`, sem camadas de filtro) | 10 s | por adaptador (nome vira chave): `rede.if.<nome>.conectado`, `.link_mbps`, `.rx_kbs`, `.tx_kbs`, `.erros`; `Evento adaptador_mudou/novo/sumiu` (Ethernet do hub = `ethernet_usb`). Sem MAC nem IP |
| `fortigate` (lê o JSONL do univo-sync; ver `FORTIGATE-E-SERVIDOR.md`) | 60 s | dispositivo `fgt`: CPU, memória, sessões, cada porta com link/velocidade/tráfego/erros, DHCP; `porta_mudou`, `dmz_conserto`; no PC `rede.ping.*` |
| scripts (dentro de `pc.sistema` + `pc.processos`) | 10 s | só dos interpretadores (cmd, PowerShell, Python, wscript, bash) a linha de comando é lida UMA vez para tirar o NOME do arquivo do script e a origem (`area_de_trabalho`, `projetos`, `ferramentas`, `outro`); `scripts.rodando`; `Evento script_fim {script, origem, segundos, cpu_s, ram_max_mb}`. Argumentos e caminho nunca saem. Script de menos de 10 s pode não aparecer |
| `android.sistema` (1 `adb shell`, < 1 s) | 120 s (apps instalados a cada 30 min) | `usb.conectado/modo_host/dados_host/fornece_energia`, `rede.ativa.{wifi,celular,vpn,ethernet,usb}` (o `grep -o` roda NO celular: nome da rede, BSSID, MAC e IP nunca saem), `wifi.link_mbps`, `wifi.freq_mhz`, `rede.eth_interfaces`, `servicos.rodando/pacotes`, `ligacao.{screenstream,kdeconnect,localsend,termux}_servicos` (as funções de ligar o celular a outro aparelho: `link` do Univo), `entrada.{gamepads,teclados,mouses}_externos`, `entrada.bluetooth/usb`, `bluetooth.ligado`, `apps.instalados`, `proc.total`; `Evento aparelho_ligado/desligado {tipo, barramento, vid, pid, modelo}` (054c:0ce6 = DualSense do PS5; GameSir, Xbox, Nintendo) e `conexao_mudou` |

A trava só-leitura do `adb shell` (`so_leitura`) ignora o que está entre aspas simples (texto puro do `grep`); comando
entre aspas (`'rm' x`) continua recusado. Medido em 29/11: coletor com 12 fontes = 0,0x % de CPU e 18 MB.

**Chega ao Claude Code:** o gancho SessionStart (`univo-windows/bin/contas.py resumo`) imprime 1 linha com os números
de 24 h (CPU e RAM livre do PC, bateria do A12, FortiGate e DMZ, scripts medidos, custo do coletor).

## Como o PC chega no celular (as 5 vias; 29/11, pedidos do Rafael: "devem saber sempre dessas opções" e "todos devem funcionar via dados móveis, Wi-Fi, cabo, hotspot, Bluetooth, Ethernet/DMZ, mesmo offline")
A escolha é a MESMA do `C:\Android Embeeded\scripts\adb-remoto.py garantir` (nunca dois aparelhos no adb: escolhida
uma via, as outras conexões de rede do celular são soltas). Refeita a cada 60 s; pela rede, a cada 15 s confere o cabo.
Ordem (as 4 primeiras SEM internet):
1. **Cabo USB** (serial `SERIAL0001`), via 0.
2. **DMZ do FortiGate** (`IP_DO_CELULAR:5555`, hub Ugreen na porta DMZ), via 1. Medido: 16 ms.
3. **Rede local** (o Wi-Fi da mesma rede de casa), via 3: o IP do celular aprendido quando ele estava ligado, em
   `%LOCALAPPDATA%\univo-telemetria\a12-enderecos.txt` (só no PC, nunca na telemetria; o `adb-remoto.py` grava).
4. **Gateway** (o PC no hotspot, no Bluetooth/PAN ou na ancoragem USB do celular: o celular é o gateway do PC, achado
   pelo `route print -4`), via 4. Cobre o Bluetooth sem código à parte, quando ele for ligado.
   **Risco aceito (29/11/2026, alerta da revisão de segurança automática):** nas vias 3 e 4 o celular é reconhecido pelo
   `ro.serialno` que ele mesmo informa (`getprop`), e isso não é autenticação: um aparelho hostil na mesma rede, com a
   5555 aberta e o serial do A12, passaria por ele. O que limita o estrago: o SSH em 8022 confere a chave do servidor
   (`StrictHostKeyChecking=accept-new` com a chave do Termux já guardada recusa outra), a ponte de volta 20140 só sobe
   pelo cabo e pela DMZ, e o pior que sobra é telemetria falsa ou o OmniRoute de reserva em 20129 falando com outro.
   Exige ataque mirado (rede compartilhada + serial conhecido). Para fechar de vez: depuração sem fio com pareamento
   (`adb pair`, TLS do Android 11+) no lugar da 5555 aberta, ou desligar a via 4 numa rede que não seja de casa.
5. **Tailscale** (`100.64.0.2:5555`), via 2: dados móveis e qualquer Wi-Fi, precisa de internet. O coletor PAUSA a
   telemetria nos dados móveis (franquia); a ligação sob demanda (`adb-remoto.py garantir`, que o `termux.ps1` chama)
   continua valendo neles.
Túneis mantidos pela via escolhida (o coletor refaz quando a via muda e de 10 em 10 min; o `garantir` também):
- `adb forward 8022` = SSH do Termux em `127.0.0.1:8022` do PC; `adb forward 20129` = servidor do celular (OmniRoute
  de reserva, `cel servidor`) em `127.0.0.1:20129` do PC. Forward só o PC enxerga.
- `adb reverse 20140` = a ponte do PC em `127.0.0.1:20140` do celular, SEM internet. O reverse escuta em todas as
  interfaces do celular: só pelo cabo e pela DMZ (casa); nas outras vias é removido. Desde 29/11/2026 é a 20140 (e não
  mais a 20130), a única porta da ponte que responde ao `/saude?desafio`: a 20130 também está na tailnet
  (`tailscale serve`), e um app no celular podia repassar o desafio ao PC por ela e devolver a prova certa. Os reverses
  antigos são removidos sempre: o da 20130 e o da 20132 (a 20132 é do OmniRoute, não da ponte; das 18:41 às 18:46 de
  29/11 ela levou o celular ao OmniRoute do PC, até ser trocada pela 20140, que só a ponte usa).
- No celular, `cel pc-url` escolhe a ponte: a local (pelo adb) se responder, senão a Tailscale; `caixa`, `guarda`, `ia`,
  `memoria`, `telemetria` e o `cel` usam isso.
Eventos: `ligacao_mudou {de, para}`, `ligacao_caiu {de, motivo: fora|dados_moveis}`, `ligacao_voltou {via, fora_s}`
(o tempo até religar mede se a reconexão automática funciona) e `rede_celular {rede, internet, ha_s}`: cada troca da
rede principal do celular, anotada NA HORA pelo app Botões em `/sdcard/Android/media/br.kit.botoes/rede.jsonl` (só tipo e
internet; nunca IP, nome de rede ou MAC). Métrica `adb.via`. Seção "Conectividade PC <-> celular" no `tel-a12.md`.
Teclas de volume e brilho (app Botões 2.5, 29/11): `botoes.jsonl` na mesma pasta vira os eventos `botoes_brilho_minimo`
{ligado, origem}, `botoes_lanterna` {modo, origem} e `botoes_brilho_desfeito` {de, para} (só a lista fechada de campos);
seção "Teclas de volume e brilho" no `tel-a12.md`.
A porta 5555 cai quando o celular reinicia; religa com o cabo (`depuracao-sem-fio.py porta5555`) ou pelo `cel` no Wi-Fi.

## Próximos (ordem decidida)
1. Scripts do celular (`cel`, `link`, `guarda` do celular-kit) gravarem 1 linha JSON por uso (duração e resultado, sem
   argumento). O caminho já existe: o app Botões grava em `/sdcard/Android/media/br.kit.botoes/` e o coletor lê pelo adb
   (29/11: `rede.jsonl`); os scripts do Termux mandariam a linha pelo app (RUN_COMMAND ao contrário) ou pelo media dele.
2. Correlação pronta para as IAs: "controle Bluetooth ligado x Wi-Fi 2,4 GHz caindo" (lição antiga do QWEN.md),
   "DMZ caindo x cabo do hub", "RAM livre do PC < 500 MB x qual processo".
3. Tomada medidora (compra opcional) para energia do FortiGate e do PC.

## Futuro (não agora)
- **Linux** (Bazzite no mesmo PC): mesmo binário com `pc.rs` para Linux (`/proc`, `/sys/class/hwmon` k10temp Tctl, amdgpu).
- **Root no A12**: desbloquear o bootloader apaga o aparelho e queima o Knox (irreversível) [Provável]; decisão do Rafael.
  Com root: `/sys/class/thermal`, `/proc/net`, batterystats completos, num binário no próprio celular (base: a12m).
- **Ponte de volta**: o celular manda as amostras da sentinela/a12m pela ponte (rota nova com token e teto) quando
  estiver sem cabo; hoje o PC puxa pelo adb.
