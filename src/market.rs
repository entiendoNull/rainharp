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
    (31.3, -5.72, 39.4, -5.72),
    (46.1, 3.14, 53.1, 3.14),
    (25.2, -2.14, 31.7, -2.14),
    (26.4, 0.11, 35., 0.11),
    (30.9, -8.7, 30.9, 6.6),
    (32.4, 6.9, 32.4, -9.6),
    (36., -9.6, 36., 6.9),
    (44.6, 7.8, 44.6, -9.9),
    (46., -7.9, 46., 7.6),
    (50.2, -9.8, 50.2, 7.6),
    (31.7, -10.61, 42.6, -10.61),
    (52., -9.34, 40.5, -9.34),
    (45., 8.32, 31.8, 8.32),
    (42.8, 7.46, 52., 7.46),
    (32.2, -4.68, 49., -4.68),
    (38.6, -7.2, 38.6, -2.7),
    (52.5, -2.24, 32.8, -2.24),
    (32.4, 0.15, 53., 0.15),
    (34., 2.58, 37., 2.58),
    (43.2, 2.38, 51., 2.38),
    (52.6, 7.23, 52.6, -8.61),
    (51.4, -9.68, 51.4, 8.3),
    (41.9, -8.15, 41.9, -3.82),
    (37.4, -3.36, 42.7, -3.36),
];
pub fn residents(s: &Walk, mut visit: impl FnMut(usize, usize, Pose, f32, f32, f32)) {
    if s.position.x > 98. {
        return;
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
        let h = 0.947 + (i * 3 % 7) as f32 * 0.023;
        let size = Vec3::new(h * (0.92 + 0.066 * (i % 4) as f32), h, h);
        let pose = Pose {
            translation: at,
            rotation: Quat::from_axis_angle(Vec3::Y, PI - face),
            scale: size,
        };
        let stride = 1.54 * h / 1.09;
        visit(
            i,
            (i + i / 4) % 4,
            pose,
            dist / stride % 1.,
            pace / stride,
            ease(t / 0.42) * ease((travel - t) / 0.42),
        );
    }
}
