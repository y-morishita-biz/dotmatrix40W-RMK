# Known Issues And TODOs

## Current Status (v1.2.0 / 2026-05-07)

1. `cargo build --release` / `cargo make uf2 --release` 通過。
2. `NICE60` bootloader への UF2 コピー後に自動 eject / reboot することは確認済み。
3. USB 接続で:
   - Vial 認識 ✅
   - キー入力 ✅
   - 4 レイヤー (Layer 0-3) 表示 ✅
   - 複数キー連続 remap ✅
   - Encoder CW / CCW remap ✅
   - `.vil` レイアウトファイルの import (keymap + macros + combos + morse) ✅
   - 再起動後保持 (keymap / encoder / macros / combos / morse / backlight) ✅
4. 未解決なのは主に **BLE 全般** と **全キー全レイヤー総当たり**。

## Hardware Verification Pending

1. ~~BLE pairing~~ / ~~BLE 接続時の通常入力~~ / BLE 接続時の Vial 認識・live remap → 2026-07-14 に実機検証済み (CHANGELOG「BLE core 完成」参照)
2. Matrix scan on all populated switches (全 47 キー総当たり)
3. **BLE 5 プロファイル構成 (2026-07-15 実機検証済み)**:
   - BT1〜BT5 (User0〜4) でのプロファイル切替
   - BT+ / BT- (User5/6) での巡回切替
   - BTCLR (User7) での bond クリア
   - **User8 での USB/BLE 切替** (検証済みだった旧 User6 から移動。Vial 上の既存割り当ては要変更)
   - Vial (desktop / web) での customKeycodes ラベル表示

## Persistence Limitation (intentional)

QMK Settings (combo / morse / one-shot timeout、tap interval、permissive hold、prior_idle_time など) は **セッション中のみ** 反映され、再起動で `keyboard.toml` の `[behavior]` 既定値にリセットされます。

理由: `update_storage_field!` の fetch+modify+store サイクル (全 storage スキャン + 書込み) が `.vil` import で 9 個連続発火し、executor を長時間占有して USB lockup を起こしていたため、本リリースでは flash 書込みを撤去 (RAM 内のみ更新) しています。

既定値を変更したい場合は `keyboard.toml` の `[behavior]` セクションで指定してください。

## Matrix Scan Root Cause

1. dotmatrix40 Wireless の matrix は資料上 `ROW = D OUT`, `COL = D IN with PU` です。
2. upstream RMK 0.8.2 の通常 matrix 実装は以下を前提にしていました。
   - input pull-down
   - idle output low
   - selected output high
   - pressed state = `input.is_high()`
3. この不一致により、`USB/Vial は見えるがキー入力が一切出ない` 状態になっていました。
4. 現在は repo 内の local patch で以下へ変更しています。
   - input pull-up
   - idle output high
   - selected output low
   - pressed state = `input.is_low()`
5. 影響ファイル:
   - `vendor/rmk-0.8.2/src/matrix.rs`
   - `vendor/rmk-macro-0.7.1/src/gpio_config.rs`
   - `Cargo.toml` の `[patch.crates-io]`

## Firmware TODOs

1. F-LED 制御
   - `P1.09`
   - GPIO だけで十分か PWM が必要かを決める
2. Battery Monitor
   - `P0.03` で EN
   - `P0.02` を SAADC 読み
   - 分圧比と換算式を確定する
3. Indicator LED
   - 実制御ピンを回路図から再確定する
4. 英数 / かな
   - host ごとの実挙動確認
5. Layer 1 / Layer 2
   - 有線版 Remap export 入手後に最終移植する

## Vial Encoder Notes

1. RMK 0.8.2 には `VialCommand::GetEncoder` / `SetEncoder` が実装されています。
2. encoder map は storage へ保存される実装があります。
3. encoder に押下入力はありません。`SW305` (`R3C5`) は encoder 位置に重なる別のキースイッチパッドで、通常の matrix key として扱います (エンコーダー実装時は未使用)。
4. rotary の `CCW` / `CW` を Vial 上で編集するには、`vial.json` 側で encoder 仮想キーを定義する必要があります。
5. もし Vial app 上で encoder UI が表示されない場合:
   - `vial.json` の encoder legend 形式不備
   - Vial app 側のバージョン差分
   - 実機側で古い firmware が動いている
   を優先して疑います。

## Bootloader And Flashing Risks

1. 対応 bootloader は dotmatrix40W bootloader (nice!60 no-SD ベースを dotmatrix40W 名義にリブランドしたもの、`FLASH ORIGIN = 0x00001000`) のみです (2026-07-14 に variant 構成を廃止)。
   - 旧 `raytac-s140` variant (`FLASH ORIGIN = 0x00026000`) 向けの設定は、このリポジトリには含まれていません
2. mass-storage へ `.uf2` をコピーしても自動 eject / reboot しない場合:
   - bootloader がその `.uf2` を受理していない可能性が高いです
   - 実機の bootloader が app start `0x00001000` 前提のものか確認します
3. 動作確認済み ZMK UF2 は UF2 family ID `0xADA52840`、app start `0x00001000` でした。
   - RMK UF2 も同じ family ID と app start に合わせています
4. 初期 stack pointer が `0x20040000` ちょうどだと bootloader の app validation に落ちる可能性があるため、RAM を `0x20000008` 起点 128KB とし SP を `0x20020000` にしています (2026-07-14 の RAM 拡張以降。実機受入れ確認済み)。
5. 以前の UF2 生成では最後の block だけ `payloadSize != 0x100` になり、また HEX 直変換時に 256 byte 境界外 address が発生していました。
   - 現在は動作確認済み ZMK UF2 と同じく全 block `payloadSize = 0x100`、全 address 256 byte 境界です
6. `BOOT_N`
   - ピンアサイン表では `P0.15`
   - 外部からどう操作できるかは実機で未確認です
7. **`[storage] num_sectors` の上限は 4 (16 KiB)**:
   - storage 範囲は `start_addr (0x000F0000)` + `num_sectors * 4 KiB` で、bootloader 領域 (`0x000F4000`〜) を侵食しないこと
   - 5 以上にすると wipe-once 起動時の `sequential_storage::erase_all` が bootloader 前半を消し去り、double-tap-reset DFU が機能停止します (= UF2 経由で復旧不可、SWD 必須)
   - `build.rs` の `check_storage_bounds` でビルド時に panic で防止 (テスト済み)

## Tooling Notes

1. `cargo make` は `cargo-make` のインストールと PATH 設定が必要です。
   - 典型例: `cargo install cargo-make --locked`
   - 必要なら `~/.cargo/bin` を PATH に追加
2. UF2 生成は `objcopy` に依存します。
   - Rust 付属の `rust-objcopy` / `llvm-objcopy` を優先し、使えなければ PATH 上の `arm-none-eabi-objcopy` を使います (`tools/build_variant.py`)

## Adopted Decisions

1. matrix は `row2col`
2. app start は `0x00001000` (dotmatrix40W bootloader 単一構成、2026-07-14〜)
3. UF2 family ID は `0xADA52840`
4. initial stack pointer は `0x20020000` (RAM 128KB 化、2026-07-14〜)
5. UF2 payload size は全 block `0x100`
6. storage start は `0x000F0000`
7. `SW305` (`R3C5`) は encoder 位置のキースイッチパッドとして matrix に残す (エンコーダー実装時は未使用、スイッチ実装時に通常キーとして機能)
8. `ROW3/COL6` はレイアウト未使用セルとして除外する
