//! The four exploration parts share a forty-second clock. The drum loop runs independently.
pub const STEMS: [&str; 5] = ["harmony", "counterpoint", "plains", "mountains", "combat"];

pub fn gains(outskirts: f32, altitude: f32, combat: f32, answer: f32) -> [f32; 5] {
    // Approximate equal power through the middle of each crossing.
    let fade = |x: f32| {
        let v = x.clamp(0., 1.);
        v * (1. + 0.8 * (1. - v))
    };
    let travel = fade(1. - combat);
    let low = travel * fade(1. - altitude);
    let city = low * fade(1. - outskirts);
    [
        0.225 * city,
        0.19 * city * answer.clamp(0., 1.),
        0.24 * low * fade(outskirts),
        0.23 * travel * fade(altitude),
        0.34 * fade(combat),
    ]
}

#[cfg(not(target_arch = "wasm32"))]
pub use studio::render;

#[cfg(not(target_arch = "wasm32"))]
mod studio {
    use std::f32::consts::TAU;
    use Voice::*;

    const BEAT: usize = 20000;
    const FRAMES: usize = 48 * BEAT;
    const RATE: f32 = 24000.;
    struct Part(Vec<[f32; 2]>);
    enum Voice {
        Air,
        Reed,
        Silk,
        Bass,
        Horn,
    }

    fn ease(t: f32) -> f32 {
        let x = t.clamp(0., 1.);
        x * x * (3. - 2. * x)
    }

    impl Part {
        fn note(&mut self, voice: Voice, beat: f32, beats: f32, key: i32, pan: f32, level: f32) {
            let at = (beat * BEAT as f32) as usize;
            let hz = 440. * 2_f32.powf((key - 69) as f32 / 12.);
            let hold = beats * BEAT as f32 / RATE;
            let (rise, fall, body, vibrato) = match voice {
                Air => (1.38, 2.55, 0.15, 0.),
                Reed => (0.25, 1.45, 0.13, 0.08),
                Silk => (0.42, 1.84, 0.11, 0.13),
                Bass => (0.24, 0.82, 0.46, 0.),
                Horn => (1.63, 2.56, 0.48, 0.07),
            };
            for i in 0..((hold + fall) * RATE) as usize {
                let t = i as f32 / RATE;
                let envelope = level * ease(t / rise) * ease((hold + fall - t) / fall);
                let mut ph = TAU * hz * t + 0.12 * (2.7 * t).sin();
                if vibrato > 0. {
                    ph += vibrato * ease(t - 0.15) * (TAU * 4.65 * t).sin();
                }
                let breath = body * (0.68 + 0.32 * (t * 1.83 + pan).sin());
                let mut core =
                    0.70 * ph.sin() + breath * (ph * 2.).sin() + body * 0.38 * (ph * 3.).sin();
                if matches!(voice, Horn) {
                    let swell = 0.59 + 0.41 * (t * 1.18 + pan).sin();
                    core += swell
                        * (0.27 * (4. * ph).sin()
                            + 0.16 * (5. * ph).sin()
                            + 0.11 * (7. * ph + 0.51 * (13. * t).sin()).sin());
                }
                let pair = &mut self.0[(at + i) % FRAMES];
                for (ch, dir) in [-1., 1.].into_iter().enumerate() {
                    let v = core + 0.30 * (ph * (1. + dir * 0.00155) + dir * 0.69).sin();
                    pair[ch] += envelope * v * (1. + dir * pan);
                }
            }
        }

        fn chord(&mut self, beat: f32, chord: [i32; 5], level: f32) {
            for (i, key) in chord.into_iter().enumerate() {
                let gain = if i == 0 { 0.116 } else { 0.072 };
                self.note(
                    Air,
                    beat + i as f32 * 0.105,
                    5.38,
                    key,
                    [0., -0.18, 0.29, -0.41, 0.36][i],
                    level * gain,
                );
            }
        }

        fn finish(self) -> Vec<i16> {
            // Carry both releases and reflections around the seam.
            let mut wet = self.0.clone();
            for (ms, gain) in [
                (143, 0.088),
                (318, 0.125),
                (619, 0.155),
                (937, 0.11),
                (1261, 0.078),
                (1873, 0.042),
            ] {
                for (i, v) in self.0.iter().enumerate() {
                    for ch in 0..2 {
                        wet[(i + 24 * ms + ch * 317) % FRAMES][ch] += gain * v[1 - ch];
                    }
                }
            }
            wet.into_iter()
                .flatten()
                .map(|x| (x * 24500.) as i16)
                .collect()
        }
    }

    const VALLEY: [[i32; 5]; 8] = [
        [38, 45, 54, 61, 64],
        [35, 42, 50, 57, 62],
        [31, 43, 54, 59, 62],
        [33, 45, 52, 57, 62],
        [35, 42, 50, 57, 61],
        [30, 42, 49, 57, 61],
        [31, 43, 50, 57, 59],
        [33, 45, 52, 59, 62],
    ];

