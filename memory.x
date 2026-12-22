MEMORY
{
  /* nRF52840 with nice!60 no-SD UF2 bootloader present */
  FLASH : ORIGIN = 0x00001000, LENGTH = 0x000EF000
  /* RAM を 64KB → 128KB へ拡張 (initial SP = 0x2001FFF8)。
     usb_log ビルドで静的領域が ~44KB に達し、BLE 初期化中の
     スタック需要 (SDC 高優先割り込みもメインスタックを共有) と
     衝突して起動クラッシュしたため。0x20040000 ちょうどの SP のみが
     nice!60 bootloader の validity check で問題になるため
     0x2001FFF8 は安全圏。 */
  RAM   : ORIGIN = 0x20000008, LENGTH = 0x0001FFF8

  /* SWD-only / no bootloader baseline */
  /* FLASH : ORIGIN = 0x00000000, LENGTH = 0x00100000 */
  /* RAM   : ORIGIN = 0x20000000, LENGTH = 0x00040000 */
}
