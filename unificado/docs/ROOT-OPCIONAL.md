# Root opcional no Galaxy A12 (SM-A125M): o caminho que funcionou em 02/12/2026

**Opcional. Nada do projeto exige root.** Vale só para o modelo SM-A125M (MT6765), Android 12, binário 6 (A125MUBS6CXJ1).
Outro modelo ou firmware: não siga, os arquivos são outros. Relatos na internet dizem que este binário reinicia sem fim depois
do desbloqueio; **aqui não aconteceu, mas é um aparelho só**. Tenha o firmware original pronto antes de começar.

## O que você perde, sem volta
- Tudo da memória interna é apagado (uma ou mais vezes). O Knox queima para sempre (`warranty_bit=1`).
- Pasta Segura e Samsung Pay/Wallet deixam de funcionar. Bancos e apps do governo podem recusar o aparelho.
- Atualização do sistema fica bloqueada: aceitar uma tira o root ou trava o celular.

## Antes (nada irreversível)
1. Cópia completa e conferida: `copia-a12.py copiar --aplicar` e `conferir`. Exporte os dados de dentro dos apps.
2. Backup do WhatsApp, códigos de recuperação das contas, senha de Wi-Fi, outro método de login além do autenticador do celular.
3. Firmware oficial do seu binário e CSC (BL, AP, CP, CSC), com hash conferido. Magisk só do GitHub oficial (topjohnwu/Magisk).
4. AP corrigido com o Magisk NO SEU aparelho. Nunca use AP pronto de outra pessoa.
5. Ferramenta de gravação livre: samloader-rs. Cabo direto no PC, sem hub. Opções do desenvolvedor: Desbloqueio de OEM ligado.

## No dia
1. Desligado: Volume + e Volume − juntos, ligue o cabo. Toque LONGO em Volume + abre o desbloqueio; confirme com Volume +.
2. O aparelho apaga tudo e reinicia. Faça a configuração inicial com internet, sem restaurar nada.
3. Confira pelo adb, não pela tela: `getprop ro.boot.vbmeta.device_state` tem de dizer `unlocked`. Aqui só pegou na 3ª tentativa.
4. Modo Download de novo: `gravar-a12.sh magisk` (simula e confere os hashes) e depois `--aplicar`. Grava os quatro arquivos juntos.
5. Se cair no recovery: Wipe data/factory reset e Reboot. O aviso "not running Samsung's official software" é normal.
6. Instale o app Magisk e aceite a configuração adicional.
7. Root pelo adb: Magisk > SuperUsuário > "+" > mostrar apps do sistema e do SO > Shell. (No 31.1 o pedido não aparecia sozinho.)

## Se reiniciar sem fim
Modo Download e `gravar-a12.sh original --aplicar`: volta ao firmware da Samsung, sem root. Apaga os dados de novo.

## Depois
`copia-a12.py restaurar --aplicar --aparelho-zerado` · lote `OTA` (bloqueia a atualização) · `ocultar-root.sh` · módulos, um por vez.
Com o Shell liberado, aceitar a depuração de um PC estranho é entregar o root a ele: recuse.
