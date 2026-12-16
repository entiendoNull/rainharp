use crate::Walk;
use exact_game_audio::{Gain, Pitch, SoundId, Voice};
use exact_game_core::{GlobalOut, World};

pub fn ambience(s: &Walk, out: &mut GlobalOut) {
    let d = (s.position - exact_game_core::math::Vec3::new(-2.55, 0., -3.35)).length();
    for (name, gain) in [
        ("spill", 0.125 - s.position.z * 0.004),
        ("coals", 0.165 / (1. + d * d * 0.44)),
    ] {
        out.instance(name)
            .look(Voice::new(SoundId::named(name)).gain(gain));
    }
}
pub fn cue(w: &World, name: &str, gain: f32, pitch: f32) {
    exact_game_audio::play(w, SoundId::named(name))
        .gain(Gain::new(gain))
        .pitch(Pitch::new(pitch));
}

#[cfg(not(target_arch = "wasm32"))]
pub fn output(
    run: exact_game_native::Run,
    reader: exact_game_native::Reader,
) -> exact_game_native::Consumer {
    exact_game_native_sound::consumer(&bank(), run, reader)
}
#[cfg(not(target_arch = "wasm32"))]
pub fn bank() -> exact_game_audio::Audio {
    use exact_game_audio::{Audio, Samples, Source};
    use std::f32::consts::TAU;
    let mut bank = Audio::new();
    for (name, len) in [
        ("spill", 8),
        ("coals", 6),
        ("bronze", 5),
        ("sole", 1),
        ("splash", 1),
    ] {
        let mut seed = 62u32;
        let mut noise = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 8388608. - 1.
        };
        let (mut low, mut mid, mut pop) = (0., 0., 0.);
        let samples: Vec<_> = (0..24000 * len)
            .map(|i| {
                let t = i as f32 / 24000.;
                let phase = TAU * t;
                let v = noise();
                low += 0.038 * (v - low);
                mid += 0.295 * (v - mid);
                if noise() > 0.9996 {
                    pop = 1.;
                }
                pop *= 0.994;
                let value = match name {
                    "spill" => {
                        (1.38 * low + 0.38 * mid + 0.046 * v)
                            * (0.86 + 0.12 * (phase * 0.625).sin() + 0.09 * (phase * 1.5).sin())
                    }
                    "coals" => low * 0.72 + v * pop * 0.86 + mid * 0.064,
                    "sole" => {
                        (phase * (127. - 67. * t)).sin() * 0.49 * (-35. * t).exp()
                            + (low * 2. + mid * 0.28) * (-23. * t).exp()
                            + mid * 0.21 * (-61. * (t - 0.058).abs()).exp()
                    }
                    "splash" => {
                        (mid * 0.79 + low * 1.4) * (-13. * t).exp()
                            + 0.112
                                * (phase * (900. + 840. * t)).sin()
                                * (-23. * (t - 0.042).abs()).exp()
                    }
                    _ => {
                        let a = phase * 392.;
                        let body = (a.sin() + 0.43 * (a * 2.002).sin() + 0.18 * (a * 1.003).sin())
                            * (-1.32 * t).exp();
                        let attack = (0.44 * (a * 2.713).sin()
                            + 0.21 * (a * 4.29).sin()
                            + mid * 0.35 * (-43. * t).exp())
                            * (-4. * t).exp();
                        (body + attack) * 0.43 * (1. - (-380. * t).exp())
                    }
                };
                (value.clamp(-1., 1.) * 29600.) as i16
            })
            .collect();
        bank = bank.sound(name, Source::Samples(Samples::mono(24000, samples)));
    }
    bank
}
