# FortiGate 60D, servidor equivalente e lista de compras (pesquisa de 29/11/2026)

Pedido do Rafael: o FortiGate gera telemetria de tudo; as IAs sabem montar um servidor com a mesma capacidade numa
máquina DDR3 com placas de rede, com a lista de compras (Mercado Livre, Magazine, AliExpress, Amazon), e como
melhorar o FortiGate. Marcação: [Certo] = conferido na fonte; [Provável] = fonte secundária; [Palpite] = sem fonte.
Preço muda todo dia: conferir no dia da compra. Comandos de FortiGate: só texto para o Rafael aplicar no console.

## O que já é coletado hoje (univo-telemetria, dispositivo `fgt`)

A tarefa Telemetria-Bancada (univo-sync `scripts/telemetria.py`, a cada 5 min, API do FortiOS 5.4 com a senha só no
`.env`) grava o JSONL do dia; o coletor `univo-tel-bg` lê as linhas novas e grava: `cpu.total_pct`, `ram.uso_pct`,
`sessoes.total`, `sessoes.novas`, por porta (`dmz`, `wan1`, `wan2`, `internal2`, `modem`) `if.<porta>.link`, `.mbps`,
`.rx_kbs`, `.tx_kbs`, `.erros`, `dhcp.<porta>.enderecos`, o evento `porta_mudou` (ex.: a DMZ do A12 caiu) e
`dmz_conserto`; no PC, `rede.ping.<alvo>.perda_pct` (FortiGate, A12 na DMZ, roteador, DNS). Temperatura e energia:
o 60D não tem sensor na API; energia só com tomada medidora (item (e) da lista).

## FortiGate 60D: telemetria possível e como melhorar

**Resumo:** O FortiGate 60D com FortiOS 5.4.10 tem três fontes de telemetria que o coletor pode ler sozinho: a API /monitor (já usada), o SNMP v2c/v3 só de leitura (MIB da Fortinet e IF-MIB) e o syslog. O aparelho não mede energia nem temperatura, então isso só dá para medir de fora, com uma tomada que mede consumo (Tuya local) ou com um wattímetro. Pelo datasheet ele gasta em média 11,7 W, no máximo 14 W.

Sobre atualizar: o teto do 60D é o 6.0.18 [Provável], pelo caminho 5.4.10 → 5.6.x → 6.0.x. Só que tanto o aparelho quanto o 6.0 já estão fora de suporte, então atualizar não traz nenhuma correção de segurança. E com cerca de 1,8 GB de RAM [Provável] cresce o risco do modo de conservação ("conserve mode"), em que o aparelho corta funções quando falta memória.

Números oficiais para comparar com um servidor caseiro [Certo, datasheet]: firewall de 1,5 Gbps, IPS de 41 Mbps no tráfego misto, IPsec de 1 Gbps, 500 mil sessões e 4 mil sessões novas por segundo.

Sobre a LAN2, os endpoints de sessão, ARP, DHCP e usuário e o log de tráfego (forward-traffic) trazem dados de cada aparelho. Eles só podem ser contados na memória e descartados na hora. O caminho mais seguro é medir a LAN2 pelos contadores da interface e das regras de firewall (policies).

Não consegui abrir o manual da API REST do 5.4, porque ele fica no FNDN, que pede conta. Por isso a lista de endpoints do 5.4 está quase toda como [Palpite], e proponho uma sondagem que grava só o código HTTP e os nomes dos campos. Fiz 24 chamadas de ferramenta.

### (1) API monitor: o que existe no 5.4 e o que cada endpoint devolve

Confirmados:
- /api/v2/monitor/firewall/session (e /close) já existe no 5.4 [Certo]. Devolve uma lista de sessões com IP e porta de origem e destino, ou seja, dado de cada aparelho. Na LAN2 o coletor só pode contar e somar bytes na memória, sem gravar nada.
- /api/v2/monitor/firewall/policy [Provável]. Por regra traz policyid, active_sessions, bytes, packets, hit_count, first_used e last_used (em formato epoch). É a melhor fonte para a LAN2, porque o total vem por regra e não por aparelho.

Candidatos que não conferi no 5.4 [Palpite]: vpn/ipsec (túneis, bytes de entrada e saída, estado), vpn/ssl (usuários conectados), system/ha-statistics (não serve sem cluster), system/fortiguard/server-info e license/status (assinaturas), system/firmware, router/ipv4 (tabela de rotas), log/current-disk-usage, user/firewall (usuários autenticados, que é dado pessoal), system/arp (traz MAC, então na LAN2 só a contagem) e wifi/client (o 60D não tem Wi-Fi). Os de FortiView (fortiview/statistics) parecem ter chegado só no 6.x [Palpite].

Como resolver a dúvida sem risco: uma sondagem só de leitura que faz GET em cada caminho candidato e grava apenas o código HTTP e os nomes das chaves do JSON, nunca os valores, como pede a regra 8.

Para o Rafael rodar à mão no console (texto, nada executado no aparelho): 'get system performance status' (CPU, memória, taxa de sessões, uso de rede, vírus e IPS bloqueados), 'get hardware status' (CPU, RAM e flash), 'get hardware nic <porta>' (erros e estado do link) e 'diagnose hardware sysinfo conserve' (estado do modo de conservação).

Certeza: Misto: [Certo] firewall/session; [Provável] firewall/policy; [Palpite] os demais

Fonte: https://community.fortinet.com/t5/Support-Forum/Rest-api-usage/m-p/64247 ; https://community.fortinet.com/t5/Support-Forum/FortiOS-CLI-for-Firewall-Policy-Usage-amp-Hit-Counts/m-p/354833 ; https://community.fortinet.com/t5/Support-Forum/Fortigate-API-date-format/m-p/175 ; https://community.fortinet.com/fortigate-3/technical-note-system-resources-debug-commands-improvements-on-fortios-v5-4-95602 ; manual 5.4 (não lido): https://fndn.fortinet.net/index.php?/documents/file/9-fortios-54-rest-api-reference-541/

### (2) SNMP: OIDs da FORTINET-FORTIGATE-MIB

Todos ficam sob .1.3.6.1.4.1.12356.101.4.1 e se consultam com .0 no fim. Os números estão confirmados na MIB [Certo]; se o 5.4 responde a cada um eu não testei.

