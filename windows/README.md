<h1 align="center">univo-windows — a IA que cuida do PC</h1>

<p align="center">
  O <b>Hermes Agent</b> do PC do professor Rafael, com a personalidade <b>Univo</b>:<br>
  configura o PC quando pedem, explica o caminho quando não pode fazer e nunca faz o irreversível sozinho.<br>
  Desde 30/11/2026 o PC roda <b>Linux (Bazzite)</b>; o Windows segue no outro disco (dual boot).
</p>

<p align="center">
  <a href="memoria/ESTADO.md"><b>Estado atual</b></a>
  &nbsp;·&nbsp; <a href="memoria/PLANO.md">Plano</a>
  &nbsp;·&nbsp; <a href="memoria/LICOES-UNIVO-WINDOWS.md">Lições do Claude para o Univo</a>
</p>

---

## O que é

Duas IAs com a mesma personalidade cuidam dos aparelhos do professor: o **univo-android**, no celular, e este, no PC.
O univo-windows roda em modelos **gratuitos** (pelo OmniRoute) e aprende com as lições que o Claude Code escreve depois
de revisar o trabalho dele.

| | |
|---|---|
| 🧠 **Personalidade** | `hermes/SOUL.md`: o jeito de falar e de decidir, igual ao do Univo do celular |
| 🧰 **Receitas** | `hermes/skills/univo-windows/`: como fazer cada ajuste, com o desfazer (Windows; as do Linux ficam no **parise-linux**) |
| 🛡️ **Bloqueios** | Mais de 160 comandos irreversíveis barrados (formatar, apagar, mexer em conta, desligar proteção) |
| 📚 **Especialista em todos os projetos** | `bin/projetos.py`: o índice e os mapas de cada projeto, com os limites de cada um |
| 🎓 **Aulas e prestação de contas** | `bin/aulas.py` (cada sessão do Claude vira aula para os dois Univo) e `bin/contas.py` (o que eles geram é conferido) |
| 📨 **Pedidos e respostas** | `pedidos/` (o que o Univo propõe) e `retorno/` (o veredito do Claude Code) |

## Instalar e desfazer

```powershell
pwsh -File instalar.ps1            # só mostra o que faria
pwsh -File instalar.ps1 -Aplicar   # instala a personalidade, a skill e os bloqueios no Hermes
pwsh -File instalar.ps1 -Desfazer  # volta ao que era (cópias *.bak-Univo-*)
```

Testes: `python -m pytest tests` (101 testes).

## Regras

- Irreversível (apagar, formatar, desinstalar, publicar) só com o "sim" do professor, e quem faz é o Claude Code.
- Nunca imprime nem copia senha, token, `.env`, `auth.json` ou cofre.
- Dado de aluno nunca entra em memória, mensagem ou IA.

Projeto pessoal do professor Rafael Parise. Repositório privado por enquanto.
