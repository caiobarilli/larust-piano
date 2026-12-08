> **Idioma:** [Français](../../../fr/research/synthesia/06-learning-experience.md) · **Português (BR)** · [English (US)](../../../en-US/research/synthesia/06-learning-experience.md) · [繁體中文](../../../zh-TW/research/synthesia/06-learning-experience.md)

# RECON 008 — Experiência de aprendizado do Synthesia (documentação pública)

Fonte prioritária: synthesiagame.com (site oficial) e readme.html enviado no diretório
(`_ref\Synthesia\readme.html`, Synthesia 10.9). Binário consultado apenas para nomes de
componentes (strings), sem extração de recursos.

## Versão analisada

- **Synthesia 10.9** (readme.html e site concordam; 10.9 de dez/2022). 8/8 hashes validados
  pelo Session Assistant (RECON 002×004).

## Modos de prática (site oficial)

- **Melody Practice**: "Synthesia waits for you to play the correct note before moving on"
  — reprodução controlada pela entrada do aluno.
- **Practice Hands Separately**: escolha da mão a praticar; o Synthesia toca o resto.
- **Recital**: presente no readme e como string no binário — modo de apresentação
  (descrição detalhada não obtida do site nesta rodada).
- **Free Play** (destaque do 10.9): armadura de chave para acordes, gravação mais completa,
  múltiplos instrumentos de entrada, menu de engrenagem com mais configurações (ex.: volume de estilo).
- **Sheet music**: partitura ativável/desativável; navegação em tela cheia refeita no 10.8.
- **Labels**: rótulos de notas no teclado/canal, com marcador animado de "próxima nota" (10.9).

## Reconhecimento e avaliação

- "Immediate feedback shows how you played. Long term tracking shows how you're improving"
  (site) — feedback imediato + acompanhamento de longo prazo.
- **Finger Number Hints**: "Remind yourself which finger is best using a simple one-click
  gesture" — sugestão de dedilhado.
- Strings no binário: `Practice`, `Notebook`, `Recital`, `Melody` — nomes de componentes/modos
  coerentes (semântica interna não verificada).

## Acompanhamento de aprendizado

- Notebook (`Notebook` string) — nome de componente; funcionalidades de progresso de longo
  prazo documentadas apenas de forma genérica no site nesta rodada.

## Suporte a hardware e mídia

- **Lighted Keyboard**: "See upcoming notes in melody practice right on your lighted keyboard"
  — saída de prévia de notas para teclados iluminados (vias MIDI out; mecanismo interno NÃO
  observado estaticamente nesta fase).
- Conteúdo: 150 músicas inclusas, Music Store (midi/extras), qualquer arquivo MIDI;
  **MusicXML** carregável desde 10.8 (informações musicais extras ainda não usadas para
  desenhar a partitura, conforme changelog).
- Desbloqueio comercial: "Unlock for $39 $29" (informação pública de produto; mecanismo de
  ativação EXCLUÍDO da investigação por restrição).

## Confirmação cruzada binário ↔ docs

- `FallingNotes`, `Melody`, `Recital`, `Practice`, `Notebook` presentes no binário — coerentes
  com o vocabulário dos docs públicos. Uso interno de cada componente: NÃO VERIFICADO.

## Limitações

- Páginas de suporte/ajuda detalhadas não raspadas nesta rodada (orçamento); o dossiê usa a
  home + changelog do readme.
- Nenhum recurso do binário extraído; nenhuma cópia de material proprietário incluída aqui.
