use crate::Walk;
use exact_game_audio::{Gain, Pitch, SoundId, Voice};
use exact_game_core::{GlobalOut, World};

// Leave the beat running and clear a short space for the descending blade.
fn drum_level(q: crate::quest::Quest) -> f32 {
    if !q.finishing() {
        return 1.;
    }
    let left = q.contact_frame() as f32 - q.pose_frame();
    1. - 0.62 * crate::ward::ease((24. - left) / 10.) * crate::ward::ease(left / 4.)
}

pub fn ambience(s: &Walk, out: &mut GlobalOut) {
    let d = (s.position - exact_game_core::math::Vec3::new(-2.55, 0., -3.35)).length();
    let q = s.quest;
    // Keep playback moving under the cast so the next downbeat still lands.
    let hit = crate::ward::ease(1. - crate::ward::contact(s) / 34.);
    let surge = if q.fighting() {
        (q.resonance as f32 / 64.).max(q.surge())
    } else {
        0.
    };
    let space = 1. - 0.62 * hit.max(surge);
    let gains = music(s);
    let marsh = crate::ward::ease((s.position.x - 749.) / 49.);
    for (name, gain) in crate::score::STEMS.into_iter().zip(gains) {
        out.instance(name)
            .look(Voice::new(SoundId::named(name)).gain(
                (1. - marsh)
                    * gain
                    * (if name == "combat" {
                        (1.04 + 0.20 * space) * drum_level(q)
                    } else {
                        space
                    })
                    * (s.ticks as f32 / 96.).min(1.),
            ));
    }
    for (name, gain) in [
        ("cistern", marsh * gains[3] * space),
        ("scales", marsh * gains[4] * drum_level(q)),
        ("frogs", marsh * space * 0.34),
        (
            "spill",
            marsh * 0.076
                + space * (0.105 - s.position.z * 0.004).max(0.)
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
        let floor = crate::realm::surface(p);
        if floor == "water" {
            self.realm.ripple(p, hoof);
        }
        self.footfalls = self.footfalls.wrapping_add(1);
        let gain = gain
            * match (hoof, floor) {
                (false, "grass") => 0.31,
                (false, "dirt") => 0.52,
                (true, "grass") => 0.65,
                (true, "dirt") => 0.82,
                (_, "ice") => 0.79,
                (true, "water") => 1.68,
                (false, "water") => 1.14,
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
        let mut samples: Vec<_> = bank_data[16..16 + size]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| i16::from_le_bytes(*p))
            .collect();
        if name.starts_with("crush") {
            // Reinforce the existing contact, including harmonics audible on small speakers.
            for (i, sample) in samples.iter_mut().take(9600).enumerate() {
                let t = i as f32 / 24000.;
                let phase = TAU * 52. * t + 8.6 * (1. - (-63. * t).exp());
                let body = phase.sin() + 0.52 * (phase * 2.).sin() + 0.31 * (phase * 3.03).sin();
                let pulse = body * (1. - (-1100. * t).exp()) * (-13. * t).exp();
                *sample = (*sample as f32 * 0.89 + 10600. * pulse) as i16;
            }
        }
        bank = bank.sound(name, Source::Samples(Samples::mono(24000, samples)));
        bank_data = &bank_data[16 + size..];
    }
    for (name, pcm) in SPELLS {
        let mut samples: Vec<_> = pcm
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| i16::from_le_bytes(*pair))
            .collect();
        if name == "deflect" {
            // Short damped string plucks under the moving front of the ward.
            for (note, hz) in [146.83, 220., 293.66, 440.].into_iter().enumerate() {
                for (i, frame) in samples
                    .chunks_exact_mut(2)
                    .skip(note * 720)
                    .take(10560)
                    .enumerate()
                {
                    let t = i as f32 / 24000.;
                    let x = TAU * hz * t;
                    let env = (1. - (-530. * t).exp()) * (-11. * t).exp();
                    let tone = x.sin() + 0.39 * (2. * x).sin() + 0.24 * (3. * x).sin();
                    for sample in frame {
                        *sample = (*sample as f32 + 6300. * env * tone) as i16;
                    }
                }
            }
        }
        bank = bank.sound(name, Source::Samples(Samples::stereo(24000, samples)));
    }
    for (name, len) in [
        ("spill", 8),
        ("coals", 6),
        ("gong", 3),
        ("frogs", 12),
        ("hiss", 1),
        ("bronze", 1),
        ("unsling", 1),
        ("stone", 2),
        ("ash", 2),
        ("wings", 1),
        ("exhale", 1),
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
                    "frogs" => {
                        let chirp = (t * 2.75).fract();
                        let throat = (t * 0.75).fract();
                        let cicadas =
                            (phase * 3221.).sin() * (-chirp * 6.).exp() * (phase * 12.).sin().abs();
                        let call = (phase * 317. + 3.4 * (phase * 23.).sin()).sin()
                            * (1. - (-47. * throat).exp())
                            * (-7. * throat).exp();
                        0.41 * call + 0.086 * cicadas + 0.32 * low + 0.24 * mid * pop
                    }
                    "gong" => {
                        (0.38 * (phase * 82. + 2. * (-t * 17.).exp()).sin()
                            + 0.16 * (phase * 219.).sin()
                            + 0.24 * (phase * 129.).sin()
                            + 0.19 * mid * (-22. * t).exp())
                            * (-t * 2.7).exp()
                    }
                    "hiss" => {
                        ((v - mid) * 0.46 + 0.26 * (phase * 126. + 6. * (phase * 21.).sin()).sin())
                            * (0.66 + 0.34 * (phase * 29.).sin())
                            * (-3.9 * t).exp()
                    }
                    "bronze" => {
                        (0.44 * (phase * 766.).sin() + 0.26 * (phase * 1217.).sin() + mid)
                            * (-8. * t).exp()
                    }
                    "spill" => {
                        (1.38 * low + 0.38 * mid + 0.046 * v)
                            * (0.86 + 0.12 * (phase * 0.625).sin() + 0.09 * (phase * 1.5).sin())
                    }
                    "coals" => low * 0.72 + v * pop * 0.86 + mid * 0.064,
                    "unsling" => {
                        let draw = (-14. * (t - 0.113).abs()).exp();
                        draw * ((v - mid) * 0.084 + mid * 0.49 + low * 0.46)
                    }
                    "resolve" => {
                        let breath = (t * 2.9).min(1.) * (-1.75 * t).exp();
                        breath * (low * 1.52 + mid * 0.31) * (0.85 + 0.15 * (phase * 1.8).cos())
                    }
                    "slip" => (low * 1.87 + mid * 0.56) * (-18. * (t - 0.118).abs()).exp(),
                    "exhale" => {
                        let air = (1. - (-26. * t).exp()) * (-4.2 * t).exp();
                        let flutter = (phase * (19. - 5. * t)).sin() * (-6. * t).exp();
                        (1.86 * low + 0.27 * mid) * air * (1. + 0.65 * flutter)
                    }
                    "wings" => {
                        let beat = (-15. * (t - 0.09).abs()).exp();
                        let lift = (-21. * (t - 0.24).abs()).exp();
                        (1.7 * low + 0.18 * mid) * beat + (mid - low) * 0.43 * lift
                    }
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
                let gate = if matches!(name, "spill" | "coals") {
                    1.
                } else {
                    ((len as f32 - t) * 16.).min(1.) * (t * 1000.).min(1.)
                };
                (value.clamp(-1., 1.) * 29600. * gate) as i16
            })
            .collect();
        bank = bank.sound(name, Source::Samples(Samples::mono(24000, samples)));
    }
    for name in crate::score::STEMS
        .into_iter()
        .chain(["downbeat", "cistern", "scales"])
    {
        let (hz, samples) = crate::score::render(name);
        bank = bank.sound(name, Source::Samples(Samples::stereo(hz, samples)));
    }
    bank
}

#[test]
fn the_drums_return_on_the_damage_frame() {
    for action in [crate::quest::Action::Spin, crate::quest::Action::Finish] {
        let mut q = crate::quest::Quest {
            action,
            ..Default::default()
        };
        assert_eq!(drum_level(q), 1.);
        q.frame = q.contact_frame() - 9;
        assert!(drum_level(q) < 0.5);
        q.frame = q.contact_frame();
        assert_eq!(drum_level(q), 1.);
    }
}