    fn city(p: &mut Part) {
        for (i, chord) in VALLEY.into_iter().enumerate() {
            p.chord(6. * i as f32, chord, 1.);
        }
        for (at, length, key) in [
            (1., 1.35, 64),
            (2.5, 2.25, 66),
            (6., 1.25, 69),
            (7.5, 0.8, 66),
            (8.5, 2., 62),
            (13., 1., 59),
            (14., 1.5, 62),
            (15.5, 1.8, 69),
            (18., 2.8, 64),
            (23.5, 1.3, 64),
            (25., 1.6, 66),
            (27., 1., 69),
            (28., 1.55, 71),
            (30., 2.1, 73),
            (32.5, 1.6, 69),
            (35.5, 1.25, 66),
            (37., 2.5, 62),
            (40., 1., 59),
            (41.5, 2.6, 64),
        ] {
            p.note(Reed, at, length, key, 0.045, 0.167);
        }
        for (at, key) in [
            (5., 62),
            (9., 57),
            (16., 59),
            (21., 57),
            (26., 62),
            (30., 61),
            (34., 57),
            (40., 55),
            (44., 57),
        ] {
            p.note(Silk, at, 2.2, key, -0.37, 0.065);
        }
    }

    fn answer(p: &mut Part) {
        for (i, key) in [
            69, 74, 73, 71, 66, 69, 67, 66, 64, 61, 64, 69, 71, 69, 66, 64,
        ]
        .into_iter()
        .enumerate()
        {
            let beat = 3. * i as f32;
            p.note(Reed, beat + 0.24, 2.38, key, -0.26, 0.145);
            p.note(Air, beat + 0.61, 2.71, key - 12, 0.39, 0.077);
        }
    }

    fn plains(p: &mut Part) {
        for (bar, chord) in VALLEY.into_iter().enumerate() {
            let beat = 6. * bar as f32;
            p.chord(beat, chord, 0.92);
            for (j, i) in [1, 2, 3, 4, 3, 2].into_iter().enumerate() {
                p.note(Silk, beat + j as f32, 0.64, chord[i], -0.32, 0.049);
            }
        }
        // The terrace's first two rising steps open into a leap above the river.
        for (at, beats, key) in [
            (0., 1.25, 66),
            (1.5, 1.3, 69),
            (3., 2.6, 76),
            (6., 3.2, 74),
            (9.5, 1., 73),
            (10.5, 1.5, 71),
            (12., 3., 69),
            (15., 1., 66),
            (16., 2., 67),
            (18., 3.9, 64),
            (23., 1., 66),
            (24., 1., 69),
            (25., 1.6, 71),
            (27., 2.95, 78),
            (30., 2.8, 76),
            (33., 2.4, 73),
            (36., 3.15, 74),
            (39.5, 1., 71),
            (40.5, 1.5, 69),
            (42., 3.8, 76),
        ] {
            p.note(Silk, at, beats, key, 0.13, 0.142);
            p.note(Reed, at + 0.11, beats, key - 12, 0.32, 0.067);
        }
    }

    fn mountains(p: &mut Part) {
        // A low B pedal under an alternating minor second, answered across
        // the pass by two slow horn calls. No city melody in the high country.
        for (bar, root) in [35, 35, 31, 30, 35, 36, 28, 30].into_iter().enumerate() {
            let at = bar as f32 * 6.;
            p.note(Bass, at, 5.94, root, 0., 0.175);
            p.note(Horn, at, 5.25, root + 7, -0.22, 0.109);
            p.note(Air, at + 0.32, 6.4, 47, 0.13, 0.105);
            p.note(
                Silk,
                at + 1.75,
                3.86,
                [54, 55, 50, 48, 54, 55, 52, 48][bar],
                0.43,
                0.074,
            );
        }
        for (at, key, pan) in [
            (0., 47, -0.4),
            (4.5, 48, -0.37),
            (9., 42, 0.28),
            (15., 38, 0.35),
            (23., 47, -0.4),
            (28., 50, -0.37),
            (33., 48, 0.33),
            (40., 42, 0.22),
        ] {
            p.note(Horn, at, 4.78, key, pan, 0.121);
        }
    }

