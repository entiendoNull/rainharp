//! Routes use the town clock, so a save needs no crowd history.
use crate::{
    quest::{angle, turn},
    ward::ease,
    Walk,
};
use exact_game_core::math::{Pose, Quat, Vec3};
use std::f32::consts::PI;

// Endpoints, in walking order. Stagger the pauses at stalls and overlooks.
const ROUTES: &[(f32, f32, f32, f32)] = &[
    (25.2, -2.14, 31.7, -2.14),
    (26.4, 0.11, 35., 0.11),
    (30.9, -8.7, 30.9, 6.6),
    (32.4, 6.9, 32.4, -9.6),
    (46., -7.9, 46., 7.6),
    (31.7, -10.61, 42.6, -10.61),
    (52., -9.34, 40.5, -9.34),
    (45., 8.32, 31.8, 8.32),
    (42.8, 7.46, 52., 7.46),
    (32.2, -4.68, 49., -4.68),
    (52.5, -2.24, 32.8, -2.24),
    (32.4, 0.15, 53., 0.15),
    (34., 2.58, 37., 2.58),
    (43.2, 2.38, 51., 2.38),
    (52.6, 7.23, 52.6, -8.61),
    (51.4, -9.68, 51.4, 8.3),
    (41.9, -8.15, 41.9, -3.82),
];
// Each group looks into its own circle, leaving the gate, stables and
// channel open. Their feet stay planted throughout an exchange.
pub const NEIGHBOURS: &[(f32, f32)] = &[
    (34.15, -3.47),
    (35.21, -4.38),
    (44.36, 3.65),
    (45.99, 3.94),
    (44.86, 5.26),
    (40.04, -8.71),
    (41.36, -8.26),
];

#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub clip: &'static str,
    pub frame: f32,
    pub rate: f32,
    pub weight: f32,
}

fn exchange(ticks: u32, i: usize) -> (f32, Motion) {
    let (first, size, period, offset) = match i {
        0..=1 => (0, 2, 293, 182),
        2..=4 => (2, 3, 281, 516),
        _ => (5, 2, 327, 67),
    };
    let clock = ticks as usize % (period * size * 2) + offset;
    let slot = clock / period;
    let speaker = first + slot % size;
    let listener = (speaker + 1 - first) % size + first;
    let (x, z) = NEIGHBOURS[i];
    let (cx, cz) = NEIGHBOURS[first..first + size]
        .iter()
        .fold((0., 0.), |(a, b), &(u, v)| {
            (a + u / size as f32, b + v / size as f32)
        });
    let lead = if i == speaker { listener } else { speaker };
    let (tx, tz) = NEIGHBOURS[lead];
    let mid = angle(Vec3::new(cx - x, 0., cz - z));
    let delay = if i == speaker || i == listener {
        0.
    } else {
        37.
    };
    let t = (clock % period) as f32 - delay;
    let weight = ease(t / 24.) * ease((240. - t) / 34.);
    let face = turn(mid, angle(Vec3::new(tx - x, 0., tz - z)), 0.32 * weight);
    let clip = if i != speaker {
        "listen"
    } else if (slot / size + i) % 2 == 0 {
        "speak"
    } else {
        "reply"
    };
    (
        face,
        Motion {
            clip,
            frame: t.clamp(0., 239.),
            rate: 1.,
            weight,
        },
    )
}
fn place(i: usize, at: Vec3, face: f32) -> Pose {
    let h = 0.947 + (i * 3 % 7) as f32 * 0.023;
    Pose {
        translation: at,
        rotation: Quat::from_axis_angle(Vec3::Y, PI - face),
        scale: Vec3::new(h * (0.92 + 0.066 * (i % 4) as f32), h, h),
    }
}

pub const GARDEN_PAIR: [Vec3; 2] = [Vec3::new(11.25, 12., -46.57), Vec3::new(12.24, 12., -47.69)];

pub fn residents(s: &Walk, mut visit: impl FnMut(usize, usize, Pose, Motion)) {
    if s.position.x > 98. {
        return;
    }
    if s.position.z < -17. {
        for (i, &at) in GARDEN_PAIR.iter().enumerate() {
            let (_, motion) = exchange(s.ticks.wrapping_add(276), i);
            let id = NEIGHBOURS.len() + ROUTES.len() + i;
            let face = angle(GARDEN_PAIR[1 - i] - at);
            visit(id, [0, 3][i], place(id, at, face), motion);
        }
    }
    for (i, &(x, z)) in NEIGHBOURS.iter().enumerate() {
        let at = Vec3::new(x, 0., z);
        if (at - s.position).length() <= 47. {
            let (face, motion) = exchange(s.ticks, i);
            visit(i, [1, 2, 3, 0, 1, 2, 0][i], place(i, at, face), motion);
        }
    }
    let mut previous = [Vec3::ZERO; ROUTES.len()];
    for (i, &(x, z, u, v)) in ROUTES.iter().enumerate() {
        let a = Vec3::new(x, 0., z);
        let b = Vec3::new(u, 0., v);
        let pace = 1.09 + (i * 7 % 11) as f32 * 0.041;
        let length = (b - a).length();
        let travel = length / pace + 0.42;
        let period = travel + 1.93 + (i % 4) as f32 * 0.8;
        let time = (s.ticks as f32 / 60. + i as f32 * 6.459 + 0.9) % (2. * period);
        let (from, to) = if time < period { (a, b) } else { (b, a) };
        let t = time % period;
        let ramp = |v: f32| {
            let w = v.clamp(0., 0.42);
            w * w / 0.84 + (v - 0.42).max(0.)
        };
        let dist = pace * (ramp(t) - ramp(t - travel + 0.42));
        let axis = (to - from).normalize_or_zero();
        let face = turn(
            angle(axis),
            angle(-axis),
            PI * ease((t - travel - 0.32) / 1.33),
        );
        let mut at = from + axis * dist;
        let mut avoid = |p: Vec3, r: f32| {
            let away = at - p;
            let f = away.length();
            if f < r {
                at += away.normalize_or_zero() * (r - f);
            }
        };
        avoid(s.position, if s.riding() { 1.68 } else { 0.87 });
        avoid(s.rowan.at, 1.56);
        for &p in &previous[..i] {
            avoid(p, 0.68);
        }
        let at = crate::quest::walkable(from, at);
        previous[i] = at;
        if (at - s.position).length() > 47. {
            continue;
        }
        let id = i + NEIGHBOURS.len();
        let pose = place(id, at, face);
        let stride = 1.54 * pose.scale.y / 1.09;
        visit(
            id,
            (i + i / 4) % 4,
            pose,
            Motion {
                clip: "hero-gait",
                frame: (dist / stride % 1.) * 60.,
                rate: pace / stride,
                weight: ease(t / 0.42) * ease((travel - t) / 0.42),
            },
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn market_conversations_alternate_with_listening_and_pauses() {
        for group in [0..2, 2..5, 5..7] {
            let mut turns = [false; 7];
            let mut pauses = 0;
            for t in (0..2200).step_by(9) {
                let mut speakers = 0;
                for id in group.clone() {
                    let (_, m) = exchange(t, id);
                    if m.clip != "listen" && m.weight > 0. {
                        turns[id] = true;
                        speakers += 1;
                    }
                }
                assert!(speakers <= 1);
                if speakers == 0 {
                    pauses += 1
                }
            }
            assert!(pauses > 20 && group.into_iter().all(|i| turns[i]));
        }
    }
}
