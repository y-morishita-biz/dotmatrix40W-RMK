# Verification

## Environment

- Repository: `dotmatrix40W-RMK-Firmware`
- Host OS: macOS
- Date: 2026-05-07 (last updated for v1.2.0)
- Target: `thumbv7em-none-eabihf`

## Repository Structure Check

Confirmed present:

- `Cargo.toml`
- `Makefile.toml`
- `.cargo/config.toml`
- `memory.x`
- `memory-raytac-s140.x`
- `keyboard.toml`
- `vial.json`
- `src/main.rs`
- `README.md`

## Source Cross-Checks Completed

- `dotmatrix40W_nRF52840ピンアサイン.xlsx`
- `SCH_Schematic_main_2026-05-03.pdf`
- `PCB_PCB_main_2026-05-03.pdf`
- `dotmatrix_40_keymaps.json`
- `260117_dotmatrix40Wへのファームウェア書き込み.zip`

## Confirmed Hardware Facts

- Matrix = 4 rows x 12 cols
- row pins are outputs
- col pins are pull-up inputs
- matrix direction = `row2col`
- matrix scan polarity = active-low
- encoder A/B = `P0.08` / `P1.08`
- encoder には押下入力なし
- `SW305 = R3C5` はエンコーダー位置に重なるキースイッチパッド (エンコーダーとは排他。標準構成では未実装のため入力されない)
- non-populated matrix position = `R3C6`
- supported bootloader baselines:
  - `nice_60_bootloader-0.5.1.1_nosd.hex`
  - `raytac_mdbt50q_db_40_bootloader-0.9.2_s140_6.1.1.hex`

## Build Result

- Status: passed
- Command:

```bash
cargo build --release
```

- Result: release firmware build succeeded
- Note: build uses local patched `rmk` / `rmk-macro` from `vendor/`

## UF2 Task Result

- Status: passed
- Command:

```bash
cargo make --list-all-steps
```

- Relevant output:

```text
[cargo-make] INFO - Project: dotmatrix40w-rmk-firmware
[cargo-make] INFO - Build File: Makefile.toml
[cargo-make] INFO - Task: default
...
No Category
----------
uf2 - Build both supported UF2 variants and copy the nice!60 build to the generic artifact paths [aliases: default]
uf2-nice60 - Build and convert the firmware into UF2 for the nice!60 no-SD bootloader
uf2-raytac-s140 - Build and convert the firmware into UF2 for the Raytac/Adafruit S140 bootloader
```

- Command:

```bash
cargo make uf2 --release
```

- Output:

```text
[cargo-make] INFO - Task: uf2
[cargo-make] INFO - Execute Command: "python3" "tools/build_variant.py" "--target" "thumbv7em-none-eabihf" "--profile" "release" "--binary" "dotmatrix40w-rmk-firmware" "--memory" "memory-raytac-s140.x" "--suffix" "raytac-s140" "--base" "0x00026000"
Compiling dotmatrix40w-rmk-firmware v0.1.0 (...)
Finished `release` profile [optimized] target(s) in 10.46s
[cargo-make] INFO - Execute Command: "python3" "tools/build_variant.py" "--target" "thumbv7em-none-eabihf" "--profile" "release" "--binary" "dotmatrix40w-rmk-firmware" "--memory" "memory.x" "--suffix" "nice60-nosd" "--base" "0x00001000" "--copy-generic"
Compiling dotmatrix40w-rmk-firmware v0.1.0 (...)
Finished `release` profile [optimized] target(s) in 7.39s
[cargo-make] INFO - Build Done in 19.08 seconds.
```

- UF2 header check:

```text
known-good ZMK UF2: start=0x1000, family=0xADA52840, initial SP=0x2000ce68
RMK nice60 UF2:    start=0x1000, family=0xADA52840, initial SP=0x20010000
RMK raytac UF2:    start=0x26000, family=0xADA52840, initial SP=0x20010000
known-good ZMK UF2: payloadSize=0x100 for all blocks, bad alignment count=0
RMK nice60 UF2:    payloadSize=0x100 for all blocks, bad alignment count=0
```

## Artifact Check

- Command:

```bash
find . -name "*.uf2" -o -name "*.hex" -o -name "*.bin" -o -name "*.elf"
```

- Output:

```text
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware.elf
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware.uf2
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware.bin
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware.hex
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware-nice60-nosd.bin
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware-nice60-nosd.elf
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware-nice60-nosd.hex
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware-nice60-nosd.uf2
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware-raytac-s140.bin
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware-raytac-s140.elf
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware-raytac-s140.hex
./target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware-raytac-s140.uf2
```

## Flashing Result

- Status: partially verified on hardware
- Confirmed:
  - `NICE60` bootloader volume accepts the generated `nice60-nosd` UF2
  - copied UF2 auto-ejects
  - device reboots after write
