//! All five parts keep the same forty-second clock, even across a retreat.
//! Eight bars of six beats at 72 bpm become a double-time pulse in combat.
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
        Bow,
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
                Bow => (0.054, 0.21, 0.53, 0.),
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

        fn drum(&mut self, beat: f32, pitch: f32, level: f32) {
            let at = (beat * BEAT as f32) as usize;
            let mut seed = (at as u32).wrapping_add(191);
            let mut head = 0.;
            let mut mallet = 0.;
            let pan = if pitch < 60. {
                0.
            } else if pitch < 90. {
                -0.33
            } else {
                0.38
            };
            let decay = 4.2 + pitch * 0.024;
            for i in 0..33600 {
                let t = i as f32 / RATE;
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                head += 0.083 * ((seed >> 9) as f32 / 4194304. - 1. - head);
                let ph = TAU * pitch * t + 4.65 * (1. - (-47. * t).exp());
                let membrane = ph.sin() + 0.31 * (ph * 1.526).sin() + 0.17 * (ph * 2.114).sin();
                mallet += 0.14 * (head - mallet);
                let beater = (0.24 * (ph * 3.65).sin() + mallet * 2.2) * (-35. * t).exp();
                let v = level
                    * ease(t * 370.)
                    * (membrane * (-decay * t).exp() + beater)
                    * ease((1.4 - t) * 4.);
                for (ch, dir) in [-1., 1.].into_iter().enumerate() {
                    self.0[(at + i) % FRAMES][ch] += v * (1. + pan * dir);
                }
            }
        }

        fn finish(self, room: f32) -> Vec<i16> {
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
                        wet[(i + 24 * ms + ch * 317) % FRAMES][ch] += room * gain * v[1 - ch];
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

    // Relative minor. Leave the low fifth under the melody when the drums come in.
    const RIDGE: [[i32; 3]; 8] = [
        [35, 42, 50],
        [35, 42, 49],
        [31, 38, 47],
        [33, 40, 47],
        [35, 42, 50],
        [30, 37, 45],
        [28, 35, 43],
        [30, 37, 47],
    ];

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

    fn combat(p: &mut Part) {
        for (bar, [root, fifth, high]) in RIDGE.into_iter().enumerate() {
            let beat = 6. * bar as f32;
            p.note(Bass, beat, 5.65, root, 0., 0.136);
            p.note(Air, beat, 4.74, fifth, -0.22, 0.082);
            p.note(Silk, beat + 0.13, 2.49, high + 12, 0.19, 0.111);
            p.note(
                Silk,
                beat + 3.,
                1.89,
                [66, 64, 62, 64, 69, 66, 64, 61][bar],
                0.27,
                0.119,
            );
            for (j, key) in [
                root, fifth, high, fifth, root, high, root, fifth, high, fifth, high, fifth,
            ]
            .into_iter()
            .enumerate()
            {
                let accent = matches!(j, 0 | 3 | 6 | 8 | 10);
                let pan = if j % 2 == 0 { -0.33 } else { 0.18 };
                let start = beat + j as f32 * 0.5;
                p.note(
                    Bow,
                    start,
                    if accent { 0.33 } else { 0.19 },
                    key + 12,
                    pan,
                    if accent { 0.17 } else { 0.093 },
                );
                if accent {
                    p.note(Bow, start + 0.25, 0.13, fifth + 12, 0.45, 0.064);
                }
            }
            // Bass drum in groups of three, answered by two smaller skins.
            for (when, pitch, level) in [
                (0., 49., 0.46),
                (0.52, 98., 0.17),
                (1.02, 62., 0.21),
                (1.49, 73., 0.27),
                (2.01, 109., 0.18),
                (2.47, 79., 0.16),
                (3., 55., 0.39),
                (3.52, 82., 0.21),
                (3.98, 103., 0.15),
                (4.5, 73., 0.23),
                (5., 55., 0.29),
            ] {
                p.drum(beat + when, pitch, level);
            }
            if bar % 2 == 1 {
                for (i, key) in [122., 98., 82., 73.].into_iter().enumerate() {
                    p.drum(beat + 5.25 + i as f32 * 0.18, key, 0.12 + 0.024 * i as f32);
                }
            } else {
                p.drum(beat + 5.58, 84., 0.18);
            }
        }
    }

    pub fn render(name: &str) -> Vec<i16> {
        let mut p = Part(vec![[0.; 2]; FRAMES]);
        match name {
            "harmony" => city(&mut p),
            "counterpoint" => answer(&mut p),
            "plains" => plains(&mut p),
            "mountains" => mountains(&mut p),
            "combat" => combat(&mut p),
            "downbeat" => {
                p.drum(0., 51., 0.55);
                p.drum(0.055, 97., 0.21);
                p.drum(0.27, 73., 0.19);
                p.0.truncate(40_000);
                return p
                    .0
                    .into_iter()
                    .flatten()
                    .map(|x| (x * 24500.) as i16)
                    .collect();
            }
            _ => unreachable!(),
        }
        p.finish(if name == "combat" { 0.38 } else { 1. })
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn the_score_keeps_time_and_every_part_loops_cleanly() {
        for name in STEMS {
            let pcm = render(name);
            assert_eq!(pcm.len(), 40 * 24000 * 2, "{name}");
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
                        .all(|s| s[0].abs_diff(s[2]) < 2200),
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
