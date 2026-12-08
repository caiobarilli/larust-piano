> **Idioma:** [Français](../../../fr/research/synthesia/07-architecture-map.md) · **Português (BR)** · [English (US)](../../../en-US/research/synthesia/07-architecture-map.md) · [繁體中文](../../../zh-TW/research/synthesia/07-architecture-map.md)

# RECON 008 — Mapa arquitetural do Synthesia 10.9 (evidência-sustentado)

Estático apenas. Fluxos listados dependem de evidência citada; o que é inferência está marcado.

## Subsistemas e responsabilidades

| Subsistema | Componentes | Evidência |
|---|---|---|
| Janela/entrada UI | USER32 (janela, DPI, toque, teclado, SendInput) | ev_57d087cb… |
| Renderização | OPENGL32/wgl* + GDI32 + gdiplus (2D/texto) | ev_57d087cb…; string `wglSwap` |
| MIDI-in (hardware) | WINMM midiIn* + wrapper WinRT `win10-midi.dll` | ev_57d087cb…; ev_941667e6…; ev_e208f85e… |
| Descoberta de dispositivos | SETUPAPI (SetupDi*) + CFGMGR32 (devnode) | ev_57d087cb…; ev_941667e6… |
| Modelo musical interno | strings `MidiComm{In,Out}{,Windows,Bass}`, `MidiState/Track/Event/Channel/Markers` | scan strings RECON 008 |
| Síntese | BASSMIDI: StreamCreate/Events/Event, FontInit(User)/Load/Compact/SetVolume | strings RECON 008; ev_8cbb555d… |
| Saída de áudio | BASS: Init/Free/Pause, ChannelPlay/SetSync/SetAttribute | strings RECON 008; ev_3946d7f1… |
| MIDI-out (hardware) | WINMM midiOut* (incl. ShortMsg/LongMsg) + `MidiCommOutWindows` | ev_57d087cb…; strings |
| Rede/store | WINHTTP (10 funções), WININET, WS2_32 (ordinais 8/9/14/15) | ev_57d087cb… |
| Confiabilidade | dbghelp `MiniDumpWriteDump` | ev_57d087cb… |
| Concorrência | threads, threadpool, SRW/condvars, PPL (win10-midi) | ev_57d087cb…; ev_941667e6… |

## Fluxos de dados sustentados

1. **Descoberta → abertura**: SetupDi/CM_* → enumerar portas → `midiInGetNumDevs/Open` (WINMM)
   ou `winrt_midi_port_count`/`winrt_open_midi_in_port` (WinRT).
2. **Entrada → modelo**: eventos de porta (`midiInAddBuffer`/`ShortMsg` para WINMM; callbacks do
   wrapper WinRT) → `MidiCommIn` → `MidiState`/`MidiTrack`/`MidiEvent`.
3. **Reprodução → síntese**: modelo musical → `MidiCommOutBass` → `BASS_MIDI_StreamEvents`/
   `StreamEvent` → soundfont (FontInit/Load) → stream BASS → saída (BASS_ChannelPlay).
4. **Reprodução → hardware**: `MidiCommOutWindows` → `midiOutShortMsg`/`midiOutLongMsg`
   (ex.: teclados iluminados — docs públicos).
5. **UI**: loop de render GL (`wglSwap`) alimentado pelo tempo musical (QPC + posição do canal
   — ligação específica NÃO observada).
6. **Rede**: WinHTTP/WS2_32 (função desconhecida — provável update/store; NÃO VERIFICADO).

## Dependências entre componentes

- `bassmidi.dll` → `bass.dll` (import estático de 1 função: `BASS_FXReset`; integração
  principal pelo contrato de add-on `BASSplugin` — hipótese declarada).
- `win10-midi.dll` → WinRT (RoInitialize), CFGMGR32, ole32, PPL.
- `Synthesia.exe` → todos os DLLs locais por carga dinâmica (`LoadLibrary*` + `GetProcAddress`),
  exceto DLLs de sistema no import table.

## Lacunas de conhecimento (não preencher com suposições)

1. Semântica interna de funções/classes (exige descompilação — não autorizada nesta fase).
2. Pipeline exato de renderização (GL vs GDI+ por camada; shaders; scene graph).
3. Derivação do relógio musical e acoplamento UI↔BASS.
4. Quais funções BASS além das 25 strings o Synthesia usa (ex.: BASS_Update, BASS_SetVolume).
5. Papel da rede (WS2_32 ordinais, endpoints WinHTTP) — registrado, NÃO investigado
   (fora do escopo declarado e tangente a ativação comercial, excluído por restrição).
6. Localização/empacotamento de soundfonts no produto instalado.
7. Estrutura interna do Notebook/estatísticas de progresso.
8. draw de partitura (MusicXML → visual; 10.8 diz que info extra ainda não é usada).

## Hipóteses em aberto (não confirmadas nesta fase)

- H2 (RECON 005): WS2_32 ordinais 8/9/14/15 = WSAStartup/WSACleanup/gethostbyname/socket — não resolvida.
- H3 (RECON 005): WinHTTP/WinINET = atualização automática — não confirmada.
- H4: add-on BASSMIDI registrado via `BASS_PluginLoad`/`BASSplugin` — mecanismo plausível, não observado.
  (RECON 009: o loader MidiComm_bass — C13 — usa GetProcAddress por símbolo; o registro de plugin
  em si não apareceu na análise. H4 segue em aberto.)
