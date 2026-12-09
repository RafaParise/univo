# Arquitetura do univo-core (replica-architect, 06/12/2026)

## Pilha (escolhas sem graça de propósito)
- **Python 3.10+ só com a biblioteca padrão** (urllib, sqlite3, json, subprocess, argparse). Roda igual no PC (3.15) e
  no Termux (3.14) sem `pip install` (o kit proíbe instalar no celular sem o Claude, e dependência é o que quebra).
- **Saber offline:** SQLite FTS5 (conferido no A12: SQLite 3.54.1 com FTS5). Fonte = arquivos `saber/*.md` DENTRO do
  repositório (cópias redigidas, sem dado pessoal), banco gerado em `~/.local/share/univo-core/saber.db`.
- **Modelos:** qualquer endpoint OpenAI-compatível (`/v1/chat/completions` com `tools`). Padrão: OmniRoute local
  (combos grátis), depois llama.cpp local (`ia-offline servidor`, 127.0.0.1:8081). A chave NUNCA fica no repositório:
  o config aponta o arquivo `.env` e o nome da variável; o valor só é lido na hora.
- **Licença:** Apache-2.0 (código aberto; o repositório fica privado até o Rafael decidir).

## Módulos (`univo/`)
| módulo | papel |
|---|---|
| `config.py` | config em `~/.config/univo-core/config.json` (criado no 1º uso), plataforma (PC ou Termux), pastas |
| `modelo.py` | cliente OpenAI-compatível, um provedor por vez, cai para o próximo em erro de rede/429/5xx |
| `politica.py` | decide permitir / perguntar / proibir para cada comando (normaliza aspas e barras antes, como o `cel`) |
| `ferramentas.py` | executar, ler, listar, buscar texto, escrever, buscar_saber; saída cortada; timeout |
| `saber.py` | importar (copia e redige os documentos da casa-mãe para `saber/`), construir o índice, buscar |
| `privacidade.py` | oculta CPF, RG, telefone, e-mail e chaves (mesmas regras do `aulas.py`) |
| `nucleo.py` | o laço: mensagens → modelo → ferramentas → modelo, teto de passos, registro da sessão |
| `cli.py` | `univo`, `univo -p`, `univo saber ...`, `univo status`, `univo sessoes`, `--retomar` |

## Dados
- Sessão: `~/.local/share/univo-core/sessoes/AAAAMMDD-HHMMSS.jsonl` (uma mensagem por linha, já redigida).
- Índice: tabela FTS5 `trechos(topico, secao, texto)`; um trecho = uma seção `##` de um documento.
- Regras: lista ordenada (proibir vence perguntar, que vence permitir); padrão do que não casa = permitir
  (o Rafael pediu autonomia, como o yolo de hoje), porque o perigoso está nas listas e na trava do irreversível.

## Segurança (as mesmas travas do Claude e dos Univo de hoje)
- Proibido sempre: comando cru de disco (`dd of=/dev`, `mkfs`, `wipefs`, `fastboot`, `heimdall`, `sm partition`),
  `pm move-*`, `pm uninstall` cru, ler cofre/`.env`/chaves, abrir `MAPAO_*`.
- Pergunta: `su`, `magisk`, `rm -r`, `git push`, instalar pacotes, desligar rede.
- Irreversível: só pelos scripts, que chamam `confirmar-irreversivel.sh` (cópia em `bin/`): o Rafael digita a frase.
- Em `-p` (sem terminal) o que é "perguntar" vira "recusar" e explica o motivo.

## Ordem de construção (fatia vertical primeiro)
1. v0.1 (hoje): laço + política + ferramentas básicas + saber + provedores + sessões + testes com modelo falso.
2. v0.2: MCP (ponte do PC), skills `SKILL.md`, ganchos.
3. v0.3: instalar como o `ia` do celular e o atalho do PC; o Qwen Code e o Hermes viram reserva.
