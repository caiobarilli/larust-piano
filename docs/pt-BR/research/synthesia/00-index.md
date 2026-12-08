> **Idioma:** [Français](../../../fr/research/synthesia/00-index.md) · **Português (BR)** · [English (US)](../../../en-US/research/synthesia/00-index.md) · [繁體中文](../../../zh-TW/research/synthesia/00-index.md)

# Dossiê técnico — Synthesia 10.9 (base de conhecimento para o la Rust Piano)

RECON 001–009 | Atualizado: RECON 009 | Alvo: `_ref\Synthesia\` (estático somente leitura)
Nenhum código proprietário, recurso extraído ou mecanismo de ativação reproduzido aqui.

## Documentos

- [01-midi.md](01-midi.md) — win10-midi.dll (WinRT), WINMM, 3 back-ends MIDI, descoberta de dispositivos
- [02-audio-engine.md](02-audio-engine.md) — BASS/BASSMIDI, H1 CONFIRMADA, soundfonts, eventos
- [03-graphics.md](03-graphics.md) — OpenGL/WGL + GDI+ + GDI32, .rsrc ~14 MB, FallingNotes
- [04-timing.md](04-timing.md) — QPC/QPF, timeBeginPeriod, sync de eventos
- [05-concurrency.md](05-concurrency.md) — threads/pools/locks, memória, gargalos públicos
- [06-learning-experience.md](06-learning-experience.md) — modos de prática (docs públicas)
- [07-architecture-map.md](07-architecture-map.md) — mapa de subsistemas, fluxos, lacunas
- [08-deep-analysis-recon009.md](08-deep-analysis-recon009.md) — análise Ghidra dirigida
  (loader MidiComm_bass, VSync, QPC, estatísticas de aprendizado)

## Descobertas confirmadas (com evidências REA) — RECON 009 adiciona C13–C16

| # | Descoberta | Evidência |
|---|---|---|
| C13 | Loader BASS central: FUN_140333e70 = MidiComm_bass.cpp — LoadLibraryW(bass.dll→bassmidi.dll) + GetProcAddress por símbolo, BASS_MIDI_GetVersion consultado, degradação graciosa ("built-in synth unavailable"/"Disabling built-in synth"), version gating ("Unexpected BASS version. We want <X>"; rejeita "BASSMIDI <=2.4.14") | ev_2938dcaf… + facets (strings/names/callers) |
| C14 | VSync: FUN_1401277f0 resolve wglGetExtensionsStringEXT, testa WGL_EXT_swap_control e habilita wglSwapIntervalEXT; guarda thread-safe de init | ev_fb03866d…, ev_9d964284… |
| C15 | QPC: wrapper FUN_140068c80 + 2 usos diretos (FUN_14038f360, FUN_14039406c); relógio compartilhado com win10-midi.dll | xrefs EXTERNAL:0x93, ev ev_4e5888a6… |
| C16 | Estatísticas de aprendizado por perfil: statRhythm, statMelody, statTotalSongs, statFirstSong, statNotesHeld, statTotalNotes, statRecital, profileDetailsScreen (FUN_140325fe0, 2.889 B) | ev_86acae76… |

| # | Descoberta | Evidência |
|---|---|---|
| C1 | Synthesia.exe: PE32+ amd64, 20.153.848 B, base 0x140000000, 9 segmentos, .text 4.190.208 B, .rsrc 14.675.968 B; 11.109 procedimentos, 9.684 strings (Ghidra 12.2) | ev_57d087cb…, ev_ff9d16f8… |
| C2 | 16 DLLs de sistema no import estático, 386 imports, 0 delay-imports | ev_57d087cb… |
| C3 | H1: BASS+BASSMIDI são os motores de síntese/áudio, carregados dinamicamente (25 símbolos BASS_*/BASS_MIDI_* como strings + `bassmidi` + LoadLibrary*/GetProcAddress) | ev_57d087cb… + scan strings 008 |
| C4 | bassmidi.dll importa bass.dll estaticamente APENAS para BASS_FXReset; integração primária via contrato de add-on (BASSplugin/BASS_PluginLoad) — mecanismo hipótese (H4) | ev_87c19c11… |
| C5 | win10-midi.dll = wrapper C++/WinRT do MIDI do Windows 10: 11 exports winrt_* (init/open in/out/send/reset/port_count/name/is_bluetooth/free) | ev_e208f85e…, ev_941667e6… |
| C6 | Três back-ends MIDI no Synthesia: WINMM (static), WinRT (wrapper), BASS (síntese) — classes MidiComm*/MidiState/Track/Event/Channel/Markers | ev_57d087cb… + strings |
| C7 | Descoberta de dispositivos: SetupDi* (Synthesia.exe) + CM_* (win10-midi.dll) | ev_57d087cb…, ev_941667e6… |
| C8 | Stack gráfico: OpenGL via WGL + GDI32 + GDI+ (texto/2D); `wglSwap` resolvido em runtime | ev_57d087cb… + strings |
| C9 | Timing: QPC/QPF, GetTickCount(64), timeBeginPeriod/endPeriod | ev_57d087cb… |
| C10 | Concorrência: threads, threadpool work, SRW locks, condvars, SList lock-free; PPL no wrapper WinRT | ev_57d087cb…, ev_941667e6… |
| C11 | Versão: Synthesia 10.9 (readme.html + synthesiagame.com) | docs públicas |
| C12 | Identidade dos 8 arquivos de _ref\Synthesia: hashes RECON 002×004 = 8/8 | validação Session Assistant |

## Hipóteses parcialmente confirmadas

- H1 → CONFIRMADA (C3). H4 (BASSplugin/PluginLoad como registro do add-on) → plausível, não observada.
- H2 (WS2_32 ordinais 8/9/14/15) e H3 (WinHTTP = update) → NÃO CONFIRMADAS (ev_57d087cb…).
- Teclado iluminado via midiOut (docs públicos) → coerente com `MidiCommOutWindows`, mecanismo não observado.

## Informações não verificadas

- Semântica interna de qualquer função (descompilação não autorizada nesta fase).
- Quais funções BASS além das 25 strings são usadas; parâmetros reais de configuração.
- Conteúdo dos recursos do .rsrc (não extraído, por restrição).
- Papel da rede (H2/H3); endpoints; ativação comercial (EXCLUÍDA por restrição).
- Estrutura interna de Notebook, partitura, avaliação de precisão.

## Limitações globais

- Análise estática + docs públicas: nada de runtime observado; Synthesia nunca executado.
- Strings extraídas por scan ASCII read-only local (sem evidence ID REA; método registrado no RECON 008).
- Contagens Ghidra cobrem apenas itens definidos (ev_87be2b4b…).
- Licenciamento BASS registrado como fato (grátis não-comercial; comercial pago) — decisão de
  arquitetura do la Rust Piano NÃO tomada (fora de escopo).

## Pendências (próximos RECONs sugeridos)

1. Descompilação dirigida restante (autorização já coberta no 009; restou orçamento):
   loop de render/cena (FallingNotes → GL), comparação executado-esperado do Melody Practice,
   ponte MidiCommOutBass → BASS_MIDI_StreamEvents (fluxo por evento), derivação do relógio musical.
2. Resolução H2 (ordinais WS2_32) e H3 (WinHTTP) — se rede entrar no escopo.
3. Inventário de recursos do .rsrc (tipos já em ev_46effdf0…) — só com autorização explícita.
4. Versões binárias de bass.dll/bassmidi.dll (BASS_GetVersion exigiria execução — proibida).
5. "Notebook"/modos em UTF-16 — strings definidas do Ghidra não os cobrem (gap de inventário).
