# Changelog

このファイルは dotmatrix40W RMK firmware の重要変更だけを残します。  
細かい調査ログは `docs/verification.md` を参照してください。  
v1.3.2 以前は非公開で開発していたため、記録に出てくるファイルやコミットの一部はこのリポジトリにありません。

## v1.3.3 - 2026-12-24 (初期キーマップ / Bluetooth / 省電力の修正)

### Fixed

- **初期キーマップに Q〜P がなく、書き込んだ直後は通常の文字入力ができなかった問題を修正** (`keyboard.toml`)。最上段が `Esc 1〜0 Backspace` で、`Q W E R T Y U I O P` がどのレイヤーにもなかった (v1.0.0 から)
- **USB 接続中に BLE の接続待ちがタイムアウトすると、次の打鍵まで Vial が認識されない問題を修正** (`vendor/rmk-0.8.2/src/ble/mod.rs`, `usb/mod.rs`)。タイムアウト後に USB を挿した場合も復帰する
- **深いスリープ中も電池監視回路に電流が流れ続けていた問題を修正** (`src/main.rs`)。`P0.03` (BAT_MONITOR_EN) を HIGH のままにしていたため、回路図からの計算で電池側に約 1.2 mA の消費があった。スリープからの復帰と Bluetooth の自動再接続は実機で確認済み (2026-12-23)。消費電流の実測は未実施

### Changed

- 初期キーマップを、40% キーボードで一般的な構成に変更。英字などの位置は製品のキーキャップの刻印に合わせ、`Fn` で数字と F キー、`かな` の長押しで記号とメディア、両方で Bluetooth 設定に入る。`Tab` は長押しで `Ctrl`。Layer 4 は空き
- エンコーダーの初期動作を音量調整からスクロールに変更 (base = 縦、fn = 横、symbol = バックライト輝度)

### Build

- UF2 にビルドした PC のフォルダー名が残らないように変更 (`tools/build_variant.py`)
- ライセンスを `MIT OR Apache-2.0` とし、`vendor/` に各ライブラリのライセンス本文を追加

### Verified (2026-12-23、実機)

- 新しい初期キーマップでの文字入力
- USB 接続での Vial の認識
- Bluetooth 接続、残量表示、深いスリープからの復帰と自動再接続
- 未確認: BLE 優先モードで接続待ちが時間切れになった後の Vial の認識、スリープ中の消費電流

### Docs

- 書き込みからキーマップ変更までの手順を `docs/user_guide.md` に追加

### 更新時の注意

- Vial で変更したキーはそのまま残るが、**変更していないキーは新しい初期値に変わる**。更新前に Vial の `Save current layout...` でキーマップを保存しておき、更新後に読み込めば元に戻せる

## v1.3.2 - 2026-09-13 (バッテリー残量カーブを実測に合わせて再設計)

### Changed

1. **残量カーブを線形近似 (1000〜1350 mV) からアルカリ放電曲線の折れ線 (550〜1350 mV) に変更** (`vendor/rmk-0.8.2/src/input_device/battery.rs`)
   - 実測 (2026-09-13): BLE が切れるまで使い切った単三アルカリの開放電圧が **0.55V**。本機は単三 1 本を boost 回路で 3.5V に昇圧しており、昇圧 IC は 0.55V 付近まで動作を続ける。旧閾値 (ZMK 版と同じ 1.00V = 0%) は実際の停止よりはるかに早く 0% に到達していた
   - ただし下限を 550 mV に変えるだけの**線形近似では逆に破綻する**。アルカリ電池は 1.0V までに容量をほぼ出し切るため、線形だと 1.0V で 56% と表示して直後に停止してしまう
   - よってアルカリ単三の低電流放電曲線に沿った 12 点の折れ線テーブル + 線形補間に置き換えた。「0% = ほぼ停止」を保ちつつ、中間域の % が実際の残り時間に追従する
   - 上限 1350 mV (100%) は変更なし

   | セル電圧 | v1.3.1 (線形 1000) | v1.3.2 (折れ線) |
   |---|---|---|
   | 1.30V | 85% | 92% |
   | 1.20V | 57% | 65% |
   | 1.10V | 28% | 36% |
   | 1.00V | 0% | 16% |
   | 0.90V | 0% | 8% |
   | 0.70V | 0% | 1% |
   | 0.55V 以下 | 0% | 0% |

   - ADC は負荷中のセル電圧を読む (消耗したセルは内部抵抗が高く、昇圧の入力電流で数十〜百 mV 沈む) ため、下端を開放電圧の実測値と同じ 550 mV に置くことで 0% は実際の停止よりわずかに早く来る。これは交換猶予として意図的

