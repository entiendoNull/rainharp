use crate::Walk;
use exact_game_audio::{Gain, Pitch, SoundId, Voice};
use exact_game_core::{GlobalOut, World};

pub fn ambience(s: &Walk, out: &mut GlobalOut) {
    let d = (s.position - exact_game_core::math::Vec3::new(-2.55, 0., -3.35)).length();
    for (name, gain) in [
        ("harmony", 0.225 * (s.ticks as f32 / 96.).min(1.)),
        ("spill", 0.105 - s.position.z * 0.004),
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
    for (name, len) in [("spill", 8), ("coals", 6), ("sole", 1), ("splash", 1)] {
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
                    _ => unreachable!(),
                };
                (value.clamp(-1., 1.) * 29600.) as i16
            })
            .collect();
        bank = bank.sound(name, Source::Samples(Samples::mono(24000, samples)));
    }
    bank.sound(
        "harmony",
        Source::Samples(Samples::stereo(24000, harmony())),
    )
}

// Eight six-beat phrases. Write the releases and early reflections through the
// end of the buffer so the final suspension flows back into the opening D.
#[cfg(not(target_arch = "wasm32"))]
fn harmony() -> Vec<i16> {
    use std::f32::consts::TAU;
    const BEAT: usize = 20000;
    let frames = 48 * BEAT;
    let mut mix = vec![[0_f32; 2]; frames];
    let ease = |v: f32| {
        let x = v.clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    let mut note = |start: f32, duration: f32, key: i32, pan: f32, lead: bool| {
        let start = (start * BEAT as f32) as usize;
        let hz = 440. * 2_f32.powf((key - 69) as f32 / 12.);
        let hold = duration * BEAT as f32 / 24000.;
        let (rise, fall, gain) = if lead {
            (0.25, 1.7, 0.167)
        } else {
            (1.45, 2.88, if key < 48 { 0.116 } else { 0.072 })
        };
        for i in 0..((hold + fall) * 24000.) as usize {
            let t = i as f32 / 24000.;
            let env = gain * ease(t / rise) * ease((hold + fall - t) / fall);
            let ph = TAU * hz * t + 0.12 * (t * 2.7).sin();
            let breath = 0.16 * (0.6 + 0.4 * (t * 1.83).sin());
            let core = 0.70 * ph.sin() + breath * (ph * 2.).sin() + 0.055 * (ph * 3.).sin();
            let pair = &mut mix[(start + i) % frames];
            for (ch, dir) in [-1., 1.].into_iter().enumerate() {
                let v = core + 0.30 * (ph * (1. + dir * 0.00155) + dir * 0.69).sin();
                pair[ch] += env * v * (1. + dir * pan);
            }
        }
    };
    for (bar, chord) in [
        [38, 45, 54, 61, 64],
        [35, 42, 50, 57, 62],
        [31, 43, 54, 59, 62],
        [33, 45, 52, 57, 62],
        [35, 42, 50, 57, 61],
        [30, 42, 49, 57, 61],
        [31, 43, 50, 57, 59],
        [33, 45, 52, 59, 62],
    ]
    .into_iter()
    .enumerate()
    {
        for (i, key) in chord.into_iter().enumerate() {
            note(
                (bar * 6) as f32 + i as f32 * 0.105,
                5.38,
                key,
                [0., -0.18, 0.29, -0.41, 0.36][i],
                false,
            );
        }
    }
    for (start, duration, key) in [
        (1., 1.35, 64),
        (2.5, 2.25, 66),
        (6., 1.25, 69),
        (7.5, 0.8, 66),
        (8.5, 2., 62),
        (13., 1., 59),
        (14., 1.5, 62),
        (15.5, 1.8, 69),
        (18., 2.8, 64),
        (23.5, 1.4, 64),
        (25., 2., 66),
        (27.5, 1.25, 69),
        (29., 1.6, 73),
        (31., 2.4, 69),
        (36., 1.5, 71),
        (37.5, 1.15, 69),
        (39., 1.55, 66),
        (41., 2.5, 64),
    ] {
        note(start, duration, key, 0.045, true);
    }
    let mut wet = mix.clone();
    for (ms, amount) in [
        (143, 0.088),
        (318, 0.125),
        (619, 0.155),
        (937, 0.11),
        (1261, 0.078),
        (1873, 0.042),
    ] {
        for (i, v) in mix.iter().enumerate() {
            for ch in 0..2 {
                wet[(i + 24 * ms + ch * 317) % frames][ch] += amount * v[1 - ch];
            }
        }
    }
    wet.into_iter()
        .flatten()
        .map(|x| (x * 24500.) as i16)
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn harmony_loops_without_a_click_or_clipping() {
        let samples = super::harmony();
        for ch in 0..2 {
            let v: Vec<_> = samples[ch..]
                .iter()
                .step_by(2)
                .map(|&x| i32::from(x))
                .collect();
            assert!(v.iter().all(|x| x.abs() < 30000));
            assert!(v.iter().any(|x| x.abs() > 8000));
            assert!((v[0] - v.last().unwrap()).abs() < 1200);
            assert!(v.windows(2).all(|p| (p[1] - p[0]).abs() < 1600));
        }
    }
}
