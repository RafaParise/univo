# Univo — uma IA própria que mora no PC e no celular

O **Univo** é o agente pessoal de um professor: a mesma personalidade e as mesmas travas no PC (Linux/Windows) e num
Galaxy A12 (Termux), com saber offline, telemetria própria e prestação de contas de tudo o que faz.

| Pasta | O que é | Língua |
|---|---|---|
| [`core/`](core) | **univo-core**: o agente (só biblioteca padrão do Python), saber offline em SQLite FTS5, ferramentas com travas, ponte MCP, agenda | Python |
| [`windows/`](windows) | **univo-windows**: o Univo como Hermes Agent no PC, índice de projetos, diário de contas (as IAs prestam contas e recebem lições), aulas | Python, PowerShell |
| [`telemetria/`](telemetria) | **univo-telemetria**: coletor leve e invisível de PC, celular e roteador; só números e nomes de app, nunca conteúdo | Rust |
| [`unificado/`](unificado) | PC e celular como um só: inventário de scripts, paridade e servidor | Python |

Ficam em outros repositórios públicos: o kit do celular e o **Univo Chat**
([android-embedded](https://github.com/RafaParise/android-embedded), pasta `scripts/celular-kit`), a rede da bancada
([univo-sync-publico](https://github.com/RafaParise/univo-sync-publico)) e o leitor do carro
([univo-injecao](https://github.com/RafaParise/univo-injecao)).

## Princípios

- **Sem dado pessoal no repositório**: o saber real, a memória e as caixas de trabalho ficam na máquina do dono.
- **Irreversível só com a pessoa**: o agente nunca digita a frase de confirmação; simulação é o padrão.
- **Prova, não promessa**: toda resposta das IAs entra num diário e é revisada; a lição volta para elas.
- **Gratuito**: modelos por um roteador local (OmniRoute) com provedores gratuitos; nada exige cartão.

## Começar

```
cd core && bash instalar.sh        # cria o comando `univo` e constrói o saber offline
univo                              # conversa
univo saber buscar "como fazer X"  # busca no saber
```

O saber vem vazio: `univo saber importar` copia (redigindo) os documentos que você listar em `core/univo/saber.py`.

Licença GPL-3.0.