### Verified

- 単三アルカリ 1 本で約 2 ヶ月 (2026-07 〜 2026-09) のトラブルなしの連続使用 (10 分アイドルスリープ込み)
- 残量表示が消耗に追従して 0% まで低下する (v1.3.1 修正の長期確認)
- 電池を使い切るまでの完走 (0% 表示 → 継続動作 → BLE 切断 → 開放電圧 0.55V)。これにより昇圧回路の実動作下限と残量カーブの下端が確定した

### Docs

- README のバッテリー節に残っていた「分圧 503k/1503k」の記述を v1.3.1 の実装 (分圧なし) に合わせて修正
- Troubleshooting に「残量 0% なのに動いている」を追加
- `docs/hardware_notes.md` の Power 節に昇圧回路の実動作下限 (0.55V) を追記

## 2026-12-22 (ビルド環境の整理)

firmware 変更なし。

### Changed

- **UF2 生成で Rust 付属の objcopy を優先するよう変更** (`tools/build_variant.py`)。候補を実際に起動して確かめ、使えなければ PATH 上の `arm-none-eabi-objcopy` を使う。Apple Silicon で Intel 版が PATH にあると `Bad CPU type in executable` で UF2 生成が止まる問題への対応
- `rust-toolchain.toml` の `components` に `llvm-tools` を追加

## 2026-08-05 (リポジトリ整理 / ドキュメント修正)

firmware 変更なし。

### Changed

1. **`SW305` の記述を修正** (README / CLAUDE.md / docs 一式)
   - 「エンコーダー押下スイッチ」ではなく「エンコーダー位置に重なるキースイッチ用パッド (排他実装)」と明記
   - エンコーダー実装の標準構成では `R3C5` は入力されない。エンコーダーを外してスイッチソケットを実装した場合のみ通常キーとして機能する
2. **リポジトリ棚卸し**
   - 誤ってコミットされていた `target/` (ビルドキャッシュ 385MB) を追跡解除し、履歴からも除去 (git filter-repo による履歴書き換え。全コミットハッシュが変更されている)
   - 2026-07-14 のデバッグ切り分け用ビルド `artifacts/debug-usb-log/`, `diag-keymap-only/`, `diag-no-flash/`, `diag-no-settings/` を削除 (廃止済み raytac-s140 variant を含む旧構成のため。必要なら git 履歴から復元)
   - 役割を終えた `docs/ble_bringup.md` (v1.2.0 時点の BLE 検証手順書) を削除。検証結果は `docs/verification.md` に反映済み
   - `docs/handoff.md` を現状 (v1.3.1) に合わせて更新

## v1.3.1 - 2026-07-29 (バッテリー残量の修正)

v1.3.0 のバッテリー残量表示が **常に 100% のまま変化しない**不具合の修正。

### Fixed

1. **ADC の分圧比が実装と不一致** (`keyboard.toml`)
   - `adc_divider_measured` / `adc_divider_total` を **503 / 1503 → 1 / 1** に修正
   - ZMK の dts には 503k / (1000k + 503k) の分圧が記載されているが、実測では
     P0.02 にセル電圧がそのまま来ている。503/1503 を掛けると 1.30V を 3.88V と
     誤解釈し、**電池が尽きるまで残量 100%** になっていた
   - 検証: 残量カーブを電圧表示に差し替えた診断ファームで ADC ピン 1.30V を確認、
     同時刻のテスター実測 1.32V と一致。修正後は表示 87% / 実測 1.32V (誤差 15mV)
   - 副次効果: 分圧しないぶん ADC 分解能が約 3 倍になる
