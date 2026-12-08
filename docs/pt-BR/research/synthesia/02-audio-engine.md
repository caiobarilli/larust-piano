> **Idioma:** [Français](../../../fr/research/synthesia/02-audio-engine.md) · **Português (BR)** · [English (US)](../../../en-US/research/synthesia/02-audio-engine.md) · [繁體中文](../../../zh-TW/research/synthesia/02-audio-engine.md)

# RECON 008 — Motor musical do Synthesia 10.9 (BASS / BASSMIDI)

Fontes: un4seen.com (docs oficiais), REA target-free (imports/exports), strings ASCII locais,
docs públicas do Synthesia (readme.html, versão 10.9).

## Responsabilidades

- `bass.dll` — **BASS** (un4seen, família 2.4; site lista BASS 2.4.18.3): saída de áudio, mixagem,
  streams (push/pull), samples, decodificação (WAV/AIFF/MP3/OGG + ACM), buffers configuráveis,
  DSP/FX float 32-bit, gravação, 3D/EAX, sistema de add-ons.
- `bassmidi.dll` — **BASSMIDI** (add-on oficial; site lista 2.4.16): playback de MIDI e sequências
  de eventos customizadas, síntese por soundfonts SF2/SFZ (incl. SF2PACK e SF3 comprimidos),
  MIDI IN.

## Evidências REA

- `bass.dll`: 160.288 B, SHA-256 `94ff6f6d935292b6664779b06ddd6a63db274c962dc15e18723f9a46c5529d4f`
  (= RECON 004). Imports mínimos (ev_747da973ea61d2939d444ee8e4f37c47b45f05d078b61cdbd8b95a8f8e1d0020):
  user32 (MessageBoxA/wsprintfA), kernel32 (VirtualAlloc/VirtualProtect/VirtualFree, GetProcAddress),
  MSACM32 (`acmStreamOpen`), WINMM (`mixerOpen`), ole32 (`CoInitialize`), SHLWAPI, msvcrt.
  Exports: 106 (ev_3946d7f18ef984e21d9eb9763806528d790a5390d6bc76eed62c6265e9008f5d) — API BASS_* completa.
- `bassmidi.dll`: 80.064 B, SHA-256 `68d8ad5a5d2c84ada144424710a63241b35e3fe58191694ef9bf37e248e0fa98`
  (= RECON 004). Imports (ev_87c19c11820145947c5b726f07e695fe915850505f6d262869b820f2378f1a65): 5 DLLs,
  11 funções — **apenas `BASS_FXReset` importado de bass.dll estaticamente** (correção ao RECON 007,
  que falava de "link estático" amplo). Exports: 41 (ev_8cbb555df233247c3e7daf9d25c363d5e697a82354f212e6867916b5aaa4486c),
  incluindo `BASSplugin` — entrypoint do contrato de add-on do BASS (o carregamento pelo host se dá
  via `BASS_PluginLoad`, exportada pelo bass.dll; esse uso NÃO é observável estaticamente nesta fase).

## Hipótese H1 (RECON 005) — CONFIRMADA; mecanismo de carga detalhado no RECON 009

O `Synthesia.exe` contém, como strings ASCII (scan local read-only, RECON 008), exatamente 25
símbolos BASS/BASSMIDI resolvidos em runtime via `GetProcAddress` (imports KERNEL32 confirmados no
ev_57d087cb…), além do literal `bassmidi` (alvo da carga dinâmica). O RECON 009 confirmou o
carregador: FUN_140333e70 = `MidiComm_bass.cpp` — LoadLibraryW(bass.dll) → GetProcAddress →
LoadLibraryW(bassmidi.dll) → GetProcAddress → checagem de versão (BASS esperado; BASSMIDI > 2.4.14)
→ degradação graciosa ("built-in synth unavailable" / "Disabling built-in synth") —
ver docs/08-deep-analysis-recon009.md.

- Núcleo: `BASS_Init`, `BASS_Free`, `BASS_Start`, `BASS_Pause`, `BASS_GetConfig`, `BASS_SetConfig`,
  `BASS_GetInfo`, `BASS_GetVersion`, `BASS_ErrorGetCode`, `BASS_StreamFree`, `BASS_PluginFree`,
  `BASS_ChannelPlay`, `BASS_ChannelSetSync`, `BASS_ChannelSetAttribute`.
- MIDI/síntese: `BASS_MIDI_GetVersion`, `BASS_MIDI_StreamCreate`, `BASS_MIDI_StreamEvents`,
  `BASS_MIDI_StreamEvent`, `BASS_MIDI_StreamSetFonts`, `BASS_MIDI_FontInit`, `BASS_MIDI_FontInitUser`,
  `BASS_MIDI_FontLoad`, `BASS_MIDI_FontFree`, `BASS_MIDI_FontSetVolume`, `BASS_MIDI_FontCompact`.

## Reprodução musical, soundfonts, eventos, buffers

- Síntese: stream MIDI criado via `BASS_MIDI_StreamCreate` (não necessariamente arquivo MIDI) e
  eventos injetados com `BASS_MIDI_StreamEvents`/`BASS_MIDI_StreamEvent` — síntese orientada a
  eventos, não a arquivo.
- Soundfonts: strings `SoundFont`, `.sf2`, `.sf3` no Synthesia.exe; readme.html menciona SoundFont
  (4 ocorrências). `BASS_MIDI_FontInitUser` presente = suporte a fontes de dados customizadas.
  Localização física dos soundfonts empacotados NÃO investigada (recursos não extraídos).
- Buffers/sincronização: capacidade do BASS (BASS_Update/BASS_ChannelUpdate/BASS_ChannelSetSync,
  atributos deslizantes) confirmada nos exports do bass.dll; quais o Synthesia usa além dos 25
  símbolos acima é DESCONHECIDO nesta fase.

## Limitações

- Versão binária exata do BASS/BASSMIDI não confirmável sem executar `BASS_GetVersion` (proibido).
- Mecanismo BASSplugin/PluginLoad como caminho real de registro do add-on: hipótese (não observada).
- Semântica dos parâmetros de `BASS_MIDI_StreamSetFonts`/`BASS_ChannelSetAttribute` no Synthesia:
  não observada (exige descompilação).
