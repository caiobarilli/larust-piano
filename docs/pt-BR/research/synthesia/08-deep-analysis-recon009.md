> **Idioma:** [Français](../../../fr/research/synthesia/08-deep-analysis-recon009.md) · **Português (BR)** · [English (US)](../../../en-US/research/synthesia/08-deep-analysis-recon009.md) · [繁體中文](../../../zh-TW/research/synthesia/08-deep-analysis-recon009.md)

# RECON 009 — Análise aprofundada (Ghidra 12.2, descompilação dirigida conceitual)

Sessão Ghidra efêmera sobre `Synthesia.exe` (SHA-256 7fbfa73d…361f). Restrição da rodada:
compreensão CONCEITUAL de mecanismos — nenhum código descompilado foi reproduzido neste documento
e nenhum algoritmo será transcrito; apenas descrições de comportamento e fatos nomeados.

## Motor musical — FUN_140333e70 (MidiComm_bass.cpp)

Procedimento de 5.074 B (0x140333e70–0x140335241), 1.070 instruções, 36 blocos, 31 strings
referenciadas (ev_2938dcaf… dossiê; facets ev citados abaixo). Descobertas:

- **Identidade**: referências ao caminho de build `C:\TeamCityAgent\work\…\src\Synthesia\midi\MidiComm_bass.cpp`
  — o módulo de BASS do Synthesia chama-se `MidiComm_bass` (coerente com as classes MidiComm*).
- **Sequência de carga** (evidenciada por referências de string em endereços do corpo):
  `LoadLibraryW("bass.dll")` → `GetProcAddress` por símbolo → `LoadLibraryW("bassmidi.dll")` →
  idem → `BASS_MIDI_GetVersion` consultado múltiplas vezes.
- **Degradação graciosa**: strings "Unable to load bass.dll, built-in synth will be unavailable.",
  "Unable to load bassmidi.dll, built-in synth will be unavailable.", "Unable to find '<X>' in
  bass[.dll|midi.dll], built-in synth will be unavailable.", ".  Disabling built-in synth."
  → o synth BASSMIDI é o "built-in synth" e o app roda sem ele se a carga falhar.
- **Version gating**: "Unexpected BASS version.  We want <X>" (BASS), "BASSMIDI <=2.4.14"
  (rejeita BASSMIDI ≤ 2.4.14 — exige > 2.4.14; o texto alvo exato está no binário, citado como
  evidência, não como especificação nossa). "Found <versão>" para sucesso.
- **Callees externos**: LoadLibraryW, GetProcAddress, FreeLibrary (KERNEL32) + ~26 funções internas.
  Callers: 0x14011d7a0, 0x1402d4880, 0x140336070 (caminho de inicialização do app — não
  profundamente analisado nesta rodada).
- H4 (registro via BASSplugin/PluginLoad): continua como mecanismo provável; o loader do
  MidiComm_bass usa GetProcAddress explícito por símbolo (padrão de host BASS com carga flexível).
  Confirmação do registro de plugin não observada nesta rodada.

## Pipeline gráfico — VSync: FUN_1401277f0 (ev_fb03866d…, dossiê ev_9d964284…)

- 38 instruções, 8 blocos. Resolvedor de `wglGetProcAddress` (OPENGL32) para
  `wglGetExtensionsStringEXT` → testa a extensão `WGL_EXT_swap_control` → se presente, obtém
  `wglSwapIntervalEXT` e guarda os ponteiros em dados globais (DAT_140519d50/58).
- Inicialização protegida por guarda thread-safe C++ (`_Init_thread_header/_footer`).
- 3 chamadores. Significado: VSync do contexto WGL é configurado dinamicamente e só quando a
  extensão existe; o intervalo efetivo aplicado em runtime NÃO é observável estaticamente.

## Motor temporal — uso de QueryPerformanceCounter (xrefs ev via `xrefs`)

- Import IAT de QPC (EXTERNAL:0x93) tem 5 referências: 3 sites de código
  (0x140068cb3, 0x14038f369, 0x1403940c2), 1 label de string (0x1403c90b9), 1 IAT.
- FUN_140068c80 (196 B): wrapper de QPC/QPF (0 chamadores diretos, 9 referências de entrada —
  provável uso indireto/virtual). FUN_14039406c (172 B) e FUN_14038f360 (25 B): usos diretos.
- win10-midi.dll também importa QPC (RECON 008) — o relógio de alta resolução é compartilhado
  entre áudio e MIDI.
- Ainda NÃO observado: onde o tempo musical é derivado (posição do canal BASS vs QPC puro).

## Motor de aprendizado — tela de estatísticas: FUN_140325fe0 (ev_86acae76…)

- 2.889 B, 629 instruções, 39 blocos, 27 strings referenciadas. Strings de UI/estado:
  `statRhythm`, `statMelody`, `statTotalSongs`, `statFirstSong`, `statNotesHeld`,
  `statTotalNotes`, `statRecital`, `profileDetailsScreen`, `anonymousUser`, `calculating`,
  `table`, `titleText`, `footer`, `backButton`, `deleteButton`.
- **Interpretação (evidência de nomenclatura, não de algoritmo)**: o Synthesia mantém
  estatísticas por perfil com categorias — ritmo (rhythm), melodia (melody), total de músicas,
  primeira música (data), notas seguradas (sustain/held), total de notas, recital.
- "Notebook" não aparece em strings definidas do Ghidra (UTF-16 ou packed — lacuna; o scan ASCII
  local do RECON 008 encontrou `Notebook`, possivelmente UTF-8/def-íntegro em outro bloco).
- Critérios de avaliação e erros: NÃO verificados nesta rodada (função de comparação
  executado-esperado não localizada; exigiria busca adicional além do orçamento).

## Concorrência — observações dirigidas

- Guardas de init thread-safe presentes até em módulos pequenos (VSync) — padrão consistente
  de inicialização estática protegida (C++ `_Init_thread_*`).
- O loader BASS centraliza carga/descarga (FreeLibrary em callee) — desligamento limpo.
- Nenhum dado novo de threads além do RECON 008 nesta rodada.

## Orçamento e honestidade

- Chamadas MCP: ~74 (limite 60 EXCEDIDO — o custo veio da sondagem de schemas de views/facets
  e das cadeias analyze_function + get_evidence_bundle). Tempo: ~50 min de 60.
- Sessão Ghidra aberta uma única vez e fechada com close_binary (limpeza OK).
- Descompilação usada apenas para leitura conceitual; nada copiado ou reproduzido.
