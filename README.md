# dotmatrix40 Wireless RMK Firmware

dotmatrix40 Wireless 向けの `RMK + nRF52840 + BLE + Vial` ファームウェアです。  
対象モジュールは `MDBT50Q-1MV2`、マトリクスは `4x12`、中央にロータリーエンコーダー (`EC12E2440301`) を搭載します。  
エンコーダー位置には予備のキースイッチパッド `SW305` (matrix `R3C5`) が重なっていますが、エンコーダーを実装した標準構成では未使用です ([SW305 / R3C5 について](#sw305--r3c5-について))。

個人が自分の使いやすいように作った RMK ファームウェアを公開しているものです。製品の公式ファームウェアではありません。

**書き込みとキーマップ変更の手順は [ユーザーガイド](docs/user_guide.md) を参照してください。** 以下は主に開発者向けの情報です。

関連ドキュメント:

- `CHANGELOG.md`: 実装履歴と重要変更
- `tools/battery-simulator/index.html`: 電池 1 本で使える日数の見積もり (ブラウザで開く)
- `docs/verification.md`: 検証結果
- `docs/issues.md`: 未解決課題

## Current Status

2026-09-13 時点: **有線 (USB) / 無線 (BLE、単三電池 1 本) デュアルモードの主要機能が実機検証済み**で、単三アルカリ 1 本を使い切るまでの約 2 ヶ月の連続使用実績があります。

- **5 レイヤー構成** (Layer 0=base, 1=fn (数字 / F キー), 2=symbol (記号 / メディア), 3=system (Bluetooth 設定), 4=user (空き))
- **USB**: Vial 認識・キー入力・remap・`.vil` import・再起動後保持 (keymap / encoder / macros / combos / tap dance)
- **BLE**: pairing (JustWorks + LESC)・通常入力・再起動後の bond 復元と自動再接続・電池駆動
- **BLE プロファイル 5 個** + Vial カスタムラベル (`BT1`〜`BT5` / `BT+` / `BT-` / `BTCLR` / `OUT`)
- **USB/BLE 接続モード切替** (`OUT` キー、flash 永続化) — 詳細は後述「接続モードと電源管理」
- **バッテリー残量報告** (BLE Battery Service、単三 1 本用カーブ)
- **省電力**: TX -4 dBm、電池駆動でアイドル 10 分 → 深いスリープ (LED 消灯、キー / エンコーダで復帰)
- フィラメント LED バックライト (PWM 7 段階調光、輝度永続化)
- ユーザー向け表示名: BLE / USB / Vial とも `dotmatrix40W RMK`
- 配布ファイル (リリースページに添付):
  - `dotmatrix40w-rmk-firmware.uf2` — 通常運用版
  - `dotmatrix40w-rmk-firmware-wipe-once.uf2` — 初回・トラブル時用の `clear_storage = true` 版 (起動時に storage 全消去。書き込んだら必ず通常版に入れ替えること)
- matrix scan は local patched `rmk` / `rmk-macro` を使い、`COL pull-up + active-low` 前提へ調整済み
- 実機で未確認の項目:
  - 全キー全レイヤーの総当たり
  - 5 プロファイルの全スロット総当たり (複数ホスト同時運用)
  - バッテリー残量カーブの低残量側精度 / スリープ中の実消費電流

## Verified Status

実機で確認できた項目:

- dotmatrix40W bootloader (旧 nice!60 no-SD 名義) で `dotmatrix40w-rmk-firmware.uf2` が受理される
- UF2 コピー後に自動 eject / reboot する
- USB 接続で `dotmatrix40W RMK` として認識される
- Vial が USB 経由で認識する
- USB 接続でキー入力が動作する
- USB 接続で複数キーの連続 remap が動作する
- USB 接続で encoder の CW / CCW remap が動作する
- USB 接続で `.vil` レイアウトファイルの import が完走する
- USB 接続で全 5 レイヤーが Vial UI に表示される (2026-07-15)
- BLE pairing / 通常入力 / bond 復元・自動再接続 / USB・BLE 切替 (2026-07-14)
- 5 BLE プロファイル構成: Vial カスタムラベル表示 / User8 (OUT) での切替 (2026-07-15)
- バッテリー残量が macOS の Bluetooth 一覧に表示される (2026-07-15)
- バッテリー残量が電池の消耗に追従して 0% まで低下する (v1.3.1、約 2 ヶ月使用の電池で 2026-09-10 に確認)
- 単三アルカリ 1 本を使い切るまでの完走 (2026-07 〜 2026-09-13、10 分アイドルスリープ込み)。BLE 切断時の開放電圧 0.55 V を実測し、v1.3.2 の残量カーブ下端を確定
- 電池駆動でアイドル 10 分 → 深いスリープ (LED 消灯) → キー押下 / エンコーダ回転で復帰・自動再接続 (2026-07-15、v1.3.3 のスリープ処理変更後も 2026-12-23 に確認)
- Web 版 Vial エディタでの BLE 接続・キーマップ編集 (2026-07-14)
- フィラメント LED バックライト (BL+/BL-/BL Toggle) が動作する
- バックライト輝度設定の電源再投入後復元が動作する
- Vial からバックライトキーの割当・使用が動作する

未確認項目:

- 全キー全レイヤーの総当たり確認
- 5 プロファイルの全スロット総当たり (BT1〜BT5 を複数ホストで使い分け)
- 中間域 (30〜70%) の残量表示と実際の残り時間の対応 (0% 側は 2026-09-13 に確定済み)
- Vial Lighting タブからの直接操作 (互換性問題で無効化中)

## Persistence Trade-off

v1.2.0 では Vial の各種データの永続化挙動は次のとおりです:

| 種類 | 反映 | 再起動後保持 |
|---|---|---|
| Keymap (各キーの割当) | ✅ 即時 | ✅ 永続化 |
| Encoder CW/CCW | ✅ 即時 | ✅ 永続化 |
| Macros / Combos / Tap dance (Morse) | ✅ 即時 | ✅ 永続化 |
| バックライト輝度 / ON/OFF | ✅ 即時 | ✅ 永続化 |
| **QMK Settings** (combo timeout、morse timeout、one-shot timeout、tap interval、permissive hold、prior_idle_time など) | ✅ セッション中のみ | ❌ 既定値にリセット |

**QMK Settings を永続化しない理由**: 旧版では `update_storage_field!` の fetch+modify+store サイクル (storage 全体スキャン + 書込み) が、Vial の `.vil` import 時に 9 個連続で発火し、executor を長時間占有してファームを USB 上で lockup させる回帰がありました。本リリースでは該当の flash 書込みを撤去 (RAM 内のみ更新) し、import の安定化を優先しました。既定値を変更したい場合は `keyboard.toml` の `[behavior]` セクションで指定してください。詳細は CHANGELOG 2026-05-07 のエントリを参照してください。

## Repository Layout

- `Cargo.toml`: firmware crate と BLE 依存関係
- `Makefile.toml`: `cargo make uf2 --release` 用タスク
- `.cargo/config.toml`: build target と `KEYBOARD_TOML_PATH`
- `build.rs`: 選択した `memory.x` 配置と `vial.json` 圧縮生成
- `keyboard.toml`: RMK matrix / BLE / storage / encoder 設定
- `vial.json`: Vial レイアウト定義
- `memory.x`: dotmatrix40W bootloader (app start `0x00001000`) 前提の linker memory map
- `vendor/rmk-0.8.2`, `vendor/rmk-macro-0.7.1`: dotmatrix40 Wireless 向け matrix polarity patch
- `src/main.rs`: `#[rmk_keyboard]` エントリポイント + `#[Overwritten(entry)]` で PWM バックライト初期化
- `docs/`: ハードウェア、マッピング、移植、検証、課題

## Prerequisites

必須:

- Rust stable
- `thumbv7em-none-eabihf` target
- `cargo-make`
- Python 3
- `objcopy` (Rust の `llvm-tools` に含まれるものを使うため、通常は別途インストール不要)

任意:

- `probe-rs` または `nrfjprog` for SWD flashing

例:

```bash
rustup default stable
rustup target add thumbv7em-none-eabihf
cargo install cargo-make --locked
```

`rust-src` と `llvm-tools` は `rust-toolchain.toml` で指定しているため、rustup 環境では初回ビルド時に自動で入ります。  
Rust 付属の objcopy が使えない場合は、PATH 上の `arm-none-eabi-objcopy` (GNU Arm toolchain) を代わりに使います。  
Homebrew + rustup 構成では、必要なら次を PATH に入れてください。

```bash
export PATH="$HOME/.cargo/bin:/opt/homebrew/opt/rustup/bin:$PATH"
```

## Build Target

- target triple: `thumbv7em-none-eabihf`
- MCU: `nRF52840`
- `.cargo/config.toml` で固定済み

通常ビルド:

```bash
cargo build --release
```

## UF2 Generation

このリポジトリでは次のコマンドで release build と artifact 生成をまとめて実行できます。

```bash
cargo make uf2 --release
```

生成される成果物:

- `target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware.elf`
- `target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware.hex`
- `target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware.bin`
- `target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware.uf2`

対象は dotmatrix40W bootloader (nice!60 no-SD ベースを dotmatrix40W 名義にリブランドしたもの) のみです。

- アプリ開始アドレス: `0x00001000`
- UF2 family ID: `0xADA52840` (動作確認済み ZMK UF2 と同じ値)

旧 `-nice60-nosd` / `-raytac-s140` variant は 2026-07-14 に廃止しました。Raytac/Adafruit + S140 bootloader (app start `0x00026000`) 向けの設定は、このリポジトリには含まれていません。

確認用:

```bash
cargo make --list-all-steps
find . -name "*.uf2" -o -name "*.hex" -o -name "*.bin" -o -name "*.elf"
```

## Memory Layout

- `memory.x`
  - bootloader baseline: dotmatrix40W bootloader (nice!60 no-SD `0.5.1.1` ベース)
  - application start: `0x00001000`
  - initial stack pointer: `0x20020000`
  - storage start: `0x000F0000`

`RAM LENGTH = 0x0001FFF8` (128KB)。64KB に戻すと BLE pairing 中にスタック枯渇でフリーズします。`0x20040000` ちょうどの SP は bootloader のアプリ妥当性チェックで invalid app と判定される可能性がありますが、`0x20020000` は実機で受入れ確認済みです。

UF2 block は動作確認済み ZMK UF2 に合わせ、すべて `payloadSize = 0x100`、target address は 256 byte 境界に揃えています。最後の block も `0xFF` padding を含む 256 byte payload として出力します。

どちらも `bootloader なしの SWD 直書き専用レイアウト` ではありません。  
bootloader を使わず `0x00000000` からアプリを書き込む場合は、別の SWD-only memory map と `storage.start_addr` の見直しが必要です。

## Flashing

### 1. Bootloader 初回導入 / 復旧

SWD で書き込みます。

- `SWDIO`: `P0.09`
- `SWCLK`: `P0.10`
- `RESET_N`: `P0.18`
- `3.3V`
- `GND`

bootloader source:

- dotmatrix40W bootloader (nice!60 no-SD `0.5.1.1` ベースを dotmatrix40W 名義にリブランドしたもの)

### 2. Bootloader Mode に入る

このプロジェクトは Adafruit 系 nRF52 UF2 bootloader 互換の挙動を前提にしています。実機では次の順で確認してください。

1. `RESET` を短時間で 2 回押して UF2 mass-storage が現れるか確認する
2. それで入らない場合は、`BOOT_N (P0.15)` を bootloader entry 信号として使う実装かを確認し、active 状態で reset する
3. どちらも使えない場合は SWD で bootloader / app を書き戻す

注意:

- `double reset` は採用 bootloader 系で一般的な方法です
- `BOOT_N` が外部操作としてどう露出しているかは dotmatrix40 Wireless 実機で未再確認です

### 3. UF2 書き込み

1. `cargo make uf2 --release` を実行する
2. `target/thumbv7em-none-eabihf/release/dotmatrix40w-rmk-firmware.uf2` を選ぶ
3. board を bootloader mode に入れる
4. 現れた UF2 mass-storage に `.uf2` をコピーする
5. 自動再起動後に BLE HID / USB HID を確認する

コピー後に mass-storage が自動で外れず、再起動もしない場合:

- bootloader が UF2 を受理していない可能性が高いです
- 実機に現在入っている bootloader (app start `0x00001000` 前提) を SWD 側から再確認してください

## BLE Pairing

1. firmware 書き込み後に再起動
2. キーボードを BLE 優先モードにする (`OUT` キー。初期状態は USB 優先なので、USB を抜けばそのままアドバタイズが始まる)
3. host OS の Bluetooth 設定で `dotmatrix40W RMK` を探してペアリングする
4. 必要に応じて Vial で layer を編集する

注意:

- BLE 名は `dotmatrix40W RMK`
- bond (ペアリング鍵) はプロファイルごとに flash へ保存され、再起動後も自動再接続します
- ペアリングをやり直す場合は host 側で登録解除し、キーボード側でも `BTCLR` キーで該当プロファイルの bond を消去してください

## 接続モードと電源管理

### USB / BLE 接続モード

キーボードは 2 つの接続モードを持ち、`OUT` キー (User8) を押すたびにトグルします。
モードは flash に保存され、再起動後も維持されます。

| モード | USB を挿すと | USB を抜くと | 用途 |
|---|---|---|---|
| **USB 優先** (初期値) | 有線に切替 (BLE は切断) | BLE で自動再接続 | 普段使い。「繋げば有線・外せば無線」 |
| **BLE 優先** | BLE 接続を維持 (USB は給電のみ) | BLE のまま | USB 給電しながら無線で使いたい場合 |

補足 (RMK 0.8.2 の挙動):

- BLE 優先モードで BLE 接続中は、**デスクトップ版 Vial (USB 経由) が応答しません**。Web 版 Vial (WebHID) は BLE 接続でも使えます
- BLE 優先モードでアドバタイズが 300 秒間接続されないと省電力待機に入り、USB 入力も一時停止します (任意のキー押下で復帰)

### BLE プロファイル (最大 5 ホスト)

Vial の `User` タブに専用ラベル付きで表示されます。

| キー | 機能 |
|---|---|
| `BT1`〜`BT5` | プロファイル 1〜5 へ切替 (ホストごとに bond を保持) |
| `BT+` / `BT-` | 次 / 前のプロファイルへ |
| `BTCLR` | 現在のプロファイルの bond を消去 (再ペアリング用) |
| `OUT` | USB / BLE 接続モード切替 |

### バッテリー残量報告

- BLE Battery Service でホストに残量 (%) を通知します (macOS では Bluetooth 設定の一覧に表示)
- 測定: `P0.02` (SAADC) を 30 秒間隔でサンプリング。分圧なし (セル電圧を直接測定。v1.3.1 で実測に合わせて修正)
- 残量カーブは単三アルカリ 1 本用 (0.55 V = 0%、1.35 V = 100%)。アルカリの放電曲線に沿った折れ線で、電圧ではなく残り時間に % が追従するようにしてあります (v1.3.2)
- 下限 0.55 V は「BLE が切れるまで使い切った電池の開放電圧」の実測値です (2026-09-13)。単三 1 本を昇圧して駆動しているため、セル電圧が 1 V を割っても動作は続きます
- 0% はほぼ停止直前を意味します。表示が一桁になったら交換してください
- 省電力のため、**残量の通知は直近 60 秒以内にキー操作があるときだけ**行われます (RMK の仕様)。放置中は表示が更新されません
- 低残量時に OS が通知を出すかどうかはホスト OS の裁量です

### 省電力と深いスリープ

- BLE の送信出力は **-4 dBm** (デスクトップ用途 ~1m 想定。ZMK 版と同値)
- **電池駆動で最後のキー / エンコーダ操作から 10 分**経過すると、深いスリープ (nRF52840 SYSTEM_OFF) に入ります
  - 突入時: フィラメント LED 消灯 + BLE 切断 (ホストの Bluetooth 一覧から消える)
  - 復帰: 任意のキー押下またはエンコーダ回転 → 1〜2 秒で再起動し、LED / BLE 接続とも元の状態に自動復帰 (最初の 1 打鍵は入力されません)
- **USB 給電中はスリープしません**
- 既知の挙動: スリープ突入 / 復帰で BLE 接続状態が変わる瞬間、同じホストに接続した Bluetooth イヤホン等の音声に一瞬ノイズが入ることがあります (ホスト側無線の時分割スケジューリングに起因。BLE 機器全般の挙動でファーム側から制御不可)

## Vial

- Vial definition name は `dotmatrix40W RMK` です
- `build.rs` が root の `vial.json` を圧縮して firmware に埋め込みます
- `storage.enabled = true` のため、Vial 変更は flash 永続化前提です
- keyboard ID は `build.rs` 内で固定しています
- `keyboard.toml` では BLE と storage が有効です
- RMK crate 側には BLE 用 Vial host service 実装が含まれています

### Vial の接続経路まとめ

| Vial | USB 接続 | BLE 接続 |
|---|---|---|
| デスクトップ版 (0.7.x) | ✅ 動作確認済み | ❌ 非対応 (USB HID のみ)。BLE 優先モードで BLE 接続中は USB 側も応答しない |
| Web 版 (WebHID) | ✅ | ✅ 動作確認済み (2026-07-14) |

推奨ワークフロー: **設定作業は USB 優先モード + USB 接続 + デスクトップ版 Vial** が最も安定します。BLE のままサッと変えたい場合は Web 版 Vial を使ってください。

注意: デスクトップ版 Vial は lzma-alone 形式の keyboard definition のみ decode できます。`build.rs` の圧縮形式 (`new_lzma_encoder` + `dict_size = 1 << 16`) を変更しないでください (v1.2.0 で `.xz` 化して `LZMAError` になった前歴あり)。

### Encoder Editing In Vial

- rotary の `CCW` / `CW` は `vial.json` 上で encoder index `0` の仮想 encoder key として定義します
- エンコーダーには押下入力がありません。`SW305 = matrix key 3,5` は通常キーとして Vial から変更できますが、標準構成では押せません ([SW305 / R3C5 について](#sw305--r3c5-について))
- 各 layer の既定 encoder 動作は `keyboard.toml` の `encoders = [["...", "..."]]` から生成されます
- USB 接続で Vial 上の encoder remap が動作することは v1.2.0 で確認済みです (storage 永続化込み)

初期値 (時計回り / 反時計回り):

- Layer 0: `MouseWheelDown` / `MouseWheelUp`
- Layer 1: `MouseWheelRight` / `MouseWheelLeft`
- Layer 2: `BacklightUp` / `BacklightDown`
- Layer 3 / 4: `Transparent` / `Transparent` (Vial 上で割当てて使う)

### SW305 / R3C5 について

`SW305` は「エンコーダーの押下スイッチ」ではありません。中央エンコーダーと同じ位置に重ねて用意された**キースイッチ用のパッド**で、matrix `R3C5` に配線されています。エンコーダーとは排他の実装選択肢です。

- **エンコーダーを実装した標準構成**: `SW305` のパッドにはスイッチが載らないため、`R3C5` は入力されません。初期キーマップでは base / fn / symbol / system とも `No` (無効) にしてあります
- **エンコーダーを外してスイッチソケットを実装した構成**: `R3C5` は他のキーと同じ通常キーとして機能します。keymap / Vial での割当がそのまま使えます

firmware 側はどちらの構成でも同じで、`keyboard.toml` の `matrix_map` に `(3,5)` を含めたままにしてあります。参考までに、純正 ZMK の `dotmatrix40W.dts` は matrix transform から `RC(3,5)` を除外しており、エンコーダー実装を前提とした扱いになっています。

なお `R3C6` (`SW306`) は欠番で、物理キーもパッドも存在しません。

## Matrix Scan Note

dotmatrix40 Wireless の matrix は、資料上 `ROW = D OUT`, `COL = D IN with PU` の構成です。  
RMK 0.8.2 の通常 matrix 実装は `input pull-down + active-high scan` を前提にしていたため、そのままでは「USB/Vial は見えるがキー入力が一切出ない」状態になりました。

このリポジトリでは `vendor/rmk-0.8.2` と `vendor/rmk-macro-0.7.1` を local patch し、次の極性へ合わせています。

- matrix inputs: `Pull::Up`
- idle output level: `High`
- selected scan line: `Low`
- pressed state: `input.is_low()`

この patch は dotmatrix40 Wireless 向けです。upstream RMK の挙動とは異なります。

修正対象:

- `vendor/rmk-0.8.2/src/matrix.rs`
- `vendor/rmk-macro-0.7.1/src/gpio_config.rs`
- `Cargo.toml` の `[patch.crates-io]`

この local patch を外すと、再び「USB/Vial は見えるがキー入力が出ない」状態に戻る可能性があります。

## Memory Layout Constraint (重要)

storage 領域は `0x000F0000` から始まり、bootloader 領域 (`0x000F4000`〜) の手前で終わる必要があります。

- **`[storage] num_sectors` の最大値は 4** (= 16 KiB、`0x000F0000`〜`0x000F4000`)
- 5 以上にすると wipe-once 起動時の `sequential_storage::erase_all` が bootloader を消去し、double-tap-reset DFU が機能停止します
- `build.rs` にガードを追加してあるので、`num_sectors > 4` ではビルドが panic で停止します

## Current Priorities

優先度順:

1. 全キー / 全 layer の総当たり確認 (フル実装基板での確認)
2. 5 プロファイルの全スロット総当たり (複数ホストでの使い分け)
3. バッテリー残量カーブの低残量側精度の実測突き合わせ / スリープ中の実消費電流測定
4. P0.26 BT 状態 LED の実装 (製品版基板向け。ZMK 版 status_led.c 相当)
5. encoder 回転方向の最終確認 (反転希望があれば `keyboard.toml` で `reverse = true`)

## Troubleshooting

### `cargo make` が見つからない

- `cargo install cargo-make --locked`
- `~/.cargo/bin` が PATH に入っているか確認

### `no usable objcopy found` と表示される

- `rustup component add llvm-tools` を実行する
- rustup を使っていない場合は GNU Arm toolchain を入れ、`arm-none-eabi-objcopy --version` が動くか確認する
  (Apple Silicon では Intel 版が PATH にあると `Bad CPU type in executable` で動かない)

### `cargo make uf2 --release` で `.uf2` が出ない

1. `cargo build --release` が通るか確認
2. `cargo make --list-all-steps` に `uf2`, `hex`, `bin`, `elf`, `build-firmware` が出るか確認
3. `target/thumbv7em-none-eabihf/release/` に `.hex` / `.bin` があるか確認
4. `.uf2` が実機 bootloader と一致しているか確認 (app start `0x00001000`)
5. `docs/issues.md` の既知課題を確認

### Vial 変更が保存されない

- `storage.enabled = true` になっているか確認
- `start_addr = 0x000F0000` が bootloader 配置と衝突していないか確認

### Vial では認識するがキー入力が出ない

- upstream RMK の既定 matrix scan 極性では dotmatrix40 Wireless に一致しません
- このリポジトリでは `vendor/rmk-0.8.2` と `vendor/rmk-macro-0.7.1` の local patch を前提にしています
- `Cargo.toml` の `[patch.crates-io]` を外すと、再び `USB/Vial は見えるがキーが無反応` に戻る可能性があります

### 電池駆動で BLE が突然切れた / 一覧から消えた

- 最後のキー操作から 10 分経過で深いスリープに入る仕様です (LED も消灯)
- 任意のキー押下かエンコーダ回転で 1〜2 秒で復帰・自動再接続します
- USB 給電中はスリープしません

### USB を挿したら BLE が切れた (または逆)

- USB 優先モードの仕様です (「繋げば有線・外せば無線」)
- USB 給電と BLE 接続を両立したい場合は `OUT` キーで BLE 優先モードへ

### バッテリー残量が 0% なのに動いている

- v1.3.1 以前の既知の挙動です。0% の閾値 (1.00 V) が実際の停止電圧 (0.55 V) よりかなり高く、0% 表示後も長時間動作していました
- v1.3.2 でカーブを実測に合わせたので、0% はほぼ停止直前を指すようになっています

### バッテリー残量が更新されない

- 残量の通知は「直近 60 秒以内にキー操作があるとき」だけ行われます (RMK の仕様)
- 何かタイプすれば最新値に更新されます

### BLE は見えるが入力しない

- `row2col` 設定
- ROW/COL pin 配列
- 実機 bootloader と使用した `.uf2` の組み合わせ (app start `0x00001000` 前提)
- `storage.enabled = true`
- `clear_storage = false`
- `start_addr = 0x000F0000`
- bootloader / app / storage の領域衝突がないか確認

## License

このリポジトリのコードは [MIT License](LICENSE-MIT) または [Apache License 2.0](LICENSE-APACHE) のどちらかを選んで利用できます。

同梱・利用しているソフトウェアには、それぞれのライセンスが適用されます。

- `vendor/` の [RMK](https://github.com/HaoboGu/rmk) (`rmk`, `rmk-macro`)、[TrouBLE](https://github.com/embassy-rs/trouble) (`trouble-host`)、[nrf-sdc](https://github.com/alexmoon/nrf-sdc) (`nrf-mpsl`) は dotmatrix40 Wireless 用に変更を加えたコピーです。ライセンスは各ディレクトリの `LICENSE-MIT` / `LICENSE-APACHE` を参照してください
- 配布する UF2 には Nordic Semiconductor の SoftDevice Controller と MPSL が含まれます。これらは [Nordic の 5-Clause ライセンス](https://github.com/nrfconnect/sdk-nrfxlib/blob/main/LICENSE) で提供され、Nordic 製 IC 上でのみ利用できます
