# Keymap Porting Notes

初期キーマップは、40% キーボードで一般的な「左右のレイヤーキー + 数字と記号の横一列」の構成です。英字、修飾キー、矢印の位置は製品のキーキャップの刻印に合わせています。スクリーンショットなどの一部のキーは macOS 向けです。

## Current Mapping Policy

- Layer 0 (`base`): QWERTY、右下に矢印キー、`英数` / `かな`。`Tab` は長押しで `Ctrl`、`かな` は長押しで Layer 2
- Layer 1 (`fn`、`Fn` を押している間): 最上段に `Esc 1〜0 Delete`、F1-F12、`- = [ ] \` などの記号、矢印の位置に `Home` / `PageUp` / `PageDown` / `End`
- Layer 2 (`symbol`、`かな` を押している間): 最上段に Shift + 数字の記号、音量、再生、画面の明るさ、macOS のスクリーンショット / 画面ロック / 絵文字 / 操作スペースの切替
- Layer 3 (`system`、`Fn` と `かな` を両方押している間): `User0`〜`User2` = BLE プロファイル 1〜3、`User7` = bond 消去、`User8` = USB/BLE 切替
- Layer 4 (`user`): 全キー `Transparent` の空きレイヤー。使う場合は空きキーへ `MO(4)` / `TG(4)` を割り当てる
- 長押しの判定: 250 ms。その前でも、押している間に別のキーを押して離すと長押しになる (`[behavior.morse.profiles]` の `dual`)。Vial でこの 2 キーを割り当て直すと既定の判定 (250 ms の経過のみ) に戻る
- エンコーダー: base = 縦スクロール、fn = 横スクロール、symbol = バックライト輝度
- `SW305` (`R3C5`) は標準構成では入力されないため、Layer 0-3 では `No`

flash に保存されるのは Vial で変更したキーだけです。初期キーマップを変えると、使用中の個体でも未変更のキーは新しい初期値に変わります。

## JIS And IME Keys

| User-facing label | Current RMK key | Status | Notes |
| --- | --- | --- | --- |
| 英数 | `Language2` | provisional | RMK 自体は HID language key を提供。macOS 日本語 IME での期待挙動は host 依存。 |
| かな | `Language1` | provisional | 同上。一般的な macOS 日本語 IME との相性を見て再確認が必要。 |
| ひらがな/カタカナ | `International2`, `Language3`, `Language4` | available | 物理 legend と OS 挙動の一致は別途実機確認が必要。 |
| 変換 | `International4` | available | 初期キーマップでは未使用。 |
| 無変換 | `International5` | available | 初期キーマップでは未使用。Windows で使う場合の候補。 |
| 全角/半角 | `Language5` | available | 必要なら Layer 2 候補。 |

## QMK/Remap To RMK Examples

| Intent | RMK key/action | Status |
| --- | --- | --- |
| `MO(1)` | `MO(1)` | supported |
| `LT(2, KC_RIGHT)` | `LT(2, Right)` | supported |
| `KC_MPLY` | `MediaPlayPause` | supported |
| `KC_VOLU` / `KC_VOLD` | `AudioVolUp` / `AudioVolDown` | supported |
| `Ctrl + Arrow` | `WM(Arrow, LCtrl)` | supported |
| `LGUI`, `LALT`, `LCTL`, `LSFT` | same names in RMK | supported |

## TODO And Unsupported Items

| Item | Status | Reason / next step |
| --- | --- | --- |
| UG Bright + / UG Bright - | TODO | RMK 側で QMK underglow 同名 keycode をそのまま持たない。 |
| UG Hue + / UG Hue - | TODO | 同上。 |
| RGB mode / animation 系 | TODO | 本ハードでは F-LED 単独回路のみ確認済み。 underglow 実装は未着手。 |
| Host ごとの 英数/かな 挙動差 | TODO | macOS / Windows / Linux で別途実機確認が必要。 |
