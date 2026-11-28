use sba_shared::WeaponId;

#[derive(Debug, Clone, Copy)]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub enum SoundEffect {
    Shoot(WeaponId),
    Reload,
    EmptyClick,
    HitMarker,
    Headshot,
    Elimination,
    WeaponPickup,
    PlayerDamaged,
}

#[cfg(target_arch = "wasm32")]
mod wasm_audio {
    use std::cell::RefCell;

    use sba_shared::WeaponId;
    use web_sys::{AudioContext, BiquadFilterType, OscillatorType};

    use super::SoundEffect;

    thread_local! {
        static AUDIO_CTX: RefCell<Option<AudioContext>> = const { RefCell::new(None) };
    }

    fn with_ctx<F: FnOnce(&AudioContext)>(f: F) {
        AUDIO_CTX.with(|cell| {
            let mut borrow = cell.borrow_mut();
            if borrow.is_none() {
                if let Ok(ctx) = AudioContext::new() {
                    *borrow = Some(ctx);
                }
            }
            if let Some(ctx) = borrow.as_ref() {
                let _ = ctx.resume();
                f(ctx);
            }
        });
    }

    fn play_tone(
        ctx: &AudioContext,
        start_offset: f64,
        duration: f64,
        freq_start: f32,
        freq_end: f32,
        gain_peak: f32,
        osc_type: OscillatorType,
        lowpass_hz: Option<f32>,
    ) {
        let now = ctx.current_time() + start_offset;
        let Ok(osc) = ctx.create_oscillator() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };

        osc.set_type(osc_type);
        let _ = osc.frequency().set_value_at_time(freq_start, now);
        let _ = osc
            .frequency()
            .exponential_ramp_to_value_at_time(freq_end.max(25.0), now + duration);

        let _ = gain.gain().set_value_at_time(0.0001, now);
        let _ = gain
            .gain()
            .linear_ramp_to_value_at_time(gain_peak, now + 0.006);
        let _ = gain
            .gain()
            .exponential_ramp_to_value_at_time(0.0001, now + duration);

        if let Some(cutoff) = lowpass_hz {
            if let Ok(filter) = ctx.create_biquad_filter() {
                filter.set_type(BiquadFilterType::Lowpass);
                let _ = filter.frequency().set_value_at_time(cutoff, now);
                let _ = osc.connect_with_audio_node(&filter);
                let _ = filter.connect_with_audio_node(&gain);
            } else {
                let _ = osc.connect_with_audio_node(&gain);
            }
        } else {
            let _ = osc.connect_with_audio_node(&gain);
        }

        let _ = gain.connect_with_audio_node(&ctx.destination());
        let _ = osc.start_with_when(now);
        let _ = osc.stop_with_when(now + duration + 0.02);
    }

    pub fn play(effect: SoundEffect) {
        with_ctx(|ctx| match effect {
            SoundEffect::Shoot(WeaponId::AssaultRifle) => {
                play_tone(ctx, 0.0, 0.09, 260.0, 62.0, 0.22, OscillatorType::Sawtooth, Some(1800.0));
                play_tone(ctx, 0.0, 0.04, 720.0, 140.0, 0.12, OscillatorType::Square, Some(2200.0));
            }
            SoundEffect::Shoot(WeaponId::Shotgun) => {
                play_tone(ctx, 0.0, 0.18, 175.0, 38.0, 0.34, OscillatorType::Sawtooth, Some(1200.0));
                play_tone(ctx, 0.0, 0.09, 440.0, 75.0, 0.20, OscillatorType::Triangle, Some(1600.0));
            }
            SoundEffect::Shoot(WeaponId::SubmachineGun) => {
                play_tone(ctx, 0.0, 0.06, 340.0, 95.0, 0.18, OscillatorType::Square, Some(2400.0));
            }
            SoundEffect::Shoot(WeaponId::SniperRifle) => {
                play_tone(ctx, 0.0, 0.28, 320.0, 34.0, 0.36, OscillatorType::Sawtooth, Some(2600.0));
                play_tone(ctx, 0.02, 0.16, 980.0, 110.0, 0.18, OscillatorType::Triangle, Some(2800.0));
            }
            SoundEffect::Reload => {
                play_tone(ctx, 0.0, 0.05, 520.0, 780.0, 0.10, OscillatorType::Triangle, None);
                play_tone(ctx, 0.14, 0.06, 680.0, 960.0, 0.11, OscillatorType::Triangle, None);
            }
            SoundEffect::EmptyClick => {
                play_tone(ctx, 0.0, 0.03, 950.0, 420.0, 0.08, OscillatorType::Square, Some(1500.0));
            }
            SoundEffect::HitMarker => {
                play_tone(ctx, 0.0, 0.045, 1350.0, 920.0, 0.14, OscillatorType::Triangle, None);
            }
            SoundEffect::Headshot => {
                play_tone(ctx, 0.0, 0.07, 1650.0, 2100.0, 0.18, OscillatorType::Sine, None);
                play_tone(ctx, 0.05, 0.09, 2200.0, 2600.0, 0.15, OscillatorType::Sine, None);
            }
            SoundEffect::Elimination => {
                play_tone(ctx, 0.0, 0.09, 660.0, 880.0, 0.16, OscillatorType::Triangle, None);
                play_tone(ctx, 0.08, 0.14, 880.0, 1320.0, 0.16, OscillatorType::Triangle, None);
            }
            SoundEffect::WeaponPickup => {
                play_tone(ctx, 0.0, 0.08, 520.0, 1040.0, 0.14, OscillatorType::Sine, None);
            }
            SoundEffect::PlayerDamaged => {
                play_tone(ctx, 0.0, 0.12, 160.0, 65.0, 0.20, OscillatorType::Sawtooth, Some(600.0));
            }
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native_audio {
    use super::SoundEffect;

    pub fn play(_effect: SoundEffect) {}
}

pub fn play_sound(effect: SoundEffect) {
    #[cfg(target_arch = "wasm32")]
    wasm_audio::play(effect);

    #[cfg(not(target_arch = "wasm32"))]
    native_audio::play(effect);
}
