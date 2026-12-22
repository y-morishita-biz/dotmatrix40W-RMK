use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use crate::channel::{BACKLIGHT_CHANNEL, BacklightCommand};
#[cfg(feature = "storage")]
use crate::{channel::FLASH_CHANNEL, storage::FlashOperationMessage};

pub const NUM_LEVELS: u8 = 7;
pub const DEFAULT_BRIGHTNESS: u8 = 4;

/// Shared backlight state, readable from Vial handler
static BACKLIGHT_BRIGHTNESS: AtomicU8 = AtomicU8::new(DEFAULT_BRIGHTNESS);
static BACKLIGHT_ENABLED: AtomicBool = AtomicBool::new(false);

/// Get current backlight brightness (0-NUM_LEVELS)
pub fn get_brightness() -> u8 {
    BACKLIGHT_BRIGHTNESS.load(Ordering::Relaxed)
}

/// Get current backlight enabled state
pub fn is_enabled() -> bool {
    BACKLIGHT_ENABLED.load(Ordering::Relaxed)
}

/// Get effective brightness value (0 if disabled, brightness if enabled).
/// Returns value in range 0-NUM_LEVELS, suitable for Vial protocol (scaled to 0-255 by caller).
pub fn get_effective_brightness() -> u8 {
    if BACKLIGHT_ENABLED.load(Ordering::Relaxed) {
        BACKLIGHT_BRIGHTNESS.load(Ordering::Relaxed)
    } else {
        0
    }
}

pub async fn backlight_task(
    max_duty: u16,
    mut set_duty: impl FnMut(u16),
    initial_brightness: u8,
    initial_enabled: bool,
) -> ! {
    let mut brightness: u8 = initial_brightness.min(NUM_LEVELS);
    let mut enabled = initial_enabled;

    // Publish initial state
    BACKLIGHT_BRIGHTNESS.store(brightness, Ordering::Relaxed);
    BACKLIGHT_ENABLED.store(enabled, Ordering::Relaxed);

    // Apply initial state
    let duty = if enabled {
        (brightness as u32 * max_duty as u32 / NUM_LEVELS as u32) as u16
    } else {
        0
    };
    set_duty(duty);

    loop {
        let cmd = BACKLIGHT_CHANNEL.receive().await;
        match cmd {
            BacklightCommand::Toggle => enabled = !enabled,
            BacklightCommand::On => enabled = true,
            BacklightCommand::Off => enabled = false,
            BacklightCommand::Up => {
                brightness = (brightness + 1).min(NUM_LEVELS);
                enabled = true;
            }
            BacklightCommand::Down => {
                brightness = brightness.saturating_sub(1);
                enabled = brightness > 0;
            }
            BacklightCommand::SetBrightness(val) => {
                // Scale from 0-255 (Vial protocol) to 0-NUM_LEVELS
                brightness = ((val as u16 * NUM_LEVELS as u16 + 127) / 255).min(NUM_LEVELS as u16) as u8;
                enabled = brightness > 0;
            }
        }

        // Publish state to atomics
        BACKLIGHT_BRIGHTNESS.store(brightness, Ordering::Relaxed);
        BACKLIGHT_ENABLED.store(enabled, Ordering::Relaxed);

        let duty = if enabled {
            (brightness as u32 * max_duty as u32 / NUM_LEVELS as u32) as u16
        } else {
            0
        };
        set_duty(duty);

        // Persist state to flash (non-blocking to avoid deadlock with Via handler)
        #[cfg(feature = "storage")]
        {
            use crate::storage::BacklightState;
            let _ = FLASH_CHANNEL.try_send(FlashOperationMessage::BacklightState(
                BacklightState {
                    brightness,
                    enabled,
                },
            ));
        }
    }
}