2. **残量の更新がホストに届かない** (`vendor/rmk-0.8.2/src/input_device/battery.rs`)
   - upstream は「% が変化したときだけ」通知を signal するが、受け手の
     `BleBatteryServer` は「打鍵から 60 秒以内」でなければ受け取った更新を破棄し、
     次の signal を待ち直す。% の変化は数時間に 1 回しか起きないため、
     更新はほぼ必ず条件を外して捨てられ、接続直後の 1 回しか通知されなかった
   - 変化の有無に関わらず毎回 (ADC 周期の 30 秒ごと) signal するよう変更
3. **表示が大きく振れる** (同上)
   - 打鍵 / BLE 送信 / バックライトの電流パルスでセル電圧が数十 mV 沈み、
     瞬時値をそのまま使うと 84〜97% のように振れていた
   - 指数移動平均 (EMA, N=8 / 時定数約 4 分) を追加。単発の落ち込みは 1/8 に減衰し、
     電池の実際の消耗には追従する

### Notes

- 残量カーブ (1000mV=0% / 1350mV=100%) は ZMK 版と表示を揃えるため変更していない
- 深いスリープから復帰すると EMA はリセットされる (SYSTEM_OFF で RAM が失われるため)。
  復帰直後の 1 回目のみ生値になる
- 電池駆動 + BLE で打鍵ラグが出る事象を観察中。同じ電池でも電源入れ直しで解消した
  ため、2.4GHz 帯の混雑が原因の可能性。電池電圧との相関は経過観察中

## 2026-07-15 (Phase 2/3: バッテリー残量 + 省電力)

### Added

- **バッテリー残量報告 (BLE Battery Service)**: `battery_adc_pin = "P0_02"` (SAADC AIN0、分圧 503k/1503k、extra_power レール給電)。30 秒間隔で測定し BLE ホストに残量% を通知
- **単三 1 本用の残量カーブ**: upstream の LiPo (3.6〜4.2V) カーブ + vddh 誤判定ヒューリスティック (満充電 ADC 値 ~514 が誤判定レンジに入る) を、ZMK 版と同じ 1000mV (0%) 〜 1350mV (100%) の線形カーブに置換 (`vendor/rmk-0.8.2/src/input_device/battery.rs`)
- **深いスリープ (SYSTEM_OFF)**: 電池駆動 (VBUS なし) で **最後のキー操作 / エンコーダ操作から 10 分**経過したら SYSTEM_OFF へ (RMK 版独自の仕様。ZMK 版は既定の 15 分)。BLE 接続中でもアイドルなら寝る。突入前に **F-LED (P1.09) を消灯** (SYSTEM_OFF 中も GPIO 出力状態は保持されるため、PWM を止めるだけでは点灯したままになる。ZMK の `pwm0_sleep` / `low-power-enable` 相当)。全キー / エンコーダ回転の GPIO SENSE で復帰 (リセット経由、bond は flash から復元して自動再接続)。USB 給電時は一切スリープしない

### Changed

- **TX 出力を 0 → -4 dBm** (`default_tx_power = -4`、ZMK 版と同値)。アドバタイズ時の +8 dBm ハードコードも -4 dBm に変更

### 検証状況 (2026-07-15、macOS 26 + 単三アルカリ 1 本)

実機検証済み:

- バッテリー残量が macOS の Bluetooth 一覧に表示される (新品アルカリで 100%。旧ファームでは常に 0 だったため ADC 経路が機能していることの確認になる)
- 電池駆動でアイドル 10 分 → SYSTEM_OFF 突入 (F-LED 消灯 + アドバタイズ停止で確認)
- キー押下で復帰 → LED が元の輝度で点灯 → BLE 自動再接続
- -4 dBm での pairing / 接続維持

未検証:

- エンコーダ回転での復帰 (SENSE 設定は入れてあるが未確認)
- USB 給電時にスリープしないこと
- 残量カーブの精度 (100% 側しか確認できていない。消耗した電池での実測突き合わせが必要)

注意: RMK は意図しない wakeup を避けるため、**直近 60 秒以内にキー操作がある時だけ**残量を notify する (初回接続時のみ 30 秒以内に 1 回報告)。放置中は残量表示が更新されない。

## 2026-07-14 (BLE 5 プロファイル化 + Vial ラベル + レイヤー5 + variant 整理)

### Changed

