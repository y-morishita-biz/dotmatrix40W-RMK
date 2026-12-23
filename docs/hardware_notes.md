# Hardware Notes

## MCU

- Module: `MDBT50Q-1MV2`
- MCU: Nordic `nRF52840`
- Wireless: BLE
- USB: Type-C data lines は MCU の `D+` / `D-` へ直結

## Matrix

ピンアサイン表と回路図の整合:

- Rows
  - `ROW0 = P0.04`
  - `ROW1 = P0.05`
  - `ROW2 = P0.06`
  - `ROW3 = P0.07`
- Cols
  - `COL0 = P0.25`
  - `COL1 = P0.24`
  - `COL2 = P1.00`
  - `COL3 = P0.22`
  - `COL4 = P0.23`
  - `COL5 = P0.20`
  - `COL6 = P0.21`
  - `COL7 = P0.19`
  - `COL8 = P0.17`
  - `COL9 = P0.16`
  - `COL10 = P0.13`
  - `COL11 = P0.14`

方向:

- pin sheet 上で ROW は `D OUT`
- COL は `D IN with PU`
- firmware では `row2col` として扱う
- scan 極性は `active-low`
  - non-selected row lines: High
  - selected row line: Low
  - column inputs: internal pull-up
  - pressed state: column reads Low

補足:

- 以前は upstream RMK の既定 `pull-down + active-high` を前提にしていたため、USB/Vial は認識してもキー入力が発生しませんでした
- 現在の repo では local patched `rmk` / `rmk-macro` で dotmatrix40 Wireless の極性に合わせています

## Rotary Encoder

- `RE1A = P0.08`
- `RE1B = P1.08`
- 実装部品: `EC12E2440301`
- 押下入力はありません (エンコーダの押下は matrix に配線されていません)
- `SW305 = ROW3/COL5` はエンコーダと同じ位置に重なる**キースイッチ用パッド**で、エンコーダとは排他の実装選択肢です
  - エンコーダ実装時: `SW305` にスイッチが載らないため `R3C5` は入力されません
  - エンコーダを外してスイッチソケットを実装した場合: `R3C5` は通常キーとして機能します

## F-LED (フィラメント LED バックライト)

- 信号名: `F-LED`
- ピン: `P1.09`
- 回路: N-MOSFET 経由でフィラメント LED をスイッチ
- 実装状態: PWM 調光制御済み
- PWM: `embassy_nrf::pwm::SimplePwm` (PWM0, 1ch)
- 制御方式:
  - `max_duty = 1000`
  - nRF52840 falling polarity のため `set_duty(0, max_duty - duty)` で反転制御
  - 7段階調光 (brightness 0-7, 初期値 4)
  - BL Toggle: 輝度を保持した ON/OFF 切替
  - BL+/BL-: 段階的に輝度変更
  - BL- で brightness 0 到達時は自動 OFF
- キーコード: `BacklightToggle` / `BacklightUp` / `BacklightDown`
- Vial: バックライトキーの割当・変更に対応 (0x7800-0x7806)
- 未実装:
  - Vial lighting タブ UI 連携 (Vial 0.7.5 互換性問題で無効化中、Via ハンドラ側は実装済み)

## Battery Monitor

- `BAT_MONITOR_EN = P0.03`
- `BAT_MONITOR_AIN = P0.02`
- **実測 (2026-07-29): P0.02 には分圧されていないセル電圧がそのまま来ている**
  - 電圧計モードのファーム (残量% を電圧表示に差し替えたもの) で ADC ピン電圧
    1.30V、同時にテスターで測ったセル電圧 1.32V と一致
  - ZMK の dts には `output-ohms = 503000` / `full-ohms = 1503000` と書かれて
    いるが、この値を適用すると 1.30V * 1503/503 = 3.88V と誤解釈し、
    **電池が尽きるまで残量 100% のまま**になる
  - よって `keyboard.toml` の `adc_divider_measured` / `adc_divider_total` は
    **どちらも 1** (分圧なし) が正しい
  - 副次的な利点: 分圧しないぶん ADC 分解能が約 3 倍 (1.0〜1.35V の範囲に
    約 400 カウント) 得られる
- 回路図 (2026-02-07 版) では分圧の下側 `R114` が未実装なので、分圧されないのは設計どおり
- `BAT_MONITOR_EN` が HIGH の間は、次の電流が流れ続ける (回路図からの計算値)
  - `R113` (10k): 3.3 V / 10k = 0.33 mA。昇圧前の電池側では 1 mA 前後
  - `R109` (10k): セル電圧 / 10k = 約 0.13 mA
  - このため deep sleep 中は LOW にする (`src/main.rs` の `enter_deep_sleep`)
- RMK の単純な `battery_adc_pin = "vddh"` では一致しない
- 初期状態: firmware 未実装

必要な次段作業:

1. `BAT_MONITOR_EN` を必要時だけ High
2. settle time 後に `BAT_MONITOR_AIN` を SAADC で読む
3. 分圧比を実測または回路値から確定する

## Indicator LED

- 回路図上に `B_LED` として独立回路あり
- nRF 直結ピンが抽出資料から確定しきれていない
- 初期状態: 未実装

## Reset / Boot / Debug

- `RESET_N = P0.18 / nRESET`
- `BOOT_N = P0.15`
- `SWDIO = P0.09`
- `SWCLK = P0.10`

PCB Build Guide でも以下のテスト/書き込み位置が確認できます。

- `RESET`
- `DEBUG`
- `SWDIO`
- `SWCLK`
- `3.3V`
- `GND`
- `LINK`

## USB Type-C

- `USB_DP`, `USB_DM` は MCU へ
- CC resistors と ESD 保護あり
- 電源側は eFuse と 3.3V LDO を介する構成

## Power

- Battery
  - 単三 1 本系の boost 3.5V
  - **実動作下限の実測 (2026-09-13): セル開放電圧 0.55V まで動作継続**
    - BLE が切れるまで使い切った単三アルカリをテスターで測った値
    - 昇圧 IC は `MCP1640T-I/CHY` (回路図 U101)。データシートの動作下限は起動後
      0.35 V (typ)、起動に必要な電圧は 0.65 V (typ) で、実測と矛盾しない
    - ADC は負荷中の電圧を読むため、停止時点の ADC 値は 0.55V 相当より
      さらに低い (消耗したセルの内部抵抗 + 昇圧の入力電流による電圧降下)
    - 残量カーブ下端はこの実測値に合わせてある
      (`vendor/rmk-0.8.2/src/input_device/battery.rs`)
- USB
  - 5V input
- Auto power select
  - battery / USB の自動切替
- LDO
  - `VSYS_3.3V` 生成

## Known Layout Facts

- visible key count: 47
- electrical matrix: 48 cells
- `SW306` 欠番
- `SW305` はエンコーダ位置のキースイッチパッド (エンコーダ実装時は未使用)