- Current documented flow:
  - SWD for bootloader / recovery
  - UF2 drag-and-drop for normal app updates

## BLE Result

- Status: core features verified on hardware (2026-07-14, macOS 26)
- Confirmed on hardware:
  - BLE pairing (JustWorks + LE Secure Connections、IRK 交換込み)
  - BLE 通常入力 (文字キー + encoder/media)
  - bond / ConnectionType の flash 永続化と再起動後の自動再接続
  - 電池 (単三 1 本) 駆動での入力
  - `User6` キーによる USB/BLE 接続タイプ切替 + 永続化
- 検証手段: `debug/usb-log` ブランチの USB CDC ログ + storage 物理ダンプ
- Pending:
  - BLE 接続時の Vial live remap / reboot persistence
  - iOS / iPadOS / Android / Windows との pairing 再確認 (修正後)
  - multi-profile (User0-2 切替)
  - 電池駆動での長時間安定性

## Matrix Scan Result

- Status: partially verified on hardware
- Firmware configuration completed for:
  - 4x12 matrix
  - `row2col`
  - active-low scan
  - missing `R3C6` layout position
- Root cause found during USB debugging:
  - upstream RMK normal matrix path assumed `pull-down + active-high`
  - dotmatrix40W requires `pull-up + active-low`
  - local patch added in `vendor/rmk-0.8.2` and `vendor/rmk-macro-0.7.1`
- Confirmed on hardware:
  - USB 接続でキー入力が動作する
- Pending:
  - 全キー全レイヤーの総当たり確認

## Encoder Result

- Status: USB-side fully verified on hardware (v1.2.0)
- Configured defaults:
  - Layer 0 CW / CCW = `AudioVolUp` / `AudioVolDown`
  - Layer 1 CW / CCW = `PageDown` / `PageUp`
  - Layer 2 CW / CCW = `BacklightUp` / `BacklightDown`
  - Layer 3 CW / CCW = `Transparent` / `Transparent`
  - push = `MediaPlayPause` (matrix key 3,5)
- Vial exposure:
  - push = matrix key `3,5`
  - CCW/CW = encoder index `0`
- Confirmed on hardware:
  - USB 接続で encoder editor UI が表示される
  - USB 接続で CW / CCW 変更が即時反映される
  - USB 接続で CW / CCW 変更が再起動後も保持される
- Pending:
  - BLE 側での同等動作

## Battery / Power Saving Result

- Status: core features verified on hardware (2026-07-15, macOS 26 + 単三アルカリ 1 本)
- Confirmed on hardware:
  - バッテリー残量が macOS の Bluetooth 一覧に表示される (新品アルカリで 100%)
    - 旧ファームでは battery level characteristic が常に 0 を返していたので、
      ADC → BLE Battery Service の経路が機能していることの確認になる
    - 計算の裏取り: 1.6V * 503/1503 = 0.535V → ADC 値 ~609 → 逆算 1599 mV
      → カーブ上限 1350 mV 超えで 100%。表示値と整合
  - 電池駆動でアイドル 10 分 → SYSTEM_OFF 突入
    (F-LED 消灯 + アドバタイズ停止 + Bluetooth 一覧から消えることで確認)
  - キー押下で復帰 → LED が元の輝度で点灯 → BLE 自動再接続
  - -4 dBm での pairing / 接続維持
- Confirmed on hardware (追記 2026-07-15):
  - エンコーダ回転での sleep 復帰
- Known behavior (仕様として許容):
  - sleep 突入 / 復帰で BLE 接続状態が変わる瞬間、同じ Mac に接続した
    AirPods の音声に一瞬ノイズが入る。ホスト側 Bluetooth 無線の時分割
    スケジューリングに起因し、ファーム側から制御不可 (BLE 機器全般の挙動)
- Confirmed on hardware (追記 2026-09-10、v1.3.1 での長期使用):
  - 単三アルカリ 1 本で約 2 ヶ月 (2026-07 〜 2026-09) トラブルなく連続使用
    (10 分アイドルスリープ込み、日常的なタイピング用途)
  - 残量表示が電池の消耗に追従して低下し、macOS の Bluetooth 一覧で 0% に到達
    (v1.3.1 の「常に 100%」修正が長期でも有効であることの確認)
  - 0% 表示後も pairing / 通常入力ともに正常。単三 1 本を boost 回路で
    3.5V に昇圧しているため、セル電圧が旧閾値 1.00V を割っても昇圧 IC の
    動作下限まで給電が続く。旧閾値は「早すぎる 0%」だった
