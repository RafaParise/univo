# Próximas partes da IA (guardadas a pedido do Rafael, 02/12/2026: "deixe essas ideias para o projeto da IA")

Ordem pedida por ele: primeiro terminar celular + Linux unificados e as IAs ligadas a tudo; DEPOIS estas partes.

## Parte A — Univo multimodal (como Gemini/ChatGPT, só com ferramentas gratuitas)
- Receber qualquer arquivo do Windows, do Linux e do Android: fotos, vídeos, documentos (PDF, DOCX, XLSX sem MAPAO, PPTX),
  scripts, compactados. Entrada: pasta compartilhada pela ponte (`cel enviar-pc`, LocalSend, KDE Connect).
- Ler e analisar: texto de documento (extração local), imagem por modelo de visão gratuito do OmniRoute, áudio/vídeo por
  transcrição local (o Whisper já está no celular: `org.woheller69.whisper`; no PC, whisper.cpp).
- Gerar: imagem (modelo aberto local ou de API gratuita, sem cartão), edição de vídeo por ffmpeg comandado pela IA (cortar,
  juntar, legendar, comprimir), documentos de aula (planos, listas, rubricas).
- Regras que continuam: nome/nota de aluno nunca vai a IA externa; MAPAO nunca é aberto; só ferramenta gratuita.

## Parte B — Voz (depois da A)
- Comandos por voz no celular e no PC (hoje é só por mensagem, como ele pediu).

## Já pronto que estas partes vão usar
- `cel faz "frase"` (o celular entende pedidos e roda o comando), ponte do PC com ações em lista fechada (`acao_pc`),
  telemetria real nos dois lados (univo-telemetria, spool do módulo `univo-sistema`), modo jogo, modo servidor.
