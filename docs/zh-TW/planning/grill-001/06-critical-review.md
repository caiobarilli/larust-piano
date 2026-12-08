> **語言：** [Français](../../../fr/planning/grill-001/06-critical-review.md) · [Português (BR)](../../../pt-BR/planning/grill-001/06-critical-review.md) · [English (US)](../../../en-US/planning/grill-001/06-critical-review.md) · **繁體中文**

# GRILL 001 — Devil's Advocate（彙整批判）

來源：5 位專家的提案（01–05）+ 協調者的張力 T1–T8。

## 嚴厲攻擊（對照證據驗證）

1. **T2 以證據解決 —— 反對 Perf Eng。** Synthesia 的時鐘是 QPC（C15，與 `win10-midi.dll` 共用）；UI↔BASS 位置的連結是 doc 07 的缺口 3（未觀察）。「音訊是時間的真值來源」= 無證據的假說。倖存的是：**單調 QPC 時鐘下指令；串流位置校正**（Graphics 的表述）。
2. **延遲目標彼此不一致。** 緩衝 5–10 ms（Audio）+ frame 16.6 ms（Graphics）已耗盡 e2e ≤ 10 ms；聲部 64（Perf）vs 128（Audio）——兩個數字、零量測。沒有測試台的目標 = 散文。→ 降級為願望（05）；裸機基準成為前提。
3. **Docker 作為延遲測試台自相矛盾（T6）。** Perf Eng 自己承認 VM 中計時器退化與音訊 null——然後提議在其中驗證 p99 ≤ 1 ms。Docker 只對吞吐與記憶體有效。延遲 = Windows 裸機。
4. **T5 = 未驗證的法律風險。** oxisynth 是 FluidSynth（LGPL）的翻譯/重新實作；若屬衍生作品，則繼承授權義務。沒有人打開過該儲存庫。雙重標準：「對 BASS 的可能否決」被驗證過，而最受青睞的候選卻沒有。→ 在驗證前決策被阻塞。
5. **「和弦 = 同時 NoteOn」是天真模型。** Synthesia 使用帶狀態的 `MidiState`/`Track`/`Event`/`Channel`（C6）：被 CC64 踏板維持的音符不是「同時的」。Melody practice 與 evaluator 需要帶狀態的音符語義。→ 保留極簡 `MidiEvent`，但在其上加上音符/踏板狀態機（而非時間合併）。
6. **`timeBeginPeriod`：Audio 的假說與證據矛盾。** C9 顯示 Synthesia **使用** `timeBeginPeriod`。在量測前排除它 = 對唯一的既有證據下注反方。→ 保留直到量測。
7. **4 個渲染候選而無淘汰準則** = 拖延。→ 由 Maintainer 依 doc 03（3）的準則淘汰。
8. **「精簡指令的 Rust facade」+ Web UI = 重新發明 RPC。** 若 Laravel/web 驅動會話（T7/T8），帶手動序列化的 pipes 付出 gRPC 的複雜度卻得不到其好處。→ 在原生視窗 vs Web 定案前，邊界被阻塞。

## 倖存者（受攻擊後仍然成立）
- trait `MidiBackend` + 穩定識別 + 測試 loopback（呼應 C6——`MidiComm*` 後的 3 個 backend）。
- 合成器的優雅降級 + 版本關卡（C13）。
- PHP 遠離音訊路徑；熱路徑原則上禁止按事件配置。
- 可注入時鐘 + MIDI loopback + 離屏渲染引擎（唯一被提出的具體可測試性）。
- 分層管線 + 時間剔除（結構，非實作）。
- Architect 的 v1 裁剪（反複雜度）。

## 專家間的矛盾（登錄）
- 64 vs 128 聲部（Perf vs Audio）——未決。
- WinRT 較優（MIDI）vs 1-backend-v1（Architect）——批判裁定 WINMM 為基座並與「fallback」一致；最終決策 = Maintainer（T1）。
- `tick_µs` vs 串流位置（T3）——兩個假說（doc 07 缺口 3）；需要單一決策者。
- 「音訊是真值來源」（Perf）×「音訊校正」（Graphics）——以證據解決（1）。

## 批判回報給 Maintainer 的決策
1. 在對 Rust 中 SF2 做任何承諾之前，先驗證 oxisynth 的授權與完整性——否則一開始就採用 FluidSynth FFI（LGPL）。
2. T1：v1 單一 backend —— WINMM（通用）或 WinRT —— 並關閉跨平台假說。
3. T8/T7：原生視窗 vs Web —— 阻塞 Laravel↔Rust 邊界；若為 Web，「少量指令」成為正式文件化的協定。
4. Windows 裸機 + 實體 MIDI 的測試台 = 任何延遲目標的前提。
5. `timeBeginPeriod`：先量測再排除。