Sistema:
- .1 fgSysVersion
- .3 fgSysCpuUsage (%)
- .4 fgSysMemUsage (%)
- .5 fgSysMemCapacity (KB)
- .6 fgSysDiskUsage e .7 fgSysDiskCapacity
- .9 e .10 fgSysLowMem (uso e capacidade)
- .20 fgSysUpTime (centésimos de segundo)
- .23 fgSysRebootReason (pode não existir no 5.4) [Palpite]

Sessões:
- .8 fgSysSesCount (sessões ativas)
- .11, .12, .13 e .14 fgSysSesRate1, 10, 30 e 60 (sessões novas por segundo, na média de 1, 10, 30 e 60 minutos)
- .15 a .19: as mesmas contagens para IPv6
- Os objetos Npu (.24 em diante) e fgDataCpu/Mem (.34 e .35) são de modelos mais novos e não valem para o 60D.

Segurança, por VDOM:
- fgIpsIntrusionsDetected = .1.3.6.1.4.1.12356.101.9.2.1.1.1
- fgAvVirusDetected = .1.3.6.1.4.1.12356.101.8.2.1.1.1
- fgAvVirusBlocked = .8.2.1.1.2
São contadores (Counter32) desde a última inicialização. Também são só contagens, sem dado pessoal.

IF-MIB (padrão, não conferi nesta pesquisa) [Provável]:
- ifHCInOctets 1.3.6.1.2.1.31.1.1.1.6 e ifHCOutOctets .10 (bytes de 64 bits por interface)
- ifInErrors 1.3.6.1.2.1.2.2.1.14 e ifOutErrors .20
- ifOperStatus 1.3.6.1.2.1.2.2.1.8
- ifHighSpeed 1.3.6.1.2.1.31.1.1.1.15

Temperatura e energia: a MIB tem uma tabela de sensores de hardware (fgHw), mas no 60D ela deve vir vazia [Palpite].

Certeza: [Certo] números dos OIDs Fortinet; [Provável] IF-MIB; [Palpite] presença de cada OID no 5.4

Fonte: https://mibs.observium.org/object/FORTINET-FORTIGATE-MIB/fgSysUpTime ; https://mibs.observium.org/object/FORTINET-FORTIGATE-MIB/fgSysSesRate1 ; https://community.fortinet.com/t5/Support-Forum/Fortigate-SNMP/m-p/255410 ; https://mibs.observium.org/object/FORTINET-FORTIGATE-MIB/fgIpsLowSevDetections ; https://mibs.observium.org/object/FORTINET-FORTIGATE-MIB/fgAvVirusBlocked

### (2b) Texto de CLI para o Rafael revisar: SNMP só de leitura, só para 10.0.20.100

Isto é só texto para revisar. Troque <porta_do_PC> pela interface onde fica a rede 10.0.20.x. Antes de mexer, rode 'show system interface <porta_do_PC>' para copiar a lista atual de allowaccess.

config system snmp sysinfo
 set status enable
 set description "FG60D-bancada"
end
config system snmp community
 edit 1
  set name "<comunidade-longa-aleatoria>"
  set query-v1-status disable
  set query-v2c-status enable
  set trap-v1-status disable
  set trap-v2c-status disable
  config hosts
   edit 1
    set ip 10.0.20.100 255.255.255.255
    set interface "<porta_do_PC>"
    set host-type query
   next
  end
 next
end
config system interface
 edit "<porta_do_PC>"
  set allowaccess <lista atual> snmp
 next
end

Alternativa SNMPv3, melhor porque o v2c manda a comunidade em texto aberto [Palpite quanto à sintaxe exata no 5.4]:
config system snmp user
 edit "coletor"
  set queries enable
  set security-level auth-priv
  set auth-proto sha
  set auth-pwd <senha1>
  set priv-proto aes
  set priv-pwd <senha2>
 next
end

No v3 não achei como restringir a consulta a um único host no 5.4, então a restrição de origem fica pela interface ou pelos trusted hosts.

Nunca habilite snmp em allowaccess da WAN nem da LAN2. Depois que o Rafael aplicar, teste do PC com 'snmpget -v2c -c <comunidade> <ip_do_FG> 1.3.6.1.4.1.12356.101.4.1.3.0'. Sem snmp em allowaccess, a consulta só dá timeout.

Certeza: [Provável] estrutura (help 5.2/5.4 e exemplo 7.2); [Palpite] sintaxe v3 no 5.4

Fonte: https://help.fortinet.com/fos50hlp/52data/Content/FortiOS/fortigate-IPv6-52/IPv6 Configuration/Config_Hosts_Send_Queries_Receive_Traps.htm ; https://docs.fortinet.com:443/document/fortigate/7.2.5/cli-reference/55620 ; https://community.fortinet.com/t5/Support-Forum/SOLVED-Unable-to-poll-the-firewall-with-SNMP/m-p/52060

### (3) Syslog e log de tráfego, e o risco de dado de aluno

No 5.4 a configuração fica em 'config log syslogd setting', com status, server, port 514, facility, csv e reliable, mais 'config log syslogd filter' com severity, forward-traffic e local-traffic [Provável]. Existem também o syslogd2 e o syslogd3. No 6.0 o 'reliable' virou 'mode'.

O risco: o forward-traffic manda uma linha por sessão, com IP e MAC de origem, às vezes o nome do aparelho, o destino e a URL ou o app. Na LAN2 isso é exatamente o dado de aparelho de aluno.

O que recomendo:
(a) Deixar forward-traffic desligado e ligar só os eventos do sistema e o local-traffic, que é o tráfego para o próprio FortiGate.
(b) Se um dia precisar do tráfego, o receptor local agrega na hora (total por interface, regra e hora, mais o número de origens distintas) e descarta a linha crua sem gravar no disco. Mesmo assim, o volume da LAN2 já sai dos contadores das regras (API) e do IF-MIB, sem log nenhum.

Texto para revisar:
config log syslogd setting
 set status enable
 set server 10.0.20.100
 set port 514
 set facility local7
end
config log syslogd filter
 set severity information
 set forward-traffic disable
 set local-traffic enable
end

Certeza: [Provável] sintaxe 5.4; risco = análise própria

