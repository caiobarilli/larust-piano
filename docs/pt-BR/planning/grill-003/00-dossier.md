> **Idioma:** [Français](../../../fr/planning/grill-003/00-dossier.md) · **Português (BR)** · [English (US)](../../../en-US/planning/grill-003/00-dossier.md) · [繁體中文](../../../zh-TW/planning/grill-003/00-dossier.md)

# GRILL 003 — Dossiê Consolidado (Experiência Musical e Arquitetura Funcional)

- **Data:** 2026-12-07
- **Orquestrador:** Étienne — L'Artisan du Code
- **Metodologia:** 4 rodadas sequenciais × 4 subagentes complementares (16 participações totais: Funcional/UX, Engenharia Reversa estática REA 7.0.0 + Ghidra 12.2, Arquitetura/Implementação independente, Auditoria crítica Devil's Advocate).
- **Governança:** Zero código proprietário copiado, zero recurso extraído, zero análise de licença/proteção, identidade visual mantida **estritamente em aberto** (`DEC-11`).
- **Status:** As decisões `DEC-01` a `DEC-11` foram formalmente aprovadas pelo Maintainer e registradas em [ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md) e [ADR 0007](../../../../.ai/adr/0007-escopo-musical-pedagogico-e-roadmap-v1-grill-003.md).

---

## 1. Cobertura das 10 Capturas de Referência `[OBS]`

| Captura | Tela observada | Controles e fatos-chave | Rodada(s) |
|---|---|---|---|
| `IMG (1)` | Seleção de prática da música | `Apenas assistir e ouvir!`, `Mãos, cores e instrumentos`; grade 3×3 (`Melodia`, `Ritmo`, `Recital` × `0/10` ME, `0/10` MD, `0/15` Ambas = 105 pts); 4 abas (`Instruções`, `Resumo do progresso`, `Gráfico de linhas`, `Pontos ganhos`). Defeito PT-BR: quebra apertada em `"Mão esquerda"` e baixo contraste em `0/10`. | R3, R4 |
| `IMG (2)` | Configurações → `Avançado` + navegação lateral (8 seções) | 7 switches gerais (`Reduce Motion`, `Partículas`, `Fanfarra`, `Benchmark` [traduzido `"Referência"`], `Touchscreen`, `Novidades`, `Recentes`) + 6 switches `Dados MIDI` (`Program Change`, `Bank Select`, `SysEx`, `Pedal`, `Zero Volume Key Lights`, `Force Unique Track Channels`) + `Redefinir`. Seção comercial excluída do La Rust Piano. | R1, R4 |
| `IMG (3)` | Configurações → `Gameplay` | 7 switches HUD (`Barra de Menu`, `Título`, `Pontos`, `Elogios`, `Alerta pausada`, `Aviso perda progresso`, `Auto-Hide Cursor`); execução (`Tocar tudo`, `Volume`, `Plano de fundo`, `Oitava auto`, `Etiquetas`, `High Contrast Labels`, `Silenciar pausa`); `Prática da melodia` (`Todas mantidas`, `Notas incorretas param música`, `Pontos auxiliares`). | R3, R4 |
| `IMG (4)` | Configurações → `Músicas` | Pasta de criação `(Nenhum)`; pastas monitoradas (`Desktop`, `Documents`, `Music`); `184` músicas incorporadas; botões `Ajuda` e `+`. | R3, R4 |
| `IMG (5)` | Configurações → `Dispositivos de música` | Entrada: `Virtual Piano` (`18` teclas), `MPK Mini Mk II` (`25` teclas). Saída: `Built-in MIDI Synthesizer` (`Tudo`), `MPK Mini Mk II` (`Off`), `Microsoft GS Wavetable Synth` (`Tudo` — risco de duplicação/flanging `[INFERIDO]`). | R1, R4 |
| `IMG (6)` | `Free Play` — Seletor GM + barra superior + teclado | Barra (`Gravar`, `- 120 BPM +`, `Metrônomo`, `Engrenagem`, `Lupa`, `La`, `Tela cheia`); 16 famílias GM × 8 = 128 programas; teclado exibindo 29 teclas visíveis (`C3–E5`), guias verticais B/C e E/F. | R1, R2 |
| `IMG (7)` | `Free Play` → Engrenagem | `Color & Instrument`, `Recorded Tracks`, `Chord Name` (+ algarismo romano diatônico), `Key Signature` (círculo das quintas) + `Major` → `C Major`. | R2, R4 |
| `IMG (8)` | `Free Play` → Metrônomo | Volume (`100%`) + `Desabilitado` e 7 padrões rítmicos (`4/4 Rock 1/2/Off-beat/Bossanova`, `3/4 Rock Waltz 1/2`, `4/4 Clap`). | R1 |
| `IMG (9)` | `Free Play` → Lupa (Zoom/Faixa) | Pan por arraste, 5 presets (`18`, `25`, `Todas as 88`, `Meu teclado`, `Personalizar`; sem preset `61`), `-`/`+` e `◀`/`▶`. | R2 |
| `IMG (10)` | `Free Play` → `La` (Etiquetas) | 2 abas (`Etiquetas de chave` / `Etiquetas das notas`), 8 modos (nenhum, oitavas, mapeamento virtual `A/W/S`, inglês `C/C#/D`, solfejo fixo, solfejo móvel, graus `1/2/3`, nomes simples `C/D/E`), filtro "somente minhas notas" (overflow PT-BR observado), `Label Size` (`+0`). | R2, R4 |

---

## 2. Síntese das Evidências Estáticas REA + Ghidra 12.2 e Confronto com RECONs 001–009 `[OBS]`

- **Correção a RECON 009 `C13` (`FUN_140333e70`):** O loader BASS não rejeita `BASSMIDI <= 2.4.14`; `BASS_MIDI_GetVersion` é opcional e a string serve apenas para log quando ausente. Os 25 ponteiros BASS (`0x1405188a0..0x140518960`) foram confirmados; mensagens curtas seguem por `BASS_MIDI_StreamEvents(RAW|NORSTATUS)`, `SysEx` é descartado em `MidiCommOutBass`, e `BASS_ChannelSetSync(BASS_SYNC_STALL=6)` atua apenas para expandir buffer (`+4 ms`), sem carregar `BASS_ChannelGetPosition`.
- **Correção a RECON 009 `C15` (Relógio QPC):** `FUN_14039406c` é `__security_init_cookie` (CRT). O relógio musical real usa `FUN_14038f360` (`QPC`) + `FUN_14038f37c` (`QPF`) → `FUN_1400063b0` (`steady_clock::now()`) → `FUN_1400bdb50` (`60000000 / bpm`, cursor congelado em pausa) — 100 % QPC puro.
- **Atualização vs documentação histórica (R3):** Na v10.9 (`FUN_140018090`), `Gameplay.NoteWindowUs = 400000` (400 ms) e `NoteWindowUsAfterFirst = 30000` (30 ms) (contra `165/95 ms` em changelog antigo); `184` músicas incorporadas.
- **Teclado, etiquetas e acordes (R2):** Coordenadas internas em militeclas (`0..52000`), proporções físicas padrão (22,5 mm / 13 mm / 148 mm); dicionário fechado de 182 rótulos rasterizados via GDI+ HiDPI (`Label_win32.cpp`); detecção de acordes por tabela O(1) de 4096 entradas (`2^12`), **sem notação slash-bass (`C/E`)**.
- **Persistência e biblioteca (R3):** Modelo híbrido SQLite 3 WAL (`users`, `settings WITHOUT ROWID`, `recorded_tracks`, `recorded_events`) + XML (`scores` de 15 campos, `songProgressCache`, `recentSongs`, `bookmarks2`, `folders`, `fingers`) + índice SQLite `:memory:` FTS4 (`NATNOCASE`, MD5, 10 índices); progresso calculado como **média das 3 melhores tentativas** (`FUN_140256190`).
- **Configurações, temas, atalhos e i18n (R4):** 157 chaves em 4 camadas (defaults → `machine` → SQLite `settings` → `override`); `Graphics.ReduceMotion` consulta `SPI_GETCLIENTAREAANIMATION (0x1042)`; temas XML validados contra tokens default; atalhos mesclados `default_bindings` + `bindings`; i18n XML com fallback automático em inglês (explicando strings não traduzidas nas capturas).
- **Incógnitas registradas `[DESCONHECIDO]` (sem bloqueio clean-room):** Conteúdo binário dos 7 `beat*` em `.rsrc`, call-sites individuais das 6 flags MIDI, 5 offsets `blackOffsetMm`, algoritmo `AutoShiftToBestOctave`, tratamento de CC64 na árvore de acordes, loop hit/miss interno de `PlayingState::Update`, pesos de `FUN_140255f40`, encoding MIDI interno em `<Binding>`.

---

## 3. Matriz de Rastreabilidade (Frentes × Capturas × Roadmap)

| Frente GRILL 003 | Capturas | Estado `main` (`M0`) `[OBS]` | Alvo v1 (M0–M5) / Fase 2 (M6+) |
|---|---|---|---|
| **1. UX / Modos / Free Play** | `IMG 1, 5, 6, 7` | Fora de M0 | **v1:** Free Play enxuto, `Watch & Listen`, `Melody`, `Rhythm`; **Fase 2:** `Recital`, gravação. |
| **2. Teclado & Teoria** | `IMG 6, 7, 9, 10` | `PianoState`/`ActiveChord` em `rp-core` | **v1:** `rp-core::theory`, zoom simples 88/faixa, etiquetas `None`/`English` (M1), `VirtualKeyboard` scancode, `ChordDetector` slash-bass + CC64 (M5); **Fase 2:** solfejo, graus, presets extras. |
| **3. MIDI & Instrumentos** | `IMG 2, 5, 6` | `rp-midi` (`midir` entrada única, sem `0xC0`/`0xE0`) | **v1:** `ProgramChange`, `PitchBend`, `PianoState` por canal (Canal 9 GM), `PedalState(u8)`, synth interno; **Fase 2:** MIDI-out, Key Lights (`D8`), `SysEx`, `BankSelect`. |
| **4. Motor Musical** | `IMG 6, 8` | `Clock`/`FakeClock`, `mpsc::sync_channel` | **v1:** `TempoMap`, `MusicalClock` monotônico (sem PLL), metrônomo clique simples (`TimeSignature`), SPSC lock-free; **Fase 2:** 7 padrões bateria, gravador `.mid`. |
| **5. Aprendizado & Avaliação** | `IMG 1, 3` | Fora de M0 | **v1:** `Evaluator` puro em `rp-core`, `CC64` estrito na avaliação / livre no áudio, `HandAssigner`, `SessionFact`; **Fase 2:** `Recital`, gráficos top-3. |
| **6. Configs & Acessibilidade** | `IMG 2, 3, 10` | Docs trilíngues, sem UI desktop | **v1:** WCAG AA 4.5:1, tokens `VisualRole`, `Reduce Motion`, navegação teclado, chaves i18n tipadas (+35 %); **Fase 2:** multi-touch completo, WCAG AAA, i18n completo 3 idiomas. |
| **7. Biblioteca & Licenças** | `IMG 4` | `laravel/` 0.2.0 (`/version`) | **v1:** scanner `.mid/.midi`, chave dupla `file_sha256` + `chart_fingerprint`, catálogo DP/CC0 + gate CI; **Fase 2:** `MusicXML`/`.kar`. |
| **8. Arquitetura** | Todas | `engine/` MIT + `unsafe_code="forbid"` + `deny.toml` | Ver [ADR 0006](../../../../.ai/adr/0006-arquitetura-ui-sintese-e-persistencia-grill-003.md). |
| **9. Identidade Visual** | Todas | Em aberto | Desacoplada via `VisualRole` (`DEC-11`), zero cópia Synthesia. |
| **10. Roadmap** | Todas | M0/R01 feito; M0/R02 físico pendente | Ver [Roadmap Revisado](01-revised-roadmap.md). |

---

## 4. Revisão Crítica da Arquitetura e Decisões Aprovadas (`DEC-01`–`DEC-11`)

1. **`DEC-01` (`D2-UI`):** `egui`/`eframe` (`wgpu`) atrás de `rp-render` 100 % dados, condicionado a um **spike técnico de 2 dias** (AccessKit + navegação por teclado, quebra/expansão +35 % i18n, 60 fps sustentados).
2. **`DEC-02` (`D3`):** Mantidos `unsafe_code = "forbid"` e `deny.toml` estrito em `engine/`; auditar `rustysynth` (licença, MSRV, árvore transitiva) e rodar benchmark CPU/qualidade atrás de `trait SynthEngine` antes de qualquer exceção FFI/LGPL.
3. **`DEC-03` (`D9`):** 1 SoundFont `.sf2` com licença permissiva auditada + catálogo inicial estritamente DP/CC0 validado por manifesto e gate de CI.
4. **`DEC-04` (`D12`/`XXX-3`):** Arquitetura **local-first SQLite 3 (WAL)** atrás de `trait SessionSink`. Na v1, `laravel/` atua exclusivamente como distribuidor de catálogo DP/CC0 e receptor *append-only* unidirecional de `SessionFact` (sem upload de `.mid` nem caminhos locais).
5. **`DEC-05` (`D7`):** M1 entrega apenas `None` e `English` (`C/C#/D`); solfejo, graus e oitavas ficam para pós-M4.
6. **`DEC-06` (Teoria):** `ChordDetector` com slash-bass (`C/E`) ON por padrão (toggleável) e `MinorSolfegeMode::LaBased`.
7. **`DEC-07` (MIDI/Metrônomo v1):** Entrada MIDI + synth interno + metrônomo clique simples na v1; MIDI-out, Key Lights (`D8`), `SysEx`, `BankSelect`, gravador multipista e padrões de bateria na Fase 2.
8. **`DEC-08` (`D11`):** `Watch & Listen`, `MelodyPractice` (`CC64` estrito na avaliação, livre na síntese) e `RhythmPractice` → `SessionFact` na v1; `Recital`, `MusicXML` e gráficos avançados na Fase 2.
9. **`DEC-09` (`D13`):** Zero `unsafe` (`ADR 0005`), sem `timeBeginPeriod` até que a calibração bare metal MPK prove necessidade.
10. **`DEC-10` (`D6`/`XXX-4`):** CI contínuo nos 3 SOs (`ADR 0005`), release/QA RT inicial focado em Windows na v1, perfis locais anônimos (auth remota opcional apenas em M5).
11. **`DEC-11` (Identidade Visual):** Estritamente em aberto e desacoplada via `VisualRole` até rodada dedicada de Design.

### Requisitos Transversais de Segurança e Robustez
- Parser MIDI defensivo (limites rígidos de tamanho/trilhas/eventos, zero `unwrap()`, fuzzing no CI).
- Teto de retângulos por frame em `SceneFrame` contra arquivos "Black MIDI".
- Proteção contra symlink loops no scanner de diretórios.
- Privacidade na sincronização: apenas `chart_fingerprint` e métricas agregadas.
