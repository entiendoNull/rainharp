use crate::Walk;
use exact_game_audio::{Gain, Pitch, SoundId, Voice};
use exact_game_core::{GlobalOut, World};

pub fn ambience(s: &Walk, out: &mut GlobalOut) {
    let d = (s.position - exact_game_core::math::Vec3::new(-2.55, 0., -3.35)).length();
    let q = s.quest;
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
    let gains = music(s);
    for (name, gain) in crate::score::STEMS.into_iter().zip(gains) {
        out.instance(name).look(
            Voice::new(SoundId::named(name)).gain(gain * space * (s.ticks as f32 / 96.).min(1.)),
        );
    }
    for (name, gain) in [
        (
            "channel",
            0.152 * current * (1. - crate::ward::ease((s.position.x - 174.) / 18.)),
        ),
        (
            "spill",
            space * (0.105 - s.position.z * 0.004).max(0.)
                / (1. + 0.0018 * s.position.x * s.position.x),
        ),
        ("coals", 0.165 / (1. + d * d * 0.44)),
    ] {
        out.instance(name)
            .look(Voice::new(SoundId::named(name)).gain(gain));
    }
}
pub fn music(s: &Walk) -> [f32; 5] {
    let x = s.position.x;
    crate::score::gains(
        crate::ward::ease((x - crate::realm::PASS + 19.) / 38.),
        crate::ward::ease((x - crate::realm::FOOTHILLS + 24.) / 48.),
        crate::ward::ease(s.realm.tension),
        crate::skywalk::bloom(s.position) * 0.82,
    )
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
                let gate = if matches!(name, "channel" | "spill" | "coals") {
                    1.
                } else {
                    ((len as f32 - t) * 16.).min(1.) * (t * 1000.).min(1.)
                };
                (value.clamp(-1., 1.) * 29600. * gate) as i16
            })
            .collect();
        bank = bank.sound(name, Source::Samples(Samples::mono(24000, samples)));
    }
    for name in crate::score::STEMS {
        bank = bank.sound(
            name,
            Source::Samples(Samples::stereo(24000, crate::score::render(name))),
        );
    }
    bank
}