Fonte: https://help.fortinet.com/fos50hlp/54/Content/FortiOS/fortigate-logging-reporting-54/config-log-advanced.htm ; https://community.fortinet.com/t5/Support-Forum/How-to-send-Forward-Traffic-logs-to-syslog/m-p/58069 ; https://docs.fortinet.com/document/fortigate/6.0.0/Handbook/379128/advanced-logging

### (4) Energia e temperatura

Consumo pelo datasheet [Certo]: o 60D comum gasta 11,7 W em média e 14 W no máximo, e dissipa 40 BTU/h. A versão 60D-POE gasta de 27,4 a 45,2 W. Pela minha conta, 11,7 W × 720 h dá cerca de 8,4 kWh por mês. A fonte de 12 V 2,5 A aguenta até 30 W, ou seja, tem folga.

Tomada Tuya lida pela rede local com tinytuya [Provável], nos datapoints (DPS) mais comuns:
- DPS 18 = corrente (mA)
- DPS 19 = potência (W ÷ 10)
- DPS 20 = tensão (V ÷ 10)
- DPS 17 = energia somada
Para atualizar os valores, use updatedps([17,18,19,20]). A escala muda de modelo para modelo, então confira com uma carga conhecida.

Para a tinytuya funcionar é preciso a local_key, que sai do assistente (wizard) com uma conta grátis de desenvolvedor da Tuya. Confira se não pede cartão [Palpite].

Com carga baixa, perto de 12 W, uma tomada barata erra bastante [Palpite]. A medida inclui a perda da fonte. Um wattímetro de tomada serve de conferência manual.

Temperatura: o 60D não tem sensor, então a saída é um sensor externo (termômetro Wi-Fi/Tuya ou DS18B20) colado na carcaça [Palpite].

Certeza: [Certo] consumo; [Provável] DPS Tuya; [Palpite] precisão e conta Tuya

Fonte: https://www.quickserv.co.th/sheet/20160129-060747.pdf ; https://www.shi.com/product/35749888/Fortinet-FortiGate-60D ; https://github.com/jasonacox/tinytuya/issues/282 ; https://github.com/dulfer/localtuya-device-datapoints

### (5) Até que versão o 60D vai, o caminho e os riscos

Última versão para o 60D: 6.0.18, segundo o fórum da Fortinet [Provável]. O FG-60D aparece nas notas de lançamento do 6.0.x [Certo para 6.0.17].

Caminho de atualização: o 5.4.10 é o ponto de parada indicado, dele vai para 5.6.x (há relato de pular direto para 5.6.6) e daí para 6.0.x [Provável]. Antes, conferir no Upgrade Path Tool da Fortinet.

Baixar o firmware pede login no portal da Fortinet, e há relatos de que pede contrato de suporte ou de que foi negado por o aparelho estar em fim de vida [Provável].

Ciclo de vida:
- Fim de venda do 60D em 23/09/2018 e fim de suporte em 23/09/2023 [Provável, site de terceiros].
- FortiOS 6.0: fim das correções em 29/03/2021 e fim de suporte em 29/09/2022 [Provável].
- Ou seja, nem o 5.4 nem o 6.0 recebem correção de segurança.

Memória: o 60D está na lista de modelos com até 2 GB que entram no modo de conservação. O banco de serviços de internet (ISDB) cresceu em outubro de 2023, e os modelos pequenos já rodam com 70 a 75% de memória ocupada [Provável]. O manual do 6.0 põe o limite vermelho em 88% [Provável; há fonte que diz 95%].

O que ajuda: atualizações de FortiGuard fora do horário, inspeção em flow em vez de proxy, menos log em memória e sessões com tempo menor.

Resumo honesto:
- Atualizar só vale pela API mais rica do 6.0.
- Não traz segurança e aumenta o uso de memória.
- Antes, fazer backup da configuração e guardar a imagem 5.4.10 para voltar.
- O painel de administração nunca fica exposto na WAN.

Certeza: [Provável] (fórum e terceiros; a página oficial de ciclo de vida não foi lida)

Fonte: https://community.fortinet.com/t5/Support-Forum/Firmware-for-Fortigate-60D/td-p/337499 ; https://docs.fortinet.com/document/fortigate/6.0.17/fortios-release-notes ; https://community.fortinet.com/support-forum-92/upgrade-fortigates-5-4-x-5-6-10-11-or-6-0-6-5486 ; https://endoflife.ai/fortigate-appliances/FortiGate-60D ; https://eol.network/fortinet/fortios/6.0 ; https://community.fortinet.com/t5/Support-Forum/FortiOS-End-of-Life-Overview/m-p/329845 ; https://community.fortinet.com/t5/FortiGate/Technical-Tip-Low-end-FortiGate-models-with-RAM-2GB-entering/ta-p/295489 ; https://docs.fortinet.com/document/fortigate/6.0.0/handbook/681934/conserve-mode

### (6) Capacidade oficial do 60D, para comparar com um servidor caseiro

Pelo datasheet [Certo]:
- Firewall: 1,5 Gbps com pacotes UDP de 1518, 512 e 64 bytes, 2,2 Mpps e 4 µs de latência.
- Sessões: 500 mil simultâneas e 4 mil novas por segundo (a revenda SHI diz 3.200).
- Regras: 5 mil policies.
- IPsec: 1 Gbps, 200 túneis entre gateways e 500 de clientes.
- SSL VPN: 30 Mbps e 100 usuários.
- IPS: 200 Mbps com HTTP e 41 Mbps no tráfego misto, que é o número realista.
- Antivírus: 35 Mbps em proxy e 50 Mbps em flow, segundo a revenda [Provável].
- Portas: 10 GE RJ45 (7 internas, 2 WAN e 1 DMZ).
- Chip: FortiASIC SoC2.

Hardware por dentro [Provável, tabela de terceiro]: FortiSOC2 de 1 núcleo, 1839 MB de RAM e 3879 MB de flash, sem disco.

Para a comparação: um PC DDR3 com 4 núcleos e placas Intel de 1 GbE costuma passar de 1 Gbps no firewall simples, e o IPS em software é o ponto que mais pesa [Palpite, sem medida]. Essa conta tem que ser confirmada pela regra de ouro, medindo antes e depois.

