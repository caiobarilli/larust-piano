> **語言：** [Français](../../../fr/planning/grill-002/03-dependency-matrix.md) · [Português (BR)](../../../pt-BR/planning/grill-002/03-dependency-matrix.md) · [English (US)](../../../en-US/planning/grill-002/03-dependency-matrix.md) · **繁體中文**

# GRILL 002 —— 相依性矩陣（2026/12/04 官方驗證）

來源：crates.io/GitHub/官方網站，經 Dependency Matrix Engineer。**未驗證**項目均已標註——請勿視為事實。

| # | 相依性 | 版本 | 授權 | 成熟度 | 風險 | 備註 |
|---|---|---|---|---|---|---|
| 1 | midir | 0.11.2（2026/11/25） | MIT | 高（自 2015 年，活躍） | 低 | WinMM/WinRT/CoreMIDI/ALSA/JACK/WebMIDI；Android：**未驗證** |
| 2 | cpal | 0.18.2（2026/08/16） | Apache-2.0 | 高（RustAudio） | 低 | ASIO 選配需 Steinberg SDK；Android 經 oboe |
| 3 | wgpu | 30.0.2（2026/11/12） | MIT OR Apache-2.0 | 高（變動週期約 2–3 個月） | 中 | 對簡單 2D 而言過度工程；MSRV 1.87 |
| 4 | rust-sdl2 | 0.39.0（2026/11/18） | MIT（綁定）；SDL2 zlib | 高 | 低 | `bundled` 在 Windows 需要 CMake/Ninja |
| 5 | egui | 0.38.0（2026/12/01） | MIT OR Apache-2.0 | 高（minor 之間有破壞性變更） | 低 | eframe 涵蓋視窗+渲染（glow/wgpu） |
| 6 | oxisynth | 0.1.0（2025/05/25） | **LGPL-2.1** | 低至中（0.1.x，單一維護者；Neothesia/xsynth 使用中） | 中至高 | LGPL 靜態連結需原始碼+重連結；T5（FluidSynth 衍生作品）未在程式碼中解除 |
| 7 | FluidSynth | 2.5.2 / 穩定系列 2.4.8 | LGPL-2.1-or-later | 非常高 | 動態連結則低 | 經 DLL：即使在封閉產品中亦允許使用（註明 LGPL + 允許替換） |
| 8 | TinySoundFont | 無數字版本 | MIT | 中 | 低（技術） | 無內建 reverb/chorus；DSP 簡化 → **因品質淘汰** |
| 9 | windows-rs | 0.62.2 | MIT OR Apache-2.0 | 高（Microsoft） | 低 | WinRT MIDI 1.0 可；**新 MIDI Services（Midi2）：今日無 crate** |
| 10 | BASS/BASSMIDI | 2.4.16 | 專有 | 高（封閉） | 對商業未來為高 | 僅非商業免費已確認；價格**未驗證**（表單） |
| 11 | serde / serde_json | serde 1.x | MIT OR Apache-2.0 | 高 | 低 | 版本化 HTTP JSON 契約 |
| 12 | FluidR3_GM.sf2（內建候選） | — | **未驗證** | — | — | 內建前必須驗證（D9） |

## 建議組合
- **MIDI**：midir（MIT），v1 用 WinMM。**輸出**：cpal（Apache-2.0）。**渲染**：egui/eframe（MIT/Apache）。**合成**：FluidSynth-DLL（LGPL，動態連結）搭配 `trait SynthEngine`；oxisynth = 附條件於 T5 的 M2 實驗。**契約**：serde_json。
- 若 Maintainer 拒絕 LGPL 的全寬鬆替代組合：TinySoundFont —— **本輪因品質排除**；僅剩自研合成（高成本）—— 決策 XXX。

## 待驗證的未決點
1. T5：閱讀 oxisynth 儲存庫（FluidSynth 衍生 + 完整性）。
2. 內建 SF2 的授權（D9）。
3. midir-Android（D6/行動裝置）。
4. BASS 價格（僅在重新考慮策略性否決時相關）。
