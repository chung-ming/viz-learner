use std::cell::RefCell;
use web_sys::{AudioContext, OscillatorType};

thread_local! {
    static AUDIO_CTX: RefCell<Option<AudioContext>> = const { RefCell::new(None) };
}

/// Plays a short Web Audio tone scaled to a bar's height.
///
/// Swaps/writes use a slightly brighter triangle wave; comparisons use a sine wave.
/// All browser errors are ignored gracefully so audio never disrupts playback.
pub fn play_sort_tone(value: u16, max_value: u16, is_swap: bool) {
    AUDIO_CTX.with(|slot| {
        let mut borrow = slot.borrow_mut();
        if borrow.is_none() {
            let Ok(ctx) = AudioContext::new() else {
                return;
            };
            *borrow = Some(ctx);
        }

        let Some(ctx) = borrow.as_ref() else {
            return;
        };

        let _ = ctx.resume();

        let ratio = (f64::from(value) / f64::from(max_value.max(1))).clamp(0.0, 1.0);
        let freq = 220.0 + ratio * 440.0;

        let Ok(osc) = ctx.create_oscillator() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };

        osc.set_type(if is_swap {
            OscillatorType::Triangle
        } else {
            OscillatorType::Sine
        });
        osc.frequency().set_value(freq as f32);

        let now = ctx.current_time();
        let gain_param = gain.gain();
        let _ = gain_param.set_value_at_time(0.001, now);
        let _ = gain_param.exponential_ramp_to_value_at_time(0.035, now + 0.008);
        let _ = gain_param.exponential_ramp_to_value_at_time(0.0001, now + 0.055);

        if osc.connect_with_audio_node(&gain).is_err() {
            return;
        }
        if gain.connect_with_audio_node(&ctx.destination()).is_err() {
            return;
        }
        let _ = osc.start_with_when(now);
        let _ = osc.stop_with_when(now + 0.06);
    });
}
