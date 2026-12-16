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
        out.instance(name)
            .look(Voice::new(SoundId::named(name)).gain(
                gain * (if name == "combat" {
                    1.04 + 0.20 * space
                } else {
                    space
                }) * (s.ticks as f32 / 96.).min(1.),
            ));
    }
    for (name, gain) in [
        (
            "channel",
            0.152 * current * (1. - crate::ward::ease((s.position.x - 48.) / 8.)),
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
impl Walk {
    pub fn footstep(
        &mut self,
        p: exact_game_core::math::Vec3,
        hoof: bool,
        gain: f32,
    ) -> (String, f32, u32) {
        let radius = (p - exact_game_core::math::Vec3::new(-2., 0., -1.)).length();
        let city = (3.38..3.93).contains(&radius)
            || (self.quest.flow > 0
                && p.x > self.quest.water().max(4.37)
                && p.x < 55.55
                && (p.z + 1.).abs() < 0.38);
        let floor = if city {
            "water"
        } else {
            crate::realm::surface(p)
        };
        if floor == "water" {
            self.ripple = p;
            self.ripple_age = 0;
            if !city {
                self.realm.ripple(p, hoof);
            }
        }
        self.footfalls = self.footfalls.wrapping_add(1);
        let gain = gain
            * match (hoof, floor) {
                (false, "grass") => 0.31,
                (false, "dirt") => 0.52,
                (true, "grass") => 0.65,
                (true, "dirt") => 0.82,
                (_, "ice") => 0.79,
                (_, "water") => 1.14,
                _ => 1.,
            };
        let leg = if hoof { "hoof" } else { "boot" };
        (format!("{leg}{floor}"), gain, self.footfalls)
    }
}
pub fn variant(w: &World, name: &str, gain: f32, index: u32) {
    let n = index.wrapping_mul(2654435761);
    let pitch = 0.92 + 0.014 * ((n >> 8) % 12) as f32;
    cue(
        w,
        &format!("{name}{}", index % 3),
        gain * (0.90 + 0.012 * ((n >> 16) % 12) as f32),
        pitch,
    );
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
const SPELLS: [(&str, &[u8]); 5] = [
    ("gather", include_bytes!("../assets/storm/gather.pcm")),
    ("storm", include_bytes!("../assets/storm/storm.pcm")),
    ("ward", include_bytes!("../assets/storm/ward.pcm")),
    ("deflect", include_bytes!("../assets/storm/deflect.pcm")),
    ("break", include_bytes!("../assets/storm/break.pcm")),
];

#[cfg(not(target_arch = "wasm32"))]
pub fn bank() -> exact_game_audio::Audio {
    use exact_game_audio::{Audio, Samples, Source};
    use std::f32::consts::TAU;
    let mut bank = Audio::new();
    let mut bank_data = &include_bytes!("../assets/foley.pcm")[..];
    while !bank_data.is_empty() {
        let name = std::str::from_utf8(&bank_data[..12]).unwrap().trim_end();
        let size = u32::from_le_bytes(bank_data[12..16].try_into().unwrap()) as usize * 2;
        let samples: Vec<_> = bank_data[16..16 + size]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| i16::from_le_bytes(*p))
            .collect();
        bank = bank.sound(name, Source::Samples(Samples::mono(24000, samples)));
        bank_data = &bank_data[16 + size..];
    }
    for (name, pcm) in SPELLS {
        let samples: Vec<_> = pcm
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| i16::from_le_bytes(*pair))
            .collect();
        bank = bank.sound(name, Source::Samples(Samples::stereo(24000, samples)));
    }
    for (name, len) in [
        ("spill", 8),
        ("coals", 6),
        ("unsling", 1),
        ("stone", 2),
        ("ash", 2),
        ("channel", 6),
        ("slip", 1),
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
                    "channel" => 0.67 * low + 0.56 * mid + 0.19 * pop * v,
                    "unsling" => {
                        let draw = (-14. * (t - 0.113).abs()).exp();
                        draw * ((v - mid) * 0.084 + mid * 0.49 + low * 0.46)
                    }
                    "resolve" => {
                        let breath = (t * 2.9).min(1.) * (-1.75 * t).exp();
                        breath * (low * 1.52 + mid * 0.31) * (0.85 + 0.15 * (phase * 1.8).cos())
                    }
                    "slip" => (low * 1.87 + mid * 0.56) * (-18. * (t - 0.118).abs()).exp(),
                    "ash" => (0.37 * mid + 1.85 * low) * (-3.75 * (t - 0.35).abs()).exp(),
                    "stone" => {
                        let pitch = 129.;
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
    for name in crate::score::STEMS.into_iter().chain(["downbeat"]) {
        bank = bank.sound(
            name,
            Source::Samples(Samples::stereo(24000, crate::score::render(name))),
        );
    }
    bank
}