- **bootloader variant を dotmatrix40W 単一構成へ整理**。実機ブートローダが nice!60 名義から dotmatrix40W 名義へリブランドされたため:
  - 生成 UF2 は `dotmatrix40w-rmk-firmware.uf2` のみ (app start `0x00001000`、メモリ配置は旧 nice60-nosd と同一)
  - `-nice60-nosd` / `-raytac-s140` サフィックス付き UF2 と `uf2-nice60` / `uf2-raytac-s140` タスクを廃止
  - `memory-raytac-s140.x` を削除 (必要時は git 履歴から復元)
- **レイヤー数を 4 → 5 へ拡張** (`keyboard.toml` の `layers = 5`、第5レイヤー `user2` は全キー透過で追加)。実機未検証

- **BLE プロファイル数を 3 → 5 へ拡張** (`keyboard.toml` に `[rmk] ble_profiles_num = 5` を追加)。これに伴い User キーの機能割り当てが変更:
  - User0〜4 = BLE プロファイル 1〜5 切替
  - User5 = 次のプロファイル / User6 = 前のプロファイル
  - User7 = 現在プロファイルの bond クリア
  - **User8 = USB/BLE 切替** (旧 User6。Vial 上で割り当て直しが必要)
- **Vial に customKeycodes ラベルを追加** (`vial.json`)。User キーが `BT1`〜`BT5` / `BT+` / `BT-` / `BTCLR` / `OUT` として表示される
- artifacts/ と artifacts/wipe-once/ を再生成

### Fixed

- rustc 1.97 で vendored rmk がビルド不能だった問題 (`pin!(futs.as_mut_slice())` が `Pin<&mut &mut [F]>` を返すようになった) を修正。`vendor/rmk-0.8.2/src/matrix.rs` / `direct_pin.rs` の 4 箇所を `Pin::new_unchecked` による手動 pin へ変更

### 未検証 (実機確認待ち)

- 5 プロファイルでの切替動作 (BT1〜BT5 / BT+ / BT-)
- BTCLR (bond クリア) の動作
- User8 での USB/BLE 切替 (旧 User6 検証済み構成からのズレ)
- Vial (desktop / web) での customKeycodes ラベル表示

## 2026-07-14 (BLE core 完成)

### Highlights

- **BLE の基本機能一式が実機で動作**: pairing (macOS 検証、JustWorks + LESC)、通常入力、再起動後の bond 復元と自動再接続、電池 (単三 1 本) 駆動での入力・エンコーダ、`User6` キーでの USB/BLE 切替とその永続化
- USB / BLE のデュアルモード運用が可能に (BLE 優先モード時は USB 給電のままアドバタイズ)

### Fixed (4 件の根本修正)

1. **RAM 64KB 制限によるスタック枯渇** — pairing 中の P-256 計算 + SDC 割り込みでフリーズしていた。`memory.x` / `memory-raytac-s140.x` の RAM を 128KB (SP=0x20020000) へ拡張
2. **trouble-host 0.5.1 の MITM フラグ矛盾** — NoInputNoOutput なのに Pairing Response で MITM を要求していた。`vendor/trouble-host-0.5.1` を新設し upstream e791d60d 相当を適用
3. **nrf-mpsl flash ドライバの割り込み再入** — NVIC 無効化後の DSB/ISB 欠落で BLE 動作中の flash 操作が破壊され得た。`vendor/nrf-mpsl` を新設し upstream f958715b 相当を適用
4. **ConnectionType 読み出しバッファ不足 (16B)** — bond 保存後の再起動で BufferTooSmall により読み出しが失敗し、必ず USB 優先へフォールバックしていた。128B へ拡大

### Changed

- LFCLK を内部 RC → 外部 XTAL (XL1/XL2 実装) へ変更、DCDC REG0 を無効化 (VDDH=VDD 直結のため) — `[chip.nrf52840]` セクションを keyboard.toml に追加
- P0.03 (外部電源レール enable) を起動時から HIGH に保持
- artifacts/ と artifacts/wipe-once/ を本修正込みで再生成

### 診断インフラ (debug/usb-log ブランチ)

- rmk `usb_log` feature による USB CDC ログ、接続時の bond 状態ダンプ、起動 12 秒後の storage 物理 hex ダンプを整備。BLE 問題の再調査時はこのブランチを使う

## v1.2.0 - 2026-05-07

### Highlights

