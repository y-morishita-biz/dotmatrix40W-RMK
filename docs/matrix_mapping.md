# dotmatrix40 Wireless Matrix Mapping

回路図と PCB 図を突き合わせた結果、可視キーは 47 個、電子マトリクスは 48 セルです。  
`ROW3/COL6` に対応する物理キーは存在せず、レイアウトから除外しています。

## Notes

- `SW305` は中央ロータリーエンコーダーと同じ位置に重なるキースイッチ用パッドです。エンコーダーとは排他で、エンコーダーを実装した標準構成では未使用 (`R3C5` は入力されない)、エンコーダーを外してスイッチソケットを実装した場合のみ通常キーとして機能します
- `SW306` は欠番です
- 物理 row/col は 0-based で記載しています

| KLE row | KLE col | Legend | SW | Matrix | Initial key |
| --- | --- | --- | --- | --- | --- |
| 0 | 0 | Esc/Tab | SW000 | R0 C0 | Minus |
| 0 | 1 | 1/Q | SW001 | R0 C1 | Q |
| 0 | 2 | 2/W | SW002 | R0 C2 | W |
| 0 | 3 | 3/E | SW003 | R0 C3 | E |
| 0 | 4 | 4/R | SW004 | R0 C4 | R |
| 0 | 5 | 5/T | SW005 | R0 C5 | T |
| 0 | 6 | 6/Y | SW006 | R0 C6 | Y |
| 0 | 7 | 7/U | SW007 | R0 C7 | U |
| 0 | 8 | 8/I | SW008 | R0 C8 | I |
| 0 | 9 | 9/O | SW009 | R0 C9 | O |
| 0 | 10 | 0/P | SW010 | R0 C10 | P |
| 0 | 11 | Backspace | SW011 | R0 C11 | Backspace |
| 1 | 0 | Ctrl | SW100 | R1 C0 | MT(Tab, LCtrl, dual) |
| 1 | 1 | A | SW101 | R1 C1 | A |
| 1 | 2 | S | SW102 | R1 C2 | S |
| 1 | 3 | D | SW103 | R1 C3 | D |
| 1 | 4 | F | SW104 | R1 C4 | F |
| 1 | 5 | G | SW105 | R1 C5 | G |
| 1 | 6 | H | SW106 | R1 C6 | H |
| 1 | 7 | J | SW107 | R1 C7 | J |
| 1 | 8 | K | SW108 | R1 C8 | K |
| 1 | 9 | L | SW109 | R1 C9 | L |
| 1 | 10 | [/{/; | SW110 | R1 C10 | Semicolon |
| 1 | 11 | ]/}/: | SW111 | R1 C11 | Quote |
| 2 | 0 | Shift | SW200 | R2 C0 | LShift |
| 2 | 1 | Z | SW201 | R2 C1 | Z |
| 2 | 2 | X | SW202 | R2 C2 | X |
| 2 | 3 | C | SW203 | R2 C3 | C |
| 2 | 4 | V | SW204 | R2 C4 | V |
| 2 | 5 | B | SW205 | R2 C5 | B |
| 2 | 6 | N | SW206 | R2 C6 | N |
| 2 | 7 | M | SW207 | R2 C7 | M |
| 2 | 8 | ,/< | SW208 | R2 C8 | Comma |
| 2 | 9 | ./> | SW209 | R2 C9 | Dot |
| 2 | 10 | /? | SW210 | R2 C10 | Up |
| 2 | 11 | _ | SW211 | R2 C11 | Slash |
| 3 | 0 | Fn1 | SW300 | R3 C0 | MO(1) |
| 3 | 1 | Option | SW301 | R3 C1 | LAlt |
| 3 | 2 | Cmd | SW302 | R3 C2 | LGui |
| 3 | 3 | 英数 | SW303 | R3 C3 | Language2 |
| 3 | 4 | Space 1.5U | SW304 | R3 C4 | Space |
| 3 | 5 | エンコーダー位置 (スイッチ実装時のみ有効) | SW305 | R3 C5 | No |
| 3 | 6 | not populated | SW306 | R3 C6 | not in layout |
| 3 | 7 | Enter 1.5U | SW307 | R3 C7 | Enter |
| 3 | 8 | かな | SW308 | R3 C8 | LT(2, Language1, dual) |
| 3 | 9 | =/- | SW309 | R3 C9 | Left |
| 3 | 10 | ~/^ | SW310 | R3 C10 | Down |
| 3 | 11 | Fn2 | SW311 | R3 C11 | Right |

## Matrix Direction

dotmatrix40 Wireless firmware では `row2col = true` として扱います。

- ROW: 出力
- COL: pull-up 入力
- scan polarity: active-low
  - idle rows = High
  - selected row = Low
  - pressed state = column Low

詳細は `docs/hardware_notes.md` を参照してください。