Certeza: [Certo] datasheet; [Provável] hardware interno e AV; [Palpite] comparação com PC

Fonte: https://www.quickserv.co.th/sheet/20160129-060747.pdf ; https://www.shi.com/product/33290909/Fortinet-FortiGate-60D ; https://avfirewalls.com/datasheets/FortiGate/FortiGate-60D-FortiWifi-60D.pdf ; https://yurisk.info/2021/03/14/Fortigate-Firewalls-Hardware-CPU-model-and-number-Memory-size-datasheet-table/

### Alertas

- LAN2 (alunos menores): firewall/session, system/arp, system/dhcp com detalhe, user/* e o syslog forward-traffic trazem IP, MAC, nome ou destino de cada aparelho. Só contar na memória e descartar. Para o volume da LAN2, preferir os contadores das regras e do IF-MIB.
- Todo comando de CLI acima é só texto para o Rafael revisar e aplicar no console. Nada foi executado no FortiGate. Nunca habilitar snmp, https ou ssh em allowaccess da WAN nem da LAN2.
- O SNMPv2c manda a comunidade em texto aberto. Usar uma comunidade longa, aleatória e restrita ao 10.0.20.100, ou passar para o v3.
- Não consegui abrir o manual da API REST do 5.4 (fica no FNDN, que pede conta). A lista de endpoints além de session e policy é [Palpite]: confirmar com a sondagem que grava só o código HTTP e os nomes das chaves.
- O 60D (fim de suporte em 2023) e o FortiOS 6.0 (fim de suporte em 2022) não recebem mais correção de segurança [Provável]. Atualizar para 6.0.18 não resolve isso e aumenta o risco do modo de conservação com cerca de 1,8 GB de RAM.
- Antes de qualquer atualização: backup da configuração, imagem 5.4.10 guardada para voltar e conferência no Upgrade Path Tool. O download pode pedir contrato de suporte.
- O consumo de 11,7 W é do 60D comum, não do 60D-POE. Uma tomada Tuya barata pode errar bastante com uma carga tão baixa, então conferir com um wattímetro.

## Servidor equivalente numa máquina DDR3

**Resumo:** A melhor opção é o OPNsense num desktop usado com i5 de 3ª ou 4ª geração, 8 GB de DDR3, SSD e placa de rede Intel I350 ou 82576 [Provável]. Ele tem API oficial em JSON, plugins oficiais de telemetria (node_exporter, Telegraf, SNMP, ntopng) e NetFlow, além de Suricata, FQ-CoDel, WireGuard, IPsec e OpenVPN. Nenhum dos quatro sistemas exige AES-NI [Certo]. Em relação ao 60D, ganha muito em IPS: de 300 a 700 Mbps contra 41 Mbps no tráfego misto [Provável]. Em troca, gasta de 20 a 40 W contra 11,7 W [Provável]. O pfSense CE não tem API oficial, o IPFire só ganhou WireGuard em 2025 e o OpenWrt não tem Suricata oficial. Para as IAs, a telemetria sai do node_exporter e de um usuário de API só de leitura. Na LAN2, só contagens: sem NetFlow e sem relatório por aparelho. A energia só se mede com uma tomada medidora.

### Recomendação: OPNsense

Recomendo o OPNsense, por quatro motivos. (1) É o único dos quatro com API oficial (JSON por HTTP, chave e segredo, URL /api/<modulo>/<controlador>/<comando>). (2) Já traz NetFlow v5/v9 com o Insight, o modelador FQ-CoDel, Suricata, WireGuard, IPsec e OpenVPN. (3) Tem plugins oficiais de telemetria: os-node_exporter (Prometheus), os-telegraf, os-net-snmp, os-ntopng, Netdata, Zabbix e Hwprobe. (4) Roda bem num i5 DDR3. O pfSense CE não tem API oficial (o pacote REST é da comunidade e precisa ser reinstalado a cada atualização). O IPFire só ganhou WireGuard em junho de 2025 e não tem API. O OpenWrt x86 não tem pacote oficial do Suricata.

Certeza: [Certo] API e plugins do OPNsense; [Certo] pfSense sem API oficial; [Certo] WireGuard no IPFire desde o Core 195

Fonte: https://docs.opnsense.org/development/api.html ; https://www.thomas-krenn.com/en/wiki/OPNsense_plugins ; https://github.com/pfrest/pfSense-pkg-RESTAPI/discussions/500 ; https://www.linuxtoday.com/blog/ipfire-2-29-core-update-195-firewall-brings-native-wireguard-support/ ; https://forum.openwrt.org/t/adding-package-suricata/40026

### Requisitos mínimos e recomendados

OPNsense: mínimo de CPU dual-core de 1 GHz, 3 GB de RAM e 4 GB de disco; recomendado CPU multinúcleo de 1,5 GHz, 8 GB de RAM e SSD de 120 GB. pfSense: CPU amd64, 1 GB de RAM e 8 GB de disco (a própria Netgate avisa que o mínimo não serve para todos os casos). IPFire: 1 GHz, 1 GB de RAM (8 GB com proxy, filtro e IPS ligados) e 2 a 4 GB de disco. OpenWrt x86: não há mínimo oficial para x86; o disco quase nunca é problema e 128 MB de RAM é o mínimo para roteador comum. Com Suricata, conte com muito mais.

Certeza: [Certo] OPNsense, pfSense e IPFire (documentação oficial); [Provável] OpenWrt

Fonte: https://docs.opnsense.org/manual/hardware.html ; https://docs.netgate.com/pfsense/en/latest/hardware/minimum-requirements.html ; https://www.ipfire.org/docs/hardware/requirements ; https://openwrt.org/docs/guide-user/installation/openwrt_x86

### AES-NI

Nenhum dos quatro exige AES-NI. O pfSense chegou a anunciar a exigência para a 2.5 e voltou atrás. O OPNsense diz que o AES-NI só melhora o desempenho (VPN). Os i5 de 3ª e 4ª geração (por exemplo, i5-3470 e i5-4590) têm AES-NI.

Certeza: [Certo] não é obrigatório; [Provável] os i5-3470/4590 têm AES-NI (não conferi no ark.intel nesta busca)

Fonte: https://www.netgate.com/blog/more-on-aes-ni ; https://forum.opnsense.org/index.php?topic=5097.0

### Placas de rede

Prefira Intel. A documentação do OPNsense diz que as Intel são confiáveis e gastam menos CPU. No FreeBSD, as I350, I340, 82576 e I210 usam o driver igb, maduro. As I225 e I226 (igc) têm relatos de queda de link e lentidão que dependem do firmware NVM e dos offloads, e o OPNsense lançou correções de kernel em 2026. As Realtek no FreeBSD dependem do kmod realtek-re (a 1.99 teve regressão, a 1.98 é estável) e a RTL8125 precisa do kmod. No Linux (IPFire e OpenWrt), as Realtek funcionam melhor. Compra sugerida: Intel I350-T2/T4 ou 82576 dupla, PCIe, usada. Cuidado com clones baratos.

Certeza: [Certo] recomendação de Intel; [Provável] problemas da igc e da Realtek (relatos de fórum); [Palpite] risco de clones

Fonte: https://docs.opnsense.org/manual/hardware.html ; https://forum.opnsense.org/index.php?topic=38055.0 ; https://forums.freebsd.org/threads/problems-with-net-realtek-re-kmod-and-freebsd-14-0.91914/latest

### Funções do FortiGate e seus equivalentes

No OPNsense: firewall pf; IPS Suricata em linha (netmap); filtro web e de aplicações com o Zenarmor Free (até 100 aparelhos, uma política padrão, 3 perfis de filtro web, relatórios básicos, só para uso doméstico e não comercial; o Home custa US$ 9,99 por mês, então fica fora pela regra de custo zero); WireGuard, IPsec e OpenVPN; VLAN; modelador FQ-CoDel contra bufferbloat (comece com 85% da banda contratada e fila de cerca de 1000); portal cativo; NetFlow v5/v9 com Insight e exportação para coletor externo. No OpenWrt: SQM com cake, que é o melhor contra bufferbloat (cake-mq a partir da 25.12), mas o Suricata exige compilar uma imagem própria.

Certeza: [Certo] Zenarmor Free e FQ-CoDel; [Certo] NetFlow e Insight; [Provável] portal e netmap (não li a página nesta busca)

Fonte: https://www.zenarmor.com/docs/guides/zenarmor-free-vs-home-editions ; https://docs.opnsense.org/manual/how-tos/shaper_bufferbloat.html ; https://docs.opnsense.org/manual/netflow.html ; https://openwrt.org/docs/guide-user/network/traffic-shaping/sqm

### Desempenho e energia: 60D x i5 DDR3

FortiGate 60D: firewall de 1,5 Gbps, IPsec de 1 Gbps e IPS de 200 Mbps em HTTP (41 Mbps no tráfego misto corporativo, que é o número realista); consome cerca de 11,7 W. PC com i5 DDR3: roteamento a 1 Gbps com folga. Com Suricata em linha, relatos de 300 a 700 Mbps em hardware antigo (um i5-8500 com I350 fez 940 Mbps sem IPS e 680 com IPS). Use o runmode workers e ligue o Suricata só na LAN. Em repouso, o consumo fica em 20 a 40 W, conforme a fonte e os discos: de 2 a 3 vezes o do 60D, mas com IPS de 5 a 15 vezes maior.

Certeza: [Provável] números do 60D (cópias do datasheet, não o site da Fortinet); [Provável] consumo e Suricata (fórum, sem medida desses chips); [Palpite] os multiplicadores

Fonte: https://cdn.blueally.com/avfirewalls/datasheets/fortigate/fortigate-60d.pdf ; https://www.shi.com/product/33290909/Fortinet-FortiGate-60D ; https://forum.opnsense.org/index.php?topic=35869.0 ; https://forum.opnsense.org/index.php?topic=51140.0

### O OPNsense como fonte de telemetria para as IAs

(1) os-node_exporter: CPU, memória, disco, contadores das interfaces e, provavelmente, temperatura dos núcleos (coretemp). Um coletor local lê pelo Prometheus. (2) API do OPNsense com usuário só de leitura e o menor privilégio possível, para diagnósticos, serviços, gateways e o resumo do Suricata. (3) os-telegraf ou SNMP (os-net-snmp), se preferir enviar em vez de buscar. (4) Energia: o PC não tem sensor, então só uma tomada medidora resolve. (5) Privacidade da LAN2: o NetFlow e o Insight guardam dados por IP e porta, e o Zenarmor guarda por aparelho. Na LAN2, não ligue o NetFlow e deixe o Zenarmor fora dela (ou só com relatórios agregados). O coletor das IAs leva só contagens e totais da interface, nunca IP, MAC ou site por aparelho.

Certeza: [Certo] plugins e API existem; [Palpite] temperatura pelo node_exporter no FreeBSD e o modelo de coleta; [Certo] o NetFlow é por IP e porta

Fonte: https://docs.opnsense.org/development/api.html ; https://www.thomas-krenn.com/en/wiki/OPNsense_plugins ; https://docs.opnsense.org/manual/netflow.html

### Lista de compras mínima

Desktop usado de escritório com i5 de 3ª ou 4ª geração (do tipo OptiPlex, EliteDesk ou ThinkCentre), 8 GB de DDR3, SSD de 120 a 240 GB, placa Intel I350-T2/T4 ou 82576 dupla (PCIe x4, cabe em slot x16) e, de preferência, fonte 80 Plus. Opcional: tomada medidora de energia para a telemetria de consumo. Preços e disponibilidade no Mercado Livre, Magazine Luiza, AliExpress e Amazon não foram verificados.

Certeza: [Palpite] modelos e montagem; preços não verificados

Fonte: sem fonte de preço nesta pesquisa

### Alertas

- Na LAN2 (celulares de alunos), não ligue o NetFlow/Insight nem os relatórios por aparelho do Zenarmor: eles guardam IP e porta por aparelho. A telemetria dessa rede é só o total da interface.
- O Zenarmor Free é só para uso doméstico e não comercial. Numa rede de escola, ele pode não se aplicar: confira a licença antes de usar.
- As placas Intel I225 e I226 têm problemas conhecidos no FreeBSD 14. Prefira I350 ou 82576. Placa Realtek, só com o kmod 1.98 ou em sistema Linux.
- Os números do 60D vêm de cópias do datasheet e as medidas de consumo e de Suricata vêm de fóruns. Confirme no aparelho real com a regra de medir antes e depois.
- A pesquisa usou 18 chamadas de ferramenta. Preços das lojas não foram pesquisados.

## Lista de compras (mínimo)

### (a) PC usado DDR3 com AES-NI, opção 1 (recomendada): Dell OptiPlex 9020 ou 7020 SFF com i5 de 4ª geração

- **Requisito:** CPU com AES-NI: o i5-4570 tem [Certo] (https://www.intel.com/content/www/us/en/products/sku/75043/intel-core-i54570-processor-6m-cache-up-to-3-60-ghz/specifications.html). Dois slots PCIe de perfil baixo: um PCIe 3.0 x16 e um x16 ligado como x4. Isso cabe até 2 placas de rede. Fonte de 255 W e até 32 GB no 9020 [Provável] (https://www.hardware-corner.net/guides/differences-optiplex-3020-7020-9020/)
- **Exemplo:** DESKTOP Dell OptiPlex 9020 SFF ou 7020 SFF, i5 4ª geração, 8 GB, SSD 120 GB, vem com monitor de 19"
- **Loja:** Armazém de Usados (loja brasileira de usados)
- **Link:** https://www.armazemdeusados.com.br/pc-kit-computador-dell (é página de categoria, não de produto)
- **Preço aproximado:** R$ 990 com monitor [Provável]: preço da página, sem frete
- **Por quê:** Melhor base: tem 2 slots PCIe (a placa de 4 portas e mais uma de reserva), fonte Dell com PFC ativo e sensores de temperatura da CPU e da placa. Esses sensores o FG-60D não tem
- **Certeza:** [Provável]

### (a) PC usado, opção 2 (mais barata): Dell OptiPlex 3020 SFF com i5-4590

- **Requisito:** Com AES-NI (é Haswell i5, mesma família do i5-4570) [Provável]. Só 1 slot PCIe 2.0 x16 de perfil baixo e 1 PCIe x1, fonte de 255 W e no máximo 16 GB em 2 slots [Certo] (https://www.optinethawaii.com/DELL/Dell-OptiPlex-3020-Technical-Guidebook.pdf). A placa de 4 portas vai no x16, que é o único slot útil
- **Exemplo:** Computador Dell OptiPlex 3020, i5 4ª geração, 8 GB DDR3, SSD 240 GB, com Linux
- **Loja:** Extra Bit Computadores (também há no Magazine Luiza por cerca de R$ 938, encontrado pelo Buscapé)
- **Link:** https://www.extrabit.com.br/computador-3020-dell-optiplex-i5-4th-geracao-8gb-ssd-240 (produto). Magalu, só pela busca: https://www.buscape.com.br/busca/dell+optiplex
- **Preço aproximado:** R$ 949 no Pix (Extra Bit) e R$ 938 (Magalu pelo Buscapé)
- **Por quê:** Já vem com 8 GB e SSD de 240 GB, então os itens (c) e (d) não precisam ser comprados. É a forma mais barata de ter uma máquina pronta
- **Certeza:** [Provável]

### (a) PC usado, opção 3: Dell OptiPlex 7010 SFF com i5-3470 (3ª geração)

- **Requisito:** O i5-3470 tem AES-NI [Certo] (https://www.intel.com/content/www/us/en/products/sku/68316/intel-core-i53470-processor-6m-cache-up-to-3-60-ghz/specifications.html). O SFF tem PCIe x16 e PCIe x16 ligado como x4, os dois de perfil baixo e com 25 W no slot x4 [Certo] (https://i.dell.com/sites/doccontent/business/smb/merchandizing/en/Documents/OptiPlex_7010_Technical_Guidebook_1.pdf). Cuidado: existe um 'OptiPlex 7010' de 2023 com i5-13500 e DDR4/DDR5 (R$ 3.997). Procure sempre por '7010 + i5-3470 + DDR3'
- **Exemplo:** Cpu Dell Optiplex 7010 Core I5-3470 4gb Ddr3 Hd 500gb (usado, São Paulo)
- **Loja:** Mercado Livre
- **Link:** https://lista.mercadolivre.com.br/informatica/pc-mesa/computadores/usado-em-sao-paulo/ (é busca: o Mercado Livre bloqueia a leitura direta dos anúncios)
- **Preço aproximado:** R$ 509 com 4 GB e HD [Provável]. Precisa somar RAM e SSD (cerca de +R$ 470), e aí sai mais caro que a opção 2
- **Por quê:** Barato e com 2 slots PCIe. Só compensa se você já tiver um SSD e um pente de RAM sobrando
- **Certeza:** [Provável]

### (b) Placa de rede de 4 portas Intel I350-T4 original (recomendada)

- **Requisito:** Chip Intel I350-AM4, PCIe 2.1 x4 (funciona em slot x4, x8 ou x16). Precisa vir com o espelho de perfil baixo, porque o PC é SFF
- **Exemplo:** Placa de Rede Intel I350-T4 Ethernet Server Adapter (4 portas, PCIe 2.1 x4, com espelho de perfil baixo)
- **Loja:** Waz (loja brasileira). Mais barata: Hard Leste (I350-T4 OEM 00AG522, R$ 890)
- **Link:** https://www.waz.com.br/placa-de-rede-intel-i350-t4-ethernet-server-adapter-4-portas-gigabit-pcie-2-1-x4-espelho-low-profile-122938-html/p | https://hardleste.com.br/produto/placa-de-rede-intel-i350-t4-5-0gt-s-4-portas-pcie-2-1-x4/
- **Preço aproximado:** R$ 890 (Hard Leste, a página está confusa) a R$ 1.300 (Waz no Pix). Net Computadores pede R$ 1.329
- **Por quê:** Placa padrão em pfSense/OPNsense/VyOS (driver igb), com contadores por porta detalhados para a telemetria de tráfego. 4 portas cobrem WAN, LAN1, LAN2 (alunos) e gerência
- **Certeza:** [Provável]

### (b) Alternativa de 4 portas mais barata: Intel I340-T4 (chip 82580) usada ou OEM IBM/HP

- **Requisito:** PCIe 2.0 x4 e perfil baixo. A versão IBM 94Y5167 é de perfil baixo; a HP NC365T vem com espelho alto e precisa trocar o espelho
- **Exemplo:** Placa de Rede RJ45 IBM Intel I340-T4 1Gb 4 Portas 94Y5167 (seminova, 90 dias de garantia)
- **Loja:** Chypps Tecnologia (estava fora de estoque) e Saiph TI (I340-T4 NC365T, perfil alto)
- **Link:** https://chypps.com/produto/placa-de-rede-rj45-ibm-intel-i340-t4-1gb-4-portas-94y5167/ | https://saiphti.com.br/equipamentos/produto/placa-rede-intel-i340-t4-nc365t-pci-e-4x-rj45-1g-perfil-alto
- **Preço aproximado:** R$ 315 a R$ 400
- **Por quê:** Mesmo driver igb e um terço do preço da I350. Serve bem para 1 Gb
- **Certeza:** [Provável]

### (b) Alternativa de 2 portas: Intel E1G42ET (82576) x4 ou I350-T2

- **Requisito:** Tem que ser PCIe x4 de verdade. A E1G42ET original é x4. I350-T2 com interface x4 (I350T2BLK)
- **Exemplo:** Placa Rede Dual Giga Intel Pro 1000 82576eb (E1G42ET, PCIe x4, com espelho de perfil baixo)
- **Loja:** Mercado Livre (MANDYSHOP) e Engmax. I350-T2: BUYTI
- **Link:** https://produto.mercadolivre.com.br/MLB-1892889089-placa-rede-dual-giga-intel-pro-1000-82576eb-n-nc360t-_JM | https://www.engmaxinformatica.com.br/fabricantes/intel/placa-de-rede-pci-express-intel-e1g42et-82576eb-dual-port-hp-dell-ibm-lenovo | https://buyti.com.br/produto/placa-rede-intel-gigabit-dual-2-portas-1000mbit-pcie-i350-t2-MLB1297079481
- **Preço aproximado:** R$ 313 (Engmax) para a 82576. R$ 683 (I350-T2, BUYTI)
- **Por quê:** Somada à porta onboard (Intel no Dell) dá 3 portas: WAN, LAN1 e LAN2. Basta para a montagem mínima
- **Certeza:** [Provável]

### (b) Importado: I350-T4 OEM pelo AliExpress

- **Requisito:** Só versão PCIe x4 com chip I350-AM4, espelho de perfil baixo, vendedor com mais de 98% de avaliação e fotos dos dois lados da placa
- **Exemplo:** Winyao WYI350T4 (I350AM4, x4, com espelho baixo) ou FANMI I350-T4 PCIe x4
- **Loja:** AliExpress
- **Link:** https://www.aliexpress.com/item/1005009691085753.html (produto) | https://alitools.io/en/showcase/fanmi-i350-t4-4-port-gigabit-ethernet-pci-express-x4-intel-i350am4-server-adapter-network-card-32847208503 (histórico de preço)
- **Preço aproximado:** US$ 40 a 60 mais imposto de importação (Remessa Conforme), cerca de R$ 350 a 500 [Palpite]
- **Por quê:** Mais barata que a original no Brasil, mas sem garantia local. Já houve relato de lote com MAC trocado ou EEPROM vazia
- **Certeza:** [Palpite]

### (c) Memória DDR3 (só se o PC vier com menos de 8 GB)

- **Requisito:** DDR3 DIMM de desktop (240 pinos, 1,5 V, não é SODIMM), 1600 MHz, não ECC. No 3020 são só 2 slots: comprar 2x4 GB ou 1x8 GB
- **Exemplo:** Kingston KVR16N11/8 (8 GB DDR3 1600)
- **Loja:** KaBuM / Mercado Livre
- **Link:** https://www.kabum.com.br/produto/688892/kit-com-2-memorias-8gb-ddr3-kingston-1600mhz-kvr16n11-8 (kit 2x8) | https://www.mercadolivre.com.br/2-memorias-kingston-ddr3-8gb-2x8gb16gb1600mhz-desktop/p/MLB61422323
- **Preço aproximado:** 1x8 GB por R$ 125 a 167. Kit 2x8 GB por R$ 250 a 268. Kit 2x4 GB não achei anúncio [Palpite: cerca de R$ 100 usado]
- **Por quê:** Firewall com IDS (Suricata) e coleta de telemetria pede 8 GB; 16 GB dá folga para uma IA local pequena ou para guardar histórico
- **Certeza:** [Provável]

### (d) SSD SATA 240 GB (só se o PC vier sem SSD)

- **Requisito:** SATA 2,5" de marca conhecida, TLC
- **Exemplo:** Kingston A400 240 GB (SA400S37/240G) ou Crucial BX500 240 GB
- **Loja:** Amazon.com.br / KaBuM / Mercado Livre
- **Link:** https://www.kabum.com.br/produto/85197/ssd-kingston-a400-240gb-sata-iii-2-5-leitura-500mb-s-gravacao-350mb-s-preto-sa400s37-240g | histórico de preço: https://www.poupano.com.br/produtos/ssd-kingston-a400-240gb
- **Preço aproximado:** R$ 340 (Amazon, 28/11/2026) a R$ 405 (KaBuM no Pix). Recondicionado no Mercado Livre por cerca de R$ 275. O SSD está caro em 2026: vale mais comprar o PC já com SSD
- **Por quê:** Disco do sistema e dos registros de telemetria. Um HD mecânico também funciona, mas é mais lento e gasta mais energia
- **Certeza:** [Certo] para o preço da KaBuM/Amazon em 28/11 (Poupano)

### (e) Tomada inteligente com medição de energia

- **Requisito:** Wi-Fi 2,4 GHz, padrão NBR 14136, de 10 A já sobra (o PC gasta menos de 100 W e o FG-60D uns 30 W), que mostre W, V e A. Se for Tuya/Smart Life, dá para ler na rede local com a chave local (biblioteca tinytuya) [Provável]
- **Exemplo:** EKAZA T005 16A com medidor de consumo, ou Novadigital 10A Tuya/Smart Life com medidor
- **Loja:** Amazon.com.br / Mercado Livre
- **Link:** https://www.amazon.com.br/dp/B085W72XZK | busca: https://lista.mercadolivre.com.br/medidor-de-consumo-de-energia-tomada-wifi
- **Preço aproximado:** R$ 44 a 52 cada. Comprar 2: uma para o PC firewall e outra para o FG-60D
- **Por quê:** Única forma barata de medir energia, já que nem o 60D nem o PC informam consumo. Deixe a tomada numa rede ou VLAN só de IoT, nunca na LAN2
- **Certeza:** [Provável]

### (f) Cabos de rede Cat6

- **Requisito:** Patch cord Cat6, 100% cobre (não CCA), de 1,5 a 2 m, uns 5 a 10 cabos
- **Exemplo:** Furukawa Sohoplus Cat6 1,5 m, ou kit com 10 cabos de 1,5 m de 100% cobre homologado pela Anatel
- **Loja:** Amazon.com.br / Mercado Livre
- **Link:** https://www.amazon.com.br/dp/B0GVGC8P6G (kit 10x1,5 m, genérico) | busca Furukawa: https://lista.mercadolivre.com.br/patch-cord-cat6-1%2C5m
- **Preço aproximado:** R$ 138 o kit de 10 (genérico). R$ 35 a 41 cada Furukawa
- **Por quê:** Cabo ruim causa erros CRC que poluem a telemetria de erros por interface
- **Certeza:** [Provável]

### evitar

```json
[
 "Core i3 de 3ª geração (i3-3220, i3-3240 etc.): a Intel confirma 'AES New Instructions: No' [Certo] (https://www.intel.com/content/www/us/en/products/sku/65693/intel-core-i33220-processor-3m-cache-3-30-ghz/specifications.html). Há anúncios de 'OptiPlex 7010 SFF i3 3ª geração' no Mercado Livre (https://produto.mercadolivre.com.br/MLB-3989109675-computador-dell-optiplex-sff-7010-i3-3g-8gb-ssd-240gb-wi-fi-_JM). O i3-4130 (4ª geração) já tem AES-NI [Certo] (https://www.intel.com/content/www/us/en/products/sku/77480/intel-core-i34130-processor-3m-cache-3-40-ghz/specifications.html). Mesmo assim, prefira i5. Pentium e Celeron dessas gerações também não têm AES-NI [Provável]: confira sempre no ARK da Intel",
 "Anúncio 'OptiPlex 7010' sem dizer a geração: o nome voltou em 2023 com i5-13500 e DDR4/DDR5 (R$ 3.997 no Mercado Livre). Não é DDR3 e é 4 vezes mais caro",
 "Placa de 'I350-T4' ou 'E1G42ET' em PCIe x1: as originais são x4 (https://buyti.com.br/produto/placa-rede-intel-gigabit-dual-2-portas-1000mbit-pcie-i350-t2-MLB1297079481). As x1 (FANMI x1, Winyao E350T4, 'E1G42ET Pcie X1' na maior parte dos anúncios do Mercado Livre) são projeto de terceiro. Numa de 4 portas o PCIe 2.0 x1 (cerca de 4 Gb/s por sentido) não dá conta das 4 portas de 1 Gb em full duplex [Provável]",
 "Anúncio de 'I350-T4' que diz ter chip 82580 ou que mostra foto diferente do chip I350-AM4: é clone ou rótulo errado. Clone Intel sem garantia nem nota fiscal, ou vendedor com avaliação abaixo de 98%",
 "Placa de rede Realtek (RTL8111/8125) com várias portas para firewall: o driver no FreeBSD/pfSense é pior e os contadores são menos confiáveis [Provável]. A porta onboard do Dell é Intel e pode ser usada",
 "Formato USFF ou Micro (3020M, 7010 USFF, Tiny, Mini): não tem slot PCIe e não aceita placa de 4 portas [Certo] (manual Dell 7010: USFF sem PCIe)",
 "Fonte genérica de gabinete montado ('PC i5 3470 H61 genérico'): fonte fraca e sem PFC, que esquenta e desliga. Prefira PC corporativo Dell, Lenovo ou HP com fonte original (Dell SFF tem 255 W com PFC ativo [Certo])",
 "SSD sem marca a menos de R$ 150 e cabo 'Cat6' de CCA (alumínio cobreado)",
 "Ligar a tomada inteligente ou qualquer IoT na LAN2 dos alunos. Ler da LAN2 qualquer coisa além de contagens (sem MAC, nome, IP nem site por aparelho)"
]
```

### montagem_minima

Dell OptiPlex 3020 SFF i5-4590, já com 8 GB e SSD de 240 GB (Extra Bit ou Magalu): cerca de R$ 950. Placa Intel E1G42ET de 2 portas em PCIe x4 com espelho baixo (Engmax): cerca de R$ 313. Somada à porta onboard, dá 3 portas: WAN, LAN1 e LAN2. 5 cabos Cat6: cerca de R$ 70. 1 tomada com medidor: cerca de R$ 50. Total aproximado: R$ 1.380 [Provável]. Limites: só 1 slot útil e 3 portas, sem porta de gerência separada.

### montagem_recomendada

Dell OptiPlex 9020 ou 7020 SFF com i5-4570 ou i5-4590, 8 GB e SSD (cerca de R$ 990; tem 2 slots PCIe de perfil baixo, x16 e x4). Mais 8 GB DDR3 para chegar a 16 GB (cerca de R$ 130). Intel I350-T4 original com espelho baixo (R$ 890 a 1.300). Se o dinheiro apertar, uma I340-T4 usada por cerca de R$ 350 a 400. Kit de 10 cabos Cat6 100% cobre (cerca de R$ 140). 2 tomadas com medidor, uma para o PC novo e outra para o FG-60D (cerca de R$ 100). Total aproximado: R$ 2.250 a 2.660 com a I350-T4, ou cerca de R$ 1.750 com a I340-T4 [Provável]. Resultado: 5 portas Intel (WAN, LAN1, LAN2 dos alunos, gerência e reserva), um slot livre para uma segunda placa e sensores de temperatura que o FG-60D não tem (CPU e placa, lidos pelo coretemp). Observação: o Mercado Livre bloqueia a leitura direta (HTTP 403). Os preços de lá vieram de trechos de busca e os links marcados como 'busca' não são de produto. Confira o preço no carrinho antes de comprar.