- 4 レイヤー構成 (Layer 0=base, 1=fn, 2=media, 3=user1) に拡張
- USB 接続で Vial の **複数キー連続 remap** / **encoder CW/CCW remap** / **`.vil` レイアウトファイル import** が安定動作
- keymap / encoder / macros / combos / tap dance / backlight の永続化が動作
- QMK Settings (combo timeout 等) はセッション中のみ反映 (再起動でリセット) — トレードオフ詳細は README の Persistence Trade-off 参照
- `build.rs` に bootloader overlap ガードを追加、`num_sectors > 4` でビルド失敗

### Released artifacts

- `artifacts/dotmatrix40w-rmk-firmware.uf2` (= nice60-nosd 版)
- `artifacts/dotmatrix40w-rmk-firmware-nice60-nosd.uf2`
- `artifacts/dotmatrix40w-rmk-firmware-raytac-s140.uf2`
- `artifacts/wipe-once/` 配下に初回書込み用 `clear_storage = true` 版 (storage レイアウトが旧版と異なる場合に使用)

## 2026-05-07 (incident: bootloader 上書き対策)

### Fixed (regression)

- `keyboard.toml`: `[storage] num_sectors` を一時的に 8 へ拡張した変更を **4 に revert**。num_sectors=8 では storage 末端 (`0x000F8000`) が nice!60 / Adafruit-S140 bootloader 領域 (`0x000F4000`〜) を侵食し、`clear_storage = true` 起動時に bootloader が消去され double-tap-reset DFU が機能停止する障害が発生
- `build.rs`: storage 範囲が bootloader (`0x000F4000`+) と重なるとビルドを panic で停止する `check_storage_bounds` を追加。今後同種の事故を防止

## 2026-05-06 (layer 拡張)

### Changed

- `keyboard.toml`: `[layout] layers` を 3 → **4** に拡張 (一旦 5 で実装したが、5 layer + Vial remap で持続的なクラッシュが再現したため 4 にロールバック)
- `keyboard.toml`: Layer 3 (`user1`) を追加。全キー・エンコーダとも `Transparent` のプレースホルダーで、Vial 上で自由に割当可能

### Fixed

- `keyboard.toml`: storage 容量を 8 KiB (2 sector) から **16 KiB (4 sector)** に拡張
- `vendor/rmk-0.8.2/src/host/via/mod.rs` および `vial.rs`: 全ての `FLASH_CHANNEL.send().await` を `try_send()` に変更
- **`vendor/rmk-0.8.2/src/host/via/vial.rs`: `SetBehaviorSetting` の 9 ケースから flash 書込みを削除**。Vial の `.vil` import 時、QMK 設定 9 個の連続書込みで `update_storage_field!` の fetch+modify+store サイクル (1 回ごとに storage 全体を scan) が executor を長時間占有 → import 後の Vial 問い合わせがタイムアウト → ファーム lockup となる回帰を根本修正。**トレードオフ**: combo timeout / morse timeout / one-shot timeout / tap interval / permissive hold 等の QMK 設定はセッション中のみ反映され、再起動時に keyboard.toml の `[behavior]` 既定値にリセットされます (キーマップとエンコーダー設定は従来どおり永続化)
- **`vendor/rmk-0.8.2/src/host/via/mod.rs`: `DynamicKeymapMacroSetBuffer` で 28 byte チャンクごとに 256 byte マクロバッファ全体を flash 書込みしていた挙動を修正**。最終チャンク (offset+size >= MACRO_SPACE_SIZE もしくは size < 28) でのみ flash に書込むように変更
- **`vendor/rmk-0.8.2/src/storage/mod.rs`: storage 初期化時にデフォルト keymap/encoder を flash に書き込まないよう変更**。デフォルト値は `get_default_keymap()` から取得できるため flash に保存する必要がなく、ユーザーが Vial で変更したエントリだけ flash に書込めば十分
- `vendor/rmk-0.8.2/src/storage/mod.rs`: storage タスクの各メッセージ処理後に 5ms の `embassy_time::Timer` yield を挿入。NVMC ドライバがブロッキング動作でも executor が他タスクに切り替わるよう保証
- storage 初期化ロジックの変更により既存 storage に残っている古い entry を消すため、初回書込み用 `clear_storage = true` UF2 を `artifacts/wipe-once/` に同梱

## 2026-05-06