    // Eight bars in six. Let the bronze keys answer the reed across the lake.
    fn cistern(p: &mut Part, battle: bool) {
        for (i, key) in [38, 38, 41, 36, 38, 34, 36, 33].into_iter().enumerate() {
            let at = i as f32 * 6.;
            if !battle {
                p.chord(at, [key, key + 7, key + 15, key + 22, key + 26], 0.88);
                if i % 2 == 0 {
                    p.note(Reed, at + 1.25, 2.38, key + 24, -0.41, 0.12);
                    p.note(Reed, at + 3.72, 1.26, key + 22, -0.28, 0.084);
                } else {
                    p.note(Silk, at + 0.5, 2.5, key + 19, 0.54, 0.119);
                    p.note(Silk, at + 2., 2.08, key + 27, 0.37, 0.092);
                    p.note(Air, at + 3.5, 3.8, key + 22, 0.11, 0.086);
                }
                continue;
            }
            p.note(Bass, at, 4.7, key, 0., 0.105);
            if i % 2 == 1 {
                p.note(Horn, at + 2.5, 2.86, key + 12, -0.15, 0.069);
            }
            // Two hide drums answer the floor drum in groups of three and two.
            let replies: &[usize] = match i % 4 {
                0 => &[3, 9, 14, 18, 21],
                1 => &[2, 5, 11, 15, 19, 21, 22],
                2 => &[3, 7, 9, 14, 17, 19],
                _ => &[3, 5, 9, 13, 15, 18, 20, 21, 23],
            };
            for n in [0, 6, 10, 16].iter().chain(replies).copied() {
                let down = matches!(n, 0 | 6 | 10 | 16);
                let hz = if down {
                    if n == 0 {
                        58.
                    } else {
                        82.
                    }
                } else if n % 3 == 0 {
                    121.
                } else {
                    169.
                };
                let gain = if down {
                    if n == 10 {
                        0.25
                    } else {
                        0.49
                    }
                } else {
                    0.11 + 0.037 * ((i + n) % 4) as f32
                };
                let start =
                    i * BEAT * 6 + n * BEAT / 4 + if down { 0 } else { (i * 91 + n * 53) % 331 };
                for k in 0..18000 {
                    let t = k as f32 / RATE;
                    let env = gain * ease(t * 410.) * (-t * if down { 6.8 } else { 14. }).exp();
                    let a = TAU * hz * (t + 0.0048 * (1. - (-72. * t).exp()));
                    let skin = a.sin()
                        + 0.40 * (1.60 * a).sin()
                        + 0.19 * (2.14 * a).sin()
                        + 0.14 * (4.79 * a).sin() * (-34. * t).exp();
                    let frame = &mut p.0[(start + k) % FRAMES];
                    frame[n % 2] += skin * env;
                    frame[1 - n % 2] += skin * env * if down { 0.94 } else { 0.66 };
                }
            }
        }
    }

    pub fn render(name: &str) -> (u32, Vec<i16>) {
        if matches!(name, "combat" | "downbeat") {
            let kit = include_bytes!("../assets/drums.pcm");
            // Strike on the alert tick even if the running loop is between beats.
            let attack = name == "downbeat";
            let frames = if attack { 20400 } else { kit.len() / 4 };
            let mut pcm: Vec<_> = kit[..frames * 4]
                .chunks_exact(2)
                .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
                .collect();
            if attack {
                for (i, pair) in pcm.chunks_exact_mut(2).enumerate() {
                    let gain = ease(i as f32 / 64.) * ease((frames - 1 - i) as f32 / 4800.);
                    for sample in pair {
                        *sample = (*sample as f32 * gain) as i16;
                    }
                }
            }
            return (48000, pcm);
        }
        let mut p = Part(vec![[0.; 2]; FRAMES]);
        match name {
            "cistern" | "scales" => cistern(&mut p, name == "scales"),
            "harmony" => city(&mut p),
            "counterpoint" => answer(&mut p),
            "plains" => plains(&mut p),
            "mountains" => mountains(&mut p),
            _ => unreachable!(),
        }
        (RATE as u32, p.finish())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn the_score_keeps_time_and_every_part_loops_cleanly() {
        for name in STEMS.into_iter().chain(["cistern", "scales"]) {
            let (hz, pcm) = render(name);
            let (frames, max_step) = if name == "combat" {
                assert_eq!(hz, 48000);
                // Eight bars at 108 bpm, with sharper hide attacks than the strings.
                (32 * 60 * hz as usize / 108, 7000)
            } else {
                assert_eq!(hz, 24000);
                (40 * hz as usize, 2200)
            };
            assert_eq!(pcm.len(), frames * 2, "{name}");
            for ch in 0..2 {
                let side = &pcm[ch..];
                let peak = side
                    .iter()
                    .step_by(2)
                    .map(|x| x.unsigned_abs())
                    .max()
                    .unwrap();
                assert!((4000..29000).contains(&peak), "{name} peak {peak}");
                assert!(
                    side[0].abs_diff(pcm[pcm.len() - 2 + ch]) < 1200,
                    "{name} seam"
                );
                assert!(
                    side.windows(3)
                        .step_by(2)
                        .all(|s| s[0].abs_diff(s[2]) < max_step),
                    "{name} click"
                );
            }
        }
    }

    #[test]
    fn crossing_the_pass_and_joining_a_fight_do_not_drop_the_music() {
        let city = gains(0., 0., 0., 1.);
        assert!(city[0] > 0. && city[1] > 0. && city[2..] == [0.; 3]);
        assert_eq!(gains(1., 0., 0., 1.), [0., 0., 0.24, 0., 0.]);
        assert_eq!(gains(1., 1., 0., 1.), [0., 0., 0., 0.23, 0.]);
        assert_eq!(gains(1., 1., 1., 1.), [0., 0., 0., 0., 0.34]);
        let mut last = gains(0., 0., 0., 0.);
        for step in 0..=300 {
            let x = step as f32 / 100.;
            let now = gains(x, x - 1., x - 2., 0.);
            let power: f32 = now.iter().map(|v| v * v).sum();
            assert!((0.045..0.12).contains(&power));
            assert!(now.iter().zip(last).all(|(a, b)| (a - b).abs() < 0.007));
            last = now;
        }
    }
}
