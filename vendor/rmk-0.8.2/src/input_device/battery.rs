use core::cell::RefCell;

use embassy_sync::signal::Signal;
use embedded_hal::digital::InputPin;
#[cfg(all(feature = "_ble", feature = "controller"))]
use {crate::channel::send_controller_event, crate::event::ControllerEvent};

use super::{InputDevice, InputProcessor};
use crate::KeyMap;
#[cfg(feature = "controller")]
use crate::channel::{CONTROLLER_CHANNEL, ControllerPub};
use crate::event::Event;
use crate::input_device::ProcessResult;

pub(crate) static BATTERY_UPDATE: Signal<crate::RawMutex, BatteryState> = Signal::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum BatteryState {
    // The battery state is not available
    NotAvailable,
    // The value range is 0~100
    Normal(u8),
    // Charging
    Charging,
    // Charging completed, ideally the battery level after charging completed is 100
    Charged,
}

pub struct ChargingStateReader<I: InputPin> {
    // Charging state pin or standby pin
    state_input: I,
    // True: low represents charging, False: high represents charging
    low_active: bool,
    // True: charging, False: not charging
    current_charging_state: bool,
    // First read done
    first_read: bool,
}

impl<I: InputPin> ChargingStateReader<I> {
    pub fn new(state_input: I, low_active: bool) -> Self {
        Self {
            state_input,
            low_active,
            current_charging_state: false,
            first_read: false,
        }
    }
}

impl<I: InputPin> InputDevice for ChargingStateReader<I> {
    async fn read_event(&mut self) -> Event {
        // For the first read, don't check whether the charging state is changed
        if !self.first_read {
            // Wait 2s before reading the first value
            embassy_time::Timer::after_secs(2).await;
            let charging_state = self.state_input.is_low().unwrap_or(false);
            self.current_charging_state = charging_state;
            self.first_read = true;
            return Event::ChargingState(charging_state);
        }

        loop {
            // Detect charging state
            let charging_state = self.state_input.is_low().unwrap_or(false);

            // Only send event when charging state changes
            if charging_state != self.current_charging_state {
                self.current_charging_state = charging_state;
                return Event::ChargingState(charging_state);
            }

            // Check charging state every 5 seconds
            embassy_time::Timer::after_secs(5).await;
        }
    }
}

pub struct BatteryProcessor<'a, const ROW: usize, const COL: usize, const NUM_LAYER: usize, const NUM_ENCODER: usize> {
    keymap: &'a RefCell<KeyMap<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>>,
    adc_divider_measured: u32,
    adc_divider_total: u32,
    /// dotmatrix40W vendor patch: ADC 値の指数移動平均を保持する
    /// アキュムレータ (実値の `1 << EMA_SHIFT` 倍スケール)。
    /// 単三 1 本 + 昇圧回路では、打鍵 / BLE 送信 / バックライトの
    /// 電流パルスでセル電圧が瞬間的に数十 mV 沈む。瞬時値をそのまま
    /// 残量にすると表示が 84〜97% のように大きく振れるため平滑化する。
    adc_ema_acc: Option<u32>,
    /// Current battery state
    battery_state: BatteryState,
    /// Publisher for controller channel
    #[cfg(feature = "controller")]
    controller_pub: ControllerPub,
}

impl<'a, const ROW: usize, const COL: usize, const NUM_LAYER: usize, const NUM_ENCODER: usize>
    BatteryProcessor<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>
{
    pub fn new(
        adc_divider_measured: u32,
        adc_divider_total: u32,
        keymap: &'a RefCell<KeyMap<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>>,
    ) -> Self {
        BatteryProcessor {
            keymap,
            adc_divider_measured,
            adc_divider_total,
            adc_ema_acc: None,
            battery_state: BatteryState::NotAvailable,
            #[cfg(feature = "controller")]
            controller_pub: unwrap!(CONTROLLER_CHANNEL.publisher()),
        }
    }

    #[cfg(feature = "_ble")]
    fn get_battery_percent(&self, val: u16) -> u8 {
        // dotmatrix40W vendor patch: 単三 (AA) 1 本駆動用の残量カーブ。
        //
        // upstream は LiPo (3.6〜4.2V) 前提のカーブ + 「ADC 値 500〜1000 は
        // vddh 測定とみなす」ヒューリスティックを持つが、本機の
        // 単三 1 本 + 分圧 503k/1503k では満充電時の ADC 値が ~514 となり
        // その誤判定レンジに入ってしまうため、丸ごと置き換える。
        //
        // nRF52840 SAADC (gain 1/6, ref 0.6V, 12bit):
        //   val = v_adc(V) * 1137.8
        //   v_adc = v_bat * measured / total
        // よって v_bat(mV) = val * total * 10000 / (measured * 11378)
        //
        // 残量カーブは 550 mV (0%) 〜 1350 mV (100%) の折れ線近似。
        // 上限 1350 mV は ZMK 版 (CONFIG_ZMK_NON_LIPO_*) と同じ。
        //
        // 実測 (2026-09-13): BLE が切れるまで使い切った単三アルカリの
        // 開放電圧が 0.55V。本機は単三 1 本を boost 回路で 3.5V に
        // 昇圧しており、昇圧 IC は 0.55V 付近まで動作を続ける。
        //
        // ここで単純な線形近似では要求を両立できない:
        //   - 下限 1000 mV (v1.3.0/v1.3.1): 0% 表示後も長時間動いてしまう
        //   - 下限  550 mV の線形         : 1.0V で 53% と表示され、
        //                                   その直後に停止してしまう
        // アルカリ電池は 1.0V までに容量をほぼ出し切り、1.0V 以下には
        // 数 % しか残っていない (電圧が急落する領域)。電圧に対して線形な
        // のは電圧であって残容量ではない。
        //
        // よってアルカリ単三の低電流放電曲線に沿った折れ線テーブルを持つ。
        // 0% を 550 mV に置くことで「0% = ほぼ停止」を維持しつつ、
        // 中間域の % が実際の残り時間に追従する。
        //
        // 注意: ADC は負荷中のセル電圧を読む。消耗したセルは内部抵抗が
        // 高く、昇圧回路の入力電流で数十〜百 mV 沈むため、ADC 値は同時刻の
        // 開放電圧より低く出る。テーブル下端を実測値と同じ 550 mV に
        // 置いているので、0% には実際の停止よりわずかに早く到達する。
        // これは交換猶予として意図的に残している。
        //
        // (セル電圧 mV, 残量 %) の折れ線。電圧の降順であること。
        // アルカリ単三の放電曲線を、1350 mV = 100% として正規化した値。
        const CURVE: [(i64, i64); 12] = [
            (1350, 100),
            (1300, 92),
            (1250, 82),
            (1200, 65),
            (1150, 49),
            (1100, 36),
            (1050, 25),
            (1000, 16),
            (950, 11),
            (900, 8),
            (800, 3),
            (550, 0),
        ];

        let val = val as i64;
        let measured = self.adc_divider_measured as i64;
        let total = self.adc_divider_total as i64;

        let v_bat_mv = val * total * 10000 / (measured * 11378);

        let last = CURVE.len() - 1;
        if v_bat_mv >= CURVE[0].0 {
            return 100_u8;
        }
        if v_bat_mv <= CURVE[last].0 {
            return 0_u8;
        }
        // 該当区間を探して線形補間する。
        for i in 0..last {
            let (v_hi, p_hi) = CURVE[i];
            let (v_lo, p_lo) = CURVE[i + 1];
            if v_bat_mv >= v_lo {
                return (p_lo + (v_bat_mv - v_lo) * (p_hi - p_lo) / (v_hi - v_lo)) as u8;
            }
        }
        0_u8
    }
}

