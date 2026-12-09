# Modo servidor: PC + celular (e um celular dedicado no futuro)

Pedido do Rafael (02/12/2026): PC e celular trabalham juntos como servidores em casa (Wi-Fi, Ethernet ou DMZ).
**05/12/2026 (regra nova dele): só na MESMA rede do PC.** Pela Tailscale/dados móveis o PC não dá o aval
(`servidor.py`), e o celular desliga sozinho na troca de rede (`cel rede mudou` → `cel rede local`) e religa ao voltar. Pausa com ARENA, jogo, OBS ou gravação. PC desligado = servidor do celular
desligado. Deixar pronto para outro celular virar servidor dedicado.

## Como funciona (em produção desde 02/12)
| Peça | Onde | O que faz |
|---|---|---|
| `bin/servidor.py ciclo` | PC, timer `univo-servidor.timer` (60 s) | vê se há jogo/OBS/gravação no PC (`servidor.json` › `pc_pesados*`), acha o celular (`adb-remoto.py garantir`: cabo, DMZ, Wi-Fi ou Tailscale), vê o app da frente do celular e grava `ts=<agora> ativo=0/1` em `/data/local/tmp/univo-servidor.aval`; com o PC pesado, pausa os timers de `pc_timers_pausar` |
| `service.sh` do módulo Magisk `univo-sistema` | celular, a cada 60 s | aval com até 300 s e `ativo=1` e nada de `cel_pesados` na frente = `cel servidor ligar` (OmniRoute 20129, pelo Termux); senão, `cel servidor desligar`. Só age na troca. Estado: `su -c sh /data/adb/modules/univo-sistema/service.sh --estado` |
| Distribuição de carga | OmniRoute | PENDENTE: o OmniRoute do celular só atende com as chaves PRÓPRIAS dele (o Rafael cria e cola em `omniroute-celular.ps1 -Ativar`). Depois disso, o PC usa o celular como mais um destino (127.0.0.1:20129 pelo adb) e vice-versa; se um some, o outro segue (o aval velho já desliga o lado do celular) |

Desligar tudo: `python3 bin/servidor.py remover` (PC) e apagar `/data/local/tmp/univo-servidor.aval` (o celular
desliga o servidor em até 5 min). Registro: `~/.local/state/univo-servidor/registro.log`.

## Celular no cabo, porta 3 do roteador (sem o FortiGate)
O A12 já usa adaptador USB-C Ethernet (`eth0`, hoje IP_DO_CELULAR na DMZ do FortiGate) [Certo: `ip addr` em 02/12].
Sem o FortiGate: o mesmo cabo na porta 3 do roteador da operadora; o celular pega IP do DHCP do roteador.
1. Reserve um IP fixo para o MAC do adaptador no roteador (o MAC fica fora de arquivo).
2. Troque o destino do adb no `adb-remoto.py` (via "dmz") pelo IP novo; o servidor continua igual.
3. Exposição para fora (porta 55440 do repasse do ARENA) passa a ser no roteador, não no FortiGate.

## Outro celular como servidor dedicado (quando houver)
Pré-requisito: Android com depuração USB; root é opcional (sem root não há módulo Magisk, então o laço roda pelo
Termux:Boot).
1. `copia-a12.py` não serve para outro aparelho: instale só Termux, Termux:API, Termux:Boot e Tailscale (F-Droid).
2. `ponte-pc.ps1`/kit do Termux (`scripts/celular-kit`) com `cel servidor` e as chaves PRÓPRIAS do aparelho
   (regra: chave de provedor nunca copiada do PC).
3. Com root: Magisk + módulo `univo-sistema` (o mesmo `service.sh`); sem root: um `~/.termux/boot/servidor` que
   faz o mesmo laço lendo o aval por `adb`/arquivo compartilhado.
4. No PC: novo serial em `adb-remoto.py` e uma linha em `servidor.json` (aparelho, vias, pesados).
5. Modo "só servidor": tela apagada, economia de bateria com carregador, `stay_on_while_plugged_in=0`, sem apps
   pessoais. Nada além de servidor.

## Servidor sem tela (PC novo, futuro)
Instalador Debian 13.8 netinst conferido (SHA512) em `~/Backups/servidor-debian/`. Partição no SSD Kodak: "sim"
dado pelo Rafael, adiada por ele (02/12). Controle pelo PC (SSH + Tailscale), sem monitor.
