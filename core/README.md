# univo-core

A IA independente do Rafael: um agente de terminal próprio, escrito do zero, que roda igual no PC Linux e no Termux do
celular, com o **saber offline** do Univo embutido (guias, receitas, lições e regras de todos os projetos) e as mesmas
travas de segurança do Claude. Nasceu da experiência com o Qwen Code (celular) e o Hermes Agent (PC), estudados pelo
método replica (sala limpa: nenhum código deles foi copiado; ver `replica/`).

Licença Apache-2.0. Repositório privado até o Rafael decidir publicar.

## Usar
```
bash instalar.sh          # uma vez (PC ou Termux): cria o comando `univo` e o índice do saber
univo                     # conversa
univo -p "pedido"         # uma pergunta e sai
univo status              # provedores, chave (sim/não, nunca o valor) e saber
univo saber buscar "portao das contas"
univo saber importar      # atualiza o saber a partir dos projetos (redigido, sem dado pessoal)
univo chat                # Univo Chat do PC: janela no navegador (menu "Univo Chat"; no Windows, bin/univo-chat.cmd)
univo --retomar           # continua a última conversa
```

## Como funciona
- **Modelos trocáveis**: qualquer endpoint OpenAI-compatível; padrão OmniRoute local (combos grátis) e, sem internet,
  llama.cpp (`ia-offline servidor`). Se um cai, tenta o próximo. A chave fica no `.env` de sempre; o config só diz onde.
- **Saber offline**: `saber/*.md` (cópias redigidas, dentro do repositório) + índice SQLite FTS5 local. O Univo busca
  ali antes de responder "como fazer".
- **Permissões**: proibido (comando cru de disco, cofre, `.env`, `pm move`, planilha de alunos), pergunta (root, apagar
  pasta, `git push`, instalar, scripts com `--aplicar`), o resto roda. Sem terminal (`-p`), "pergunta" vira "recusa".
- **Irreversível**: só pelos scripts do projeto, que chamam `bin/confirmar-irreversivel.sh`: o Rafael digita a frase.
- `ler_url` só abre páginas públicas (recusa rede local e não segue redirecionamento). **Risco aceito (06/12, autonomia pedida pelo Rafael)**: o que não está nas listas roda; a política lê o TEXTO do comando e
  um comando montado de propósito pode escapar dela. Defesa do que não tem volta: a frase no terminal e o toque no Magisk.
  Isolamento (bubblewrap/proot) fica para a v0.2.
- **Privacidade**: sessões em `~/.local/share/univo-core/sessoes` já redigidas (CPF, RG, telefone, e-mail, chaves).

## O que ele sabe e faz (06/12/2026)
- **Saber** (`univo saber importar`): ~286 documentos: guias e regras, os documentos de entrada de todos os projetos do
  índice (univo-sync, kit-ia-professor, ARENA, ordoc, carro-diag, parise-linux...), 28 skills do Rafael, 38 de plugins do
  Claude Code, 131 do Hermes, os agentes `bracal`/`arquiteto` e o catálogo dos scripts (só o cabeçalho de cada um).
  Fora: dados de alunos, skills sincronizadas da conta Claude, skills de documentos da Anthropic (licença fechada).
  **Skills de terceiros mantêm a licença delas: revisar `saber/skill-plugin-*` e `saber/skill-hermes-*` antes de publicar.**
- **Ferramentas** (estilo Claude Code): buscar_saber, listar_skills/usar_skill, listar_projetos, executar, ler_arquivo,
  editar_arquivo (trecho exato), escrever_arquivo, achar_arquivos, buscar_texto, listar, ler_url, tarefas, subagente (só lê).
- **Conectores MCP (v0.2)**: `ponte` (a ponte do PC: projeto, kit, caixa de recados, ações do PC e do celular; token do
  arquivo de sempre) e `exa` (busca na web grátis, sem chave). `univo --sem-mcp` abre sem eles.
- **v0.2 também**: resposta aparecendo enquanto é escrita (streaming) e, no PC, comandos isolados no bubblewrap sem
  enxergar as pastas de chaves (`.hermes`, `.qwen`, `.omniroute`, `.ponte-pc`, `gh`...) nem o cofre (`isolar` no config).
- **Skills sincronizadas do claude.ai** entram desde 06/12 (regra revisada pelo Rafael); skill com licença fechada fica fora sozinha.

## v0.3 (06/12/2026)
- **No celular o `ia` abre o univo-core** nos modos de nuvem (`ia`, `ia codigo`, `ia auditoria`, `ia rapido`), com o cérebro
  que o `ia` prepara (combo do OmniRoute, ponte, reserva). O Qwen Code fica de reserva: `IA_MOTOR=qwen ia`.
- **No PC**: atalho "Univo (IA própria)" na barra de tarefas e na área de trabalho; o Hermes segue de reserva.
- `univo -i "pedido"`: conversa que já começa com o pedido. Provedor `auditoria` nos dois aparelhos.
- **Ganchos** (como os hooks do Claude Code), no config: `"ganchos": {"antes": ["comando"], "depois": ["comando"]}`. Recebem
  `UNIVO_FERRAMENTA`, `UNIVO_ARGS` e (depois) `UNIVO_SAIDA`; um gancho "antes" que sai com código 2 barra a ferramenta.

## Estrutura
`univo/` (config, modelo, politica, ferramentas, saber, nucleo, cli, privacidade, persona) · `saber/` · `bin/` ·
`tests/` · `replica/` (recon, matriz de recursos, arquitetura) · `memoria/ESTADO.md`.
