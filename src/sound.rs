use crate::Walk;
use exact_game_audio::{Gain, Pitch, SoundId, Voice};
use exact_game_core::{GlobalOut, World};

pub fn ambience(s: &Walk, out: &mut GlobalOut) {
    let d = (s.position - exact_game_core::math::Vec3::new(-2.55, 0., -3.35)).length();
    let q = s.quest;
    let home = if q.stage == crate::quest::Stage::Home {
        (q.age as f32 / 160.).min(1.)
    } else {
        0.
    };
    let current = if q.flow > 0 {
        (1. + (s.position.x - q.water()).min(0.) * 0.6).max(0.)
            / (1. + 0.67 * (s.position.z + 1.).abs())
    } else {
        0.
    };
    // Keep playback moving under the cast so the next downbeat still lands.
    let hit = crate::ward::ease(1. - crate::ward::contact(s) / 34.);
    let surge = if q.fighting() {
        (q.resonance as f32 / 64.).max(q.surge())
    } else {
        0.
    };
    let space = 1. - 0.62 * hit.max(surge);
    for (name, gain) in [
        (
            "counterpoint",
            0.19 * home.max(crate::skywalk::bloom(s.position) * 0.82),
        ),
        ("pulse", 0.147 * q.focus * space),
        ("channel", 0.152 * current),
        ("harmony", 0.225 * space * (s.ticks as f32 / 96.).min(1.)),
        (
            "spill",
            space * (0.105 - s.position.z * 0.004) / (1. + 0.0018 * s.position.x * s.position.x),
        ),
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
const SPELLS: [(&str, &[u8]); 7] = [
    ("gather", include_bytes!("../assets/storm/gather.pcm")),
    ("storm", include_bytes!("../assets/storm/storm.pcm")),
    ("ward", include_bytes!("../assets/storm/ward.pcm")),
    ("deflect", include_bytes!("../assets/storm/deflect.pcm")),
    ("swell", include_bytes!("../assets/storm/swell.pcm")),
    ("break", include_bytes!("../assets/storm/break.pcm")),
    ("release", include_bytes!("../assets/storm/release.pcm")),
];

#[cfg(not(target_arch = "wasm32"))]
pub fn bank() -> exact_game_audio::Audio {
    use exact_game_audio::{Audio, Samples, Source};
    use std::f32::consts::TAU;
    let mut bank = Audio::new();
    for (name, pcm) in SPELLS {
        let samples: Vec<_> = pcm
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        bank = bank.sound(name, Source::Samples(Samples::stereo(24000, samples)));
    }
    for (name, len) in [
        ("spill", 8),
        ("coals", 6),
        ("sole", 1),
        ("hoof", 1),
        ("splash", 1),
        ("lift", 2),
        ("unsling", 1),
        ("stone", 2),
        ("scrape", 2),
        ("breath", 2),
        ("pulse", 8),
        ("channel", 6),
        ("slip", 1),
        ("pour", 3),
        ("thud", 1),
        ("resolve", 5),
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
                    "hoof" => {
                        let knock =
                            (phase * (189. - 420. * t)).sin() * 0.43 + (phase * 371.).sin() * 0.28;
                        knock * (-53. * t).exp()
                            + (phase * (91. - 119. * t)).sin() * 0.49 * (-22. * t).exp()
                            + (mid * 0.49 + low * 1.5) * (-31. * t).exp()
                            + 0.22 * v * (-136. * (t - 0.016).abs()).exp()
                    }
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
                    "channel" => 0.67 * low + 0.56 * mid + 0.19 * pop * v,
                    "pulse" => {
                        let u = t % 0.625;
                        let pulse =
                            (phase * 73.5).sin() * 0.39 * (-6. * u).exp() * (u * 46.).min(1.);
                        let dark = 0.51 * (phase * 36.75 + 0.39 * (phase * 0.5).sin()).sin();
                        pulse + dark + 0.075 * (phase * 110.25).sin()
                    }
                    "unsling" => {
                        let draw = (-11. * (t - 0.13).abs()).exp();
                        draw * ((v - mid) * 0.14 + 0.6 * mid + 0.4 * low)
                            + 0.085 * (phase * (566. + 182. * t)).sin() * (-8. * t).exp()
                    }
                    "lift" => {
                        let a = (-5.8 * (t - 0.266).abs()).exp();
                        a * (low * 1.35 + 0.27 * mid + 0.178 * (phase * (172. + 221. * t)).sin())
                            + 0.175
                                * (phase * 440. + 0.76 * (phase * 3.1).sin()).sin()
                                * (t * 3.1).min(1.)
                                * (-2.7 * t).exp()
                    }
                    "resolve" => {
                        let a = (t * 4.).min(1.) * (-0.944 * t).exp();
                        a * (0.31 * (phase * 293.665).sin()
                            + 0.189 * (phase * 294.16 + 0.2).sin()
                            + 0.15 * (phase * 440. + 0.09 * (phase * 1.74).sin()).sin()
                            + 0.24 * (phase * 587.33).sin() * (t * 0.97).min(1.))
                    }
                    "pour" => {
                        (0.24 * mid + 1.6 * low + 0.064 * v) * (-2.51 * (t - 0.422).abs()).exp()
                            + 0.126
                                * (phase * 220. + 0.76 * (phase * 1.23).sin()).sin()
                                * (t * 6.).min(1.)
                                * (-1.75 * t).exp()
                    }
                    "slip" => (low * 1.87 + mid * 0.56) * (-18. * (t - 0.118).abs()).exp(),
                    "scrape" => {
                        let u = (t - 0.06).max(0.) % 0.286;
                        (mid * 0.54 + low * 1.75 + 0.19 * v)
                            * (-24. * (u - 0.141).abs()).exp()
                            * (-1.32 * t).exp()
                            + 0.24
                                * (phase * (66. - 6.7 * t)).sin()
                                * (-4.3 * (t - 0.52).abs()).exp()
                    }
                    "breath" => (0.273 * mid + 1.16 * low) * (-7. * (t - 0.214).abs()).exp(),
                    "stone" | "thud" => {
                        let pitch = if name == "stone" { 129. } else { 82. };
                        let bass = 0.58
                            * (phase * (pitch * 0.61) + 7. * (1. - (-84. * t).exp())).sin()
                            * (-7. * t).exp();
                        let crack = (0.7 * mid + 0.33 * v + 1.66 * low) * (-26. * t).exp();
                        let chips = (0.17 * v * pop + 0.39 * mid + low * 1.43) * (-3.43 * t).exp();
                        bass + crack + chips * 0.32
                    }
                    _ => unreachable!(),
                };
                let gate = if matches!(name, "pulse" | "channel" | "spill" | "coals") {
                    1.
                } else {
                    ((len as f32 - t) * 16.).min(1.) * (t * 1000.).min(1.)
                };
                (value.clamp(-1., 1.) * 29600. * gate) as i16
            })
            .collect();
        bank = bank.sound(name, Source::Samples(Samples::mono(24000, samples)));
    }
    bank = bank.sound(
        "counterpoint",
        Source::Samples(Samples::stereo(24000, score(true))),
    );
    bank.sound(
        "harmony",
        Source::Samples(Samples::stereo(24000, harmony())),
    )
}

// Eight six-beat phrases. Write the releases and early reflections through the
// end of the buffer so the final suspension flows back into the opening D.
#[cfg(not(target_arch = "wasm32"))]
fn harmony() -> Vec<i16> {
    score(false)
}
#[cfg(not(target_arch = "wasm32"))]
fn score(answer: bool) -> Vec<i16> {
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
    if answer {
        for (i, key) in [
            69, 74, 73, 71, 66, 69, 67, 66, 64, 61, 64, 69, 71, 69, 66, 64,
        ]
        .into_iter()
        .enumerate()
        {
            note(i as f32 * 3. + 0.24, 2.38, key, -0.26, true);
            note(i as f32 * 3. + 0.61, 2.71, key - 12, 0.39, false);
        }
    } else {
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
