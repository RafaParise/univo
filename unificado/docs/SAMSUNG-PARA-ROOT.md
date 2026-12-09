# O que era da Samsung e o que o root faz no lugar (02/12/2026)

Não dá para tirar TODO vestígio: SystemUI, telefonia, Wi-Fi, câmera (HAL) e Knox Guard são da Samsung e o aparelho não liga ou
trava sem eles. A saída completa seria outro sistema (ROM livre), que não foi pesquisada nem testada para este aparelho.

| Função | Antes (sem root) | Com root | Situação |
|---|---|---|---|
| Apps da Samsung e de operadora | `pm disable`/`uninstall -k` por lotes | módulo a12-embeeded esconde a pasta (`DEBLOAT`) | lotes em andamento; módulo depois |
| Atualização do sistema | lote OTA | igual | feito |
| Telemetria da Samsung | DNS | `rede-root hosts` e AdAway | falta |
| Firewall por app | não havia | `rede-root firewall` ou AFWall+ | falta |
| Memória (RAM Plus/zram) | só leitura | chave `ZRAM` | desligada: medir antes |
| CPU, E/S e swappiness | só leitura | chaves do módulo | já estão nos valores do módulo: sem ganho |
| Calor (SDHMS fecha apps) | aviso do `cel viagem` | chave `CALOR_SDHMS` | desligada: risco de superaquecer, só com pedido específico |
| Temperaturas e processos | parcial pelo adb | univo-telemetria com root | feito |
| Uso de apps longe do PC | não havia | módulo univo-sistema | feito |
| Cópia de dados dos apps | só arquivos comuns | `backup-root.py` | falta |
| ADB pela rede | caía ao reiniciar | `50-adb-wifi.sh` | feito; falta provar num reinício |
| USB-C: ler o que se conecta | Termux:API | comando `usbc` | falta instalar o kit |
| Fonte e cores | não aceitava | módulo a12-retro | falta |
| Ícones | launcher da Samsung não aceita pacote | pacote `br.embeeded.icones` + launcher livre | falta |
| Tela inicial, teclado, chamadas, SMS | Fossify, HeliBoard | igual | papéis na fila |
| Galeria, arquivos, câmera | Fossify e Open Camera | igual | apps voltando |
| Knox, Knox Guard | nunca mexer | nunca mexer | fica |