- Confirmed on hardware (追記 2026-09-13、電池を使い切るまで完走):
  - 0% 表示のまま使い続け、**BLE が切れるまで到達**。その時点のセル
    開放電圧をテスターで実測して **0.55V**
  - これにより昇圧回路の実動作下限が確定した。昇圧 IC の型番は未特定だが
    0.5V 級まで動く品種である。旧閾値 1.00V は実停止よりはるかに早かった
  - 注意: ADC は負荷中の電圧を読む。消耗したセルは内部抵抗が高く、昇圧の
    入力電流で数十〜百 mV 沈むため、停止時点の ADC 相当値は 0.55V より低い
  - この実測を受けて v1.3.2 で残量カーブを再設計:
    下限を 550 mV に下げるだけの線形近似では 1.0V で 56% と表示されて
    しまう (アルカリは 1.0V までに容量をほぼ出し切るため)。アルカリの
    放電曲線に沿った 12 点の折れ線 + 線形補間に置き換え、
    「0% = ほぼ停止」と「% が残り時間に追従」を両立させた
- Pending:
  - USB 給電時にスリープしないこと
  - 中間域 (30〜70%) の表示と実際の残り時間の対応。折れ線カーブは
    アルカリの一般的な放電曲線から起こしたもので、本機の負荷条件での
    突き合わせは未実施。次の電池で「表示 % と経過日数」を記録すると
    カーブの中間点を補正できる
  - スリープ中の実消費電流の実測 (電池持ちは約 2 ヶ月の実績で代替)

## Vial Result

- Status: USB-side fully verified on hardware (v1.2.0)
- Implemented:
  - Vial definition name = `dotmatrix40W RMK`
  - `build.rs` compresses `vial.json` into generated config
  - root `vial.json`
  - storage enabled
  - 4 layer 構成 (Layer 0=base, 1=fn, 2=media, 3=user1)
- Confirmed on hardware:
  - USB 接続で Vial で認識する
  - USB 接続で 4 レイヤーすべてが Vial UI に表示される
  - USB 接続で複数キー連続 remap が動作する
  - USB 接続で encoder の CW / CCW remap + persistence が動作する
  - USB 接続で `.vil` レイアウトファイルの import (keymap + macros + combos + tap dance) が完走する
  - USB 接続で keymap / encoder / macros / combos / tap dance / backlight の永続化が動作する
- Pending:
  - BLE 接続時の認識
  - BLE 接続時の live remap
  - BLE 接続時の reboot persistence
- Known limitation:
  - QMK Settings (combo / morse / one-shot timeout 等) は意図的に永続化していない (詳細: README の Persistence Trade-off / CHANGELOG 2026-05-07)

## Visible Names

- BLE advertising name: `dotmatrix40W RMK`
- USB product name: `dotmatrix40W RMK`
- Vial definition name: `dotmatrix40W RMK`

## Persistence Result

- Status: USB-side verified on hardware (v1.2.0)
- Configured:
  - `storage.enabled = true`
  - `clear_storage = false`
  - `start_addr = 0x000F0000`
  - `num_sectors = 4` (max safe value, build.rs guards against overlap into bootloader at `0x000F4000`)
- Verified persisting across reboots:
  - Keymap (`KeymapKey` entries)
  - Encoder CW / CCW (`EncoderKeymap` entries)
  - Macros / Combos / Tap dance (Morse) (`MacroData` / `ComboData` / `MorseData`)
  - Backlight brightness + ON/OFF (`BacklightConfig`)
- NOT persisted (intentional, see README Persistence Trade-off):
  - QMK Settings (combo / morse / one-shot timeout、tap interval、permissive hold、prior_idle_time、unilateral_tap、hold_on_other_key_press)

## Backlight (F-LED) Result

- Status: verified on hardware
- Implementation:
  - PWM0 + P1.09, max_duty=1000, 7段階調光
  - `BacklightUp` / `BacklightDown` / `BacklightToggle` キーコード対応
  - Vial からバックライトキーの割当変更に対応
- Confirmed on hardware:
  - BL+ で段階的に輝度上昇
  - BL- で段階的に輝度低下 (brightness 0 = 完全消灯)
  - BL Toggle で設定済み輝度を保持した ON/OFF 切替
  - Vial 接続時に LZMA エラーなし
  - Vial からバックライトキーを割当・使用可能
- Pending:
  - Vial lighting タブ UI からの直接操作 (Vial 0.7.5 互換性問題により無効化中)

## Known Gaps

1. BLE 接続で変更したキーマップの再起動後の保持と、5 プロファイルすべての切り替えは実機未検証 (pairing / 通常入力 / 自動再接続 / Web 版 Vial での編集は 2026-07 に確認済み)
2. 全キー全レイヤー総当たりは実機未検証
3. Indicator LED は未実装。残量表示は実装済みだが、中間域の精度とスリープ中の消費電流は未測定
4. `raytac-s140` variant の実機検証は `nice60-nosd` variant 経由でのみ行われており、Raytac/Adafruit + S140 bootloader 個体での確認は未完了
5. Vial Lighting タブ UI は Vial 0.7.5 互換性問題により無効化中 (Via ハンドラ側は実装済み)
6. QMK Settings の永続化は意図的に無効化中 (CHANGELOG 2026-05-07)