impl<'a, const ROW: usize, const COL: usize, const NUM_LAYER: usize, const NUM_ENCODER: usize>
    InputProcessor<'a, ROW, COL, NUM_LAYER, NUM_ENCODER> for BatteryProcessor<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>
{
    async fn process(&mut self, event: Event) -> ProcessResult {
        match event {
            Event::Battery(val) => {
                trace!("Detected battery ADC value: {:?}", val);

                #[cfg(feature = "_ble")]
                {
                    if matches!(self.battery_state, BatteryState::Normal(_) | BatteryState::NotAvailable) {
                        // dotmatrix40W vendor patch: 指数移動平均 (EMA) で平滑化。
                        //   acc += val - (acc >> SHIFT);  smoothed = acc >> SHIFT
                        // SHIFT=3 (N=8) なので、ADC 周期 30 秒に対して時定数は約 4 分。
                        // 単発の落ち込みは 1/8 に減衰する一方、電池の実際の消耗
                        // (時間単位) には十分追従する。初回はその値で初期化する。
                        const EMA_SHIFT: u32 = 3;
                        let acc = match self.adc_ema_acc {
                            None => (val as u32) << EMA_SHIFT,
                            Some(prev) => prev + val as u32 - (prev >> EMA_SHIFT),
                        };
                        self.adc_ema_acc = Some(acc);
                        let smoothed = (acc >> EMA_SHIFT) as u16;
                        trace!("Battery ADC raw: {:?}, smoothed: {:?}", val, smoothed);

                        let battery_percent = self.get_battery_percent(smoothed);

                        #[cfg(feature = "controller")]
                        send_controller_event(&mut self.controller_pub, ControllerEvent::Battery(battery_percent));

                        // dotmatrix40W vendor patch: 変化の有無に関わらず毎回 signal する。
                        //
                        // upstream は「% が変化したときだけ」signal するが、受け手の
                        // BleBatteryServer は
                        //   join(BATTERY_UPDATE.wait(), select(30分timeout, 打鍵))
                        // で両方を待ち、さらに「打鍵から 60 秒以内」でなければ受け取った
                        // 更新を破棄して次の signal を待ち直す。select 側は先に完了して
                        // 時刻が確定するのに対し、% の変化は数時間に 1 回しか起きないため、
                        // 更新が届く頃にはほぼ必ず 60 秒条件を外して捨てられる。
                        // 結果、接続直後の first_report 以降ほとんど通知されない。
                        // 毎回 (= ADC 周期の 30 秒ごと) signal すれば、打鍵直後や
                        // 30 分タイムアウト直後に必ず更新が届いて条件を満たせる。
                        // notify が実際に飛ぶのは条件成立時だけなので消費電力への影響は小さい。
                        self.battery_state = BatteryState::Normal(battery_percent);
                        BATTERY_UPDATE.signal(self.battery_state);
                    }
                }
                ProcessResult::Stop
            }
            Event::ChargingState(charging) => {
                info!("Charging state changed: {:?}", charging);

                #[cfg(feature = "_ble")]
                {
                    #[cfg(feature = "controller")]
                    send_controller_event(&mut self.controller_pub, ControllerEvent::ChargingState(charging));

                    if charging {
                        self.battery_state = BatteryState::Charging;
                    } else {
                        // When discharging, the battery state is changed to not available
                        // Then wait for the `Event::Battery` to update the battery level to real value
                        self.battery_state = BatteryState::NotAvailable;
                    }
                }

                ProcessResult::Stop
            }
            _ => ProcessResult::Continue(event),
        }
    }

    /// Get the current keymap
    fn get_keymap(&self) -> &RefCell<KeyMap<'a, ROW, COL, NUM_LAYER, NUM_ENCODER>> {
        self.keymap
    }
}