### Added

- フィラメント LED (P1.09) の PWM バックライト調光機能を実装
- `vendor/rmk-0.8.2/src/backlight.rs`: チャンネルベースの非同期バックライトタスク (7段階調光)
- `vendor/rmk-0.8.2/src/channel.rs`: `BacklightCommand` enum と `BACKLIGHT_CHANNEL` を追加
- `vendor/rmk-0.8.2/src/keyboard.rs`: `is_backlight()` キーコード処理分岐を追加
- `vendor/rmk-0.8.2/src/host/via/keycode_convert.rs`: Vial ↔ RMK バックライトキーコード変換 (0x7800-0x7806)
- `src/main.rs`: `#[Overwritten(entry)]` で PWM0 初期化 + backlight_task 並行実行
- `keyboard.toml`: Layer 2 とエンコーダに `BacklightDown` / `BacklightUp` を割当
- 輝度設定の flash 永続化 (Phase 2): `BacklightState` を RMK storage 機構に統合
- Via ハンドラに QMK backlight プロトコル対応コード (内部実装済み、UI 未公開)
- `build.rs`: vial.json 圧縮を XZ (CRC32) 形式に変更

### Verified

- USB 接続でフィラメント LED の段階調光 (BL+/BL-) が動作
- BL Toggle で設定済み輝度を保持した ON/OFF 切替が動作
- BL- で輝度 0 (完全消灯) に到達可能
- Vial からバックライトキー (BL+/BL-/BL Toggle) を割当・使用可能
- Vial 接続時にエラーなし
- 輝度設定の電源再投入後復元 (flash 永続化) が動作

### Notes

- nRF52840 PWM falling polarity のため duty 反転 (`max_duty - duty`) で制御
- Vial Lighting タブ連携は Vial 0.7.5 の古い LZMA/プロトコル実装との互換性問題により無効化 (`"lighting": "none"`)
- Via ハンドラ側の backlight 対応コードは残置。Vial バージョンアップ時に `vial.json` の `"lighting"` を `"qmk_backlight"` に変更するだけで有効化可能

## 2026-05-05

### Added

- dotmatrix40W 向けの local patched `rmk-0.8.2` と `rmk-macro-0.7.1` を `vendor/` に追加
- `Cargo.toml` に `[patch.crates-io]` を追加し、local patch を固定
- USB matrix scan 根本原因の説明を `README.md`, `docs/issues.md`, `docs/verification.md` に追加
- 次担当向けの `docs/handoff.md` を追加

### Fixed

- dotmatrix40W の matrix scan 極性を `COL pull-up + active-low` に修正
- normal matrix input 初期化を `Pull::Up` に修正
- normal matrix output idle level を `High` に修正
- pressed 判定を `input.is_low()` に修正
- async matrix wait を `wait_for_low()` に修正
- `USB/Vial は認識するがキー入力が一切出ない` 問題を解消

### Verified

- `cargo build --release`
- `cargo make uf2 --release`
- `NICE60` bootloader への UF2 コピー
- 自動 eject / reboot
- USB 接続での Vial 認識
- USB 接続でのキー入力

### Notes

- BLE 側の通常入力、Vial live remap、再起動後保持は未確認
- `raytac-s140` variant は matrix polarity patch 後の実機再確認が未実施

## 2026-05-04

### Added

- `dotmatrix40W RMK` への user-visible device name 統一
- `Makefile.toml` ベースの UF2 build pipeline
- `nice60-nosd` / `raytac-s140` の 2 variant UF2 生成
- `build.rs` による `vial.json` 圧縮埋め込み
- `keyboard.toml`, `vial.json`, `docs/` 一式

### Fixed

- NICE60 bootloader 互換の UF2 形式
- UF2 family ID, payload alignment, initial stack pointer の調整
- `NICE60` mass-storage に受理されない問題を解消

### Verified

- `cargo make uf2 --release`
- `NICE60` bootloader での UF2 受理
- 自動 eject / reboot
- USB 接続での Vial 認識

## 2026-05-03

### Added

- RMK + nRF52840 + BLE + Vial ベースの dotmatrix40W 初期プロジェクト
- 4x12 matrix 設定
- rotary encoder 設定
- bootloader 別 linker memory map
- 基本ドキュメント群
