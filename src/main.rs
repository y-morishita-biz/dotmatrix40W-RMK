#![no_std]
#![no_main]

use rmk::macros::rmk_keyboard;

/// 最後のキー操作からこの時間が経過し、かつ USB 給電が無ければ deep sleep に入る。
/// RMK 版独自の仕様として 10 分 (ZMK 版は既定の 15 分)。
const IDLE_SLEEP_SECS: u32 = 10 * 60;

/// dotmatrix40W を nRF52840 の SYSTEM_OFF (深いスリープ) へ落とす。
///
/// 復帰は GPIO SENSE 経由のリセットで、bond は flash から復元されるため
/// そのまま自動再接続する (ZMK の deep sleep と同じ挙動)。
///
/// 事前に:
/// - F-LED (P1.09) を消灯する。SYSTEM_OFF 中も GPIO の出力状態は保持されるので、
///   PWM を止めるだけではフィラメント LED が点いたままになり電池を消費する。
///   ZMK は dts の `pwm0_sleep` (`low-power-enable`) で同じ処理をしている。
/// - 電池監視回路 (BAT_MONITOR_EN = P0.03) を OFF にする。HIGH のままだと R113 (10k) と
///   R109 (10k) に電流が流れ続け、SYSTEM_OFF 中も電池側で約 1.2 mA (計算値) を消費する。
/// - wake 用に matrix を駐機させる:
///   ROW P0.04-07 を LOW 出力、COL 11 本 (P0) + P1.00、エンコーダ A (P0.08) /
///   B (P1.08) を pull-up 入力 + SENSE_LOW。これでどのキーを押しても、
///   またエンコーダを回しても LOW が検出されて復帰する。
fn enter_deep_sleep() -> ! {
    use embassy_nrf::pac::{self, gpio::vals};

    // F-LED 消灯: PWM0 を止めてから GPIO で LOW 駆動する
    pac::PWM0.enable().write(|w| w.set_enable(false));
    pac::P1.outclr().write(|w| w.set_pin(9, true));
    pac::P1.pin_cnf(9).write(|w| {
        w.set_dir(vals::Dir::OUTPUT);
        w.set_input(vals::Input::DISCONNECT);
        w.set_pull(vals::Pull::DISABLED);
        w.set_sense(vals::Sense::DISABLED);
    });

    // 電池監視回路 OFF: Output として設定済みの P0.03 を LOW にする。
    // 復帰はリセット経由なので、起動時に entry() が再び HIGH にする。
    pac::P0.outclr().write(|w| w.set_pin(3, true));

    // ROW: LOW 出力で駐機
    for pin in [4usize, 5, 6, 7] {
        pac::P0.outclr().write(|w| w.set_pin(pin as _, true));
        pac::P0.pin_cnf(pin).write(|w| {
            w.set_dir(vals::Dir::OUTPUT);
            w.set_input(vals::Input::DISCONNECT);
            w.set_pull(vals::Pull::DISABLED);
            w.set_sense(vals::Sense::DISABLED);
        });
    }

    // COL (P0 側 11 本) + エンコーダ A (P0.08): pull-up 入力 + SENSE_LOW
    for pin in [25usize, 24, 22, 23, 20, 21, 19, 17, 16, 13, 14, 8] {
        pac::P0.pin_cnf(pin).write(|w| {
            w.set_dir(vals::Dir::INPUT);
            w.set_input(vals::Input::CONNECT);
            w.set_pull(vals::Pull::PULLUP);
            w.set_sense(vals::Sense::LOW);
        });
    }

    // COL P1.00 + エンコーダ B (P1.08)
    for pin in [0usize, 8] {
        pac::P1.pin_cnf(pin).write(|w| {
            w.set_dir(vals::Dir::INPUT);
            w.set_input(vals::Input::CONNECT);
            w.set_pull(vals::Pull::PULLUP);
            w.set_sense(vals::Sense::LOW);
        });
    }

    embassy_nrf::power::set_system_off();

    // SYSTEM_OFF に入れなかった場合 (デバッガ接続時など) のフォールバック
    loop {
        core::hint::spin_loop();
    }
}

/// USB 給電 (VBUS) の有無
fn usb_powered() -> bool {
    embassy_nrf::pac::POWER.usbregstatus().read().vbusdetect()
}

#[rmk_keyboard]
mod keyboard {
    #[Overwritten(entry)]
    async fn entry() {
        use rmk::input_device::Runnable;

        // dotmatrix40W: P0.03 は電池監視回路の enable ピン (回路図の BAT_MONITOR_EN)。
        // HIGH の間だけ P0.02 にセル電圧が出る。ZMK の dts では `extra_power` という
        // 名前だが、回路図上で P0.03 につながるのは電池監視回路だけ。
        // 残量を測るため動作中は HIGH に保ち、deep sleep に入るときに LOW にする。
        // バインドは関数末尾の永続 join().await 完了まで生存させて HIGH を維持する。
        let _power_en = embassy_nrf::gpio::Output::new(
            p.P0_03,
            embassy_nrf::gpio::Level::High,
            embassy_nrf::gpio::OutputDrive::Standard,
        );

        // バッテリー残量測定: keyboard.toml の battery_adc_pin = "P0_02" により
        // rmk-macro が `adc_device` (SAADC, 30 秒ポーリング) と
        // `battery_processor` (分圧 503/1503) を生成済み。
        // entry を上書きしていても初期化コードは事前に走るため、
        // ここでは下の join への配線だけ行う。
        // 単三アルカリ 1 本 (550〜1350mV) の残量カーブは vendored rmk の
        // input_device/battery.rs でパッチ済み。

        let mut bl_pwm = embassy_nrf::pwm::SimplePwm::new_1ch(p.PWM0, p.P1_09);
        bl_pwm.set_max_duty(1000);
        let max_duty = bl_pwm.max_duty();

        // Read backlight state from flash
        let (bl_brightness, bl_enabled) = match storage.read_backlight_config().await {
            Some(state) => (state.brightness, state.enabled),
            None => (
                ::rmk::backlight::DEFAULT_BRIGHTNESS,
                false,
            ),
        };

        // アイドル監視: 電池駆動で 15 分間キー操作が無ければ deep sleep。
        // USB 給電中は何もしない (Vial 作業や充電中に寝られると困るため)。
        let idle_sleep_task = async {
            use ::rmk::keyboard::LAST_KEY_TIME_SECS;
            use core::sync::atomic::Ordering;
            loop {
                embassy_time::Timer::after_secs(30).await;
                if crate::usb_powered() {
                    continue;
                }
                let now = embassy_time::Instant::now().as_secs() as u32;
                let last = LAST_KEY_TIME_SECS.load(Ordering::Relaxed);
                if now.saturating_sub(last) >= crate::IDLE_SLEEP_SECS {
                    crate::enter_deep_sleep();
                }
            }
        };

        ::rmk::embassy_futures::join::join(
            ::rmk::embassy_futures::join::join(
                ::rmk::embassy_futures::join::join(
                    ::rmk::run_devices!(
                        (adc_device, encoder_0, matrix) => ::rmk::channel::EVENT_CHANNEL,
                    ),
                    keyboard.run(),
                ),
                ::rmk::run_rmk(&keymap, driver, &stack, &mut storage, rmk_config),
            ),
            ::rmk::embassy_futures::join::join(
                ::rmk::embassy_futures::join::join(
                    ::rmk::backlight::backlight_task(max_duty, |duty| {
                        bl_pwm.set_duty(0, max_duty - duty);
                    }, bl_brightness, bl_enabled),
                    ::rmk::run_processor_chain!(
                        ::rmk::channel::EVENT_CHANNEL => [battery_processor],
                    ),
                ),
                idle_sleep_task,
            ),
        )
        .await;
    }
}
