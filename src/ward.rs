//! Joint transforms shared by the game and Blender take.
use crate::{quest::*, traveller, Walk};
use exact_game_core::math::{cos, sin, Pose, Quat, Vec3};
use std::f32::consts::PI;

fn at(translation: Vec3, rotation: Quat) -> Pose {
    Pose {
        translation,
        rotation,
        scale: Vec3::ONE,
    }
}
fn pitch(a: f32) -> Quat {
    Quat::from_axis_angle(Vec3::X, a)
}
fn yaw(a: f32) -> Quat {
    Quat::from_axis_angle(Vec3::Y, -a)
}
pub fn ease(t: f32) -> f32 {
    let v = t.clamp(0., 1.);
    v * v * (3. - 2. * v)
}
fn socket(s: &Walk, bytes: &[u8], frame: u32) -> Vec3 {
    let v = |index: usize| {
        let i = 12 * frame as usize + 4 * index;
        f32::from_le_bytes(bytes[i..i + 4].try_into().unwrap())
    };
    traveller::placement(s).transform(Vec3::new(v(0), v(1), v(2)))
}
pub fn parts(s: &Walk, mut add: impl FnMut(&'static str, usize, Pose)) {
    let q = s.quest;
    let t = s.ticks as f32 / 60.;
    s.tack(&mut add);
    if s.position.x < 55. && s.position.z < -17. {
        lily(s, t, &mut add);
    }
    if q.playing() && s.position.x < 65. {
        let v = 1.;
        let mut a = at(
            HARP + Vec3::new(0., 1.65, 0.04),
            pitch(0.082 * sin(t * 11.)),
        );
        a.scale = Vec3::ONE * v;
        add("@note", 0, a);
    }
    for (i, h) in s.pack.hunters.iter().enumerate() {
        if h.beat != Beat::Sweep || !(3..=15).contains(&h.clock) {
            continue;
        }
        let q = Quest {
            clock: h.clock,
            hart: h.at,
            facing: h.facing,
            ..s.quest
        };
        let v = ease((q.clock as f32 - 2.) / 10.);
        let size = 1.15 + 2.48 * v;
        let fade = ease((16. - q.clock as f32) / 4.);
        add(
            "@arc",
            i,
            Pose {
                translation: q.hart + Vec3::Y * (1.32 - 1.17 * v),
                rotation: yaw(q.facing),
                scale: Vec3::new(size, fade, size),
            },
        );
    }
}

pub fn contact(s: &Walk) -> f32 {
    let q = s.quest;
    if q.aftermath() || (q.fighting() && q.beat == Beat::Break) {
        if q.aftermath() {
            (q.clock as f32 - 3.).max(0.) * 0.6
        } else {
            q.clock as f32
        }
    } else {
        200.
    }
}
pub fn tip_at(s: &Walk, frame: u32) -> Vec3 {
    let path: &[u8] = if s.quest.action == Action::Finish {
        include_bytes!("../assets/finish.bin")
    } else {
        include_bytes!("../assets/tip.bin")
    };
    socket(s, path, frame)
}

pub fn stream(s: &Walk) -> Option<(Vec3, Vec3, f32)> {
    let q = s.quest;
    let f = q.frame as f32;
    if q.action == Action::Draw {
        let hands = include_bytes!("../assets/hand.bin");
        let offset = if q.equip >= 22 { hands.len() / 2 } else { 0 };
        let hand = socket(s, &hands[offset..], q.frame);
        let target = q.target + Vec3::Y * if q.connected { 1.43 } else { 0.03 };
        let u = ease((f + 1.) / 17.);
        return Some((
            hand,
            hand + (target - hand) * u,
            ease(f / 8.) * ease((38. - f) / 15.),
        ));
    }
    None
}

pub fn water(s: &Walk, mut add: impl FnMut(&'static str, usize, Pose)) {
    let q = s.quest;
    let t = q.water_time();
    let bead = |pos, size: f32, spin: f32| Pose {
        translation: pos,
        scale: Vec3::ONE * size.max(0.0001),
        rotation: yaw(spin) * pitch(spin * 1.73),
    };
    if let Some((a, b, v)) = stream(s) {
        let axis = (b - a).normalize_or_zero();
        let mut side = axis.cross(Vec3::Y).normalize_or_zero();
        if side.length() < 0.1 {
            side = Vec3::X
        }
        add(
            "@thread",
            0,
            Pose {
                translation: a,
                rotation: Quat::from_columns(side, side.cross(axis), -axis)
                    * Quat::from_axis_angle(Vec3::Z, t * 11.),
                scale: Vec3::new(v + 0.001, v + 0.001, (b - a).length().max(0.001)),
            },
        );
        for i in 0..28 {
            let k = i as f32;
            let u = (k * 0.613 + t * 1.6) % 1.;
            let theta = k * 2.417 + t * 9.;
            let r = v * (0.193 + 0.171 * sin(k * 2.6)) * sin(u * PI);
            let d = side * cos(theta) + axis.cross(side) * sin(theta);
            add(
                "@rain",
                i,
                bead(a + (b - a) * u + d * r, 0.019 * v * sin(u * PI), theta),
            );
        }
    }
    if q.parry > 0 {
        let u = 1. - q.surge();
        let axis = (q.hart - s.position).normalize_or_zero();
        let side = Vec3::Y.cross(axis);
        for i in 0..42 {
            let k = i as f32;
            let a = k * 2.39996;
            let r = (0.17 + 1.57 * u) * (1. + 0.34 * sin(k * 7.31));
            let outward = side * cos(a) + Vec3::Y * sin(a);
            let mut drop =
                s.position + axis * (1.15 + u * (0.37 + 0.52 * sin(k * 2.5))) + outward * r;
            drop.y = (drop.y + 1.15 + u * (0.79 + 0.65 * cos(k)) - 1.67 * u * u).max(0.032);
            add(
                "@rain",
                260 + i,
                bead(drop, (0.017 + 0.01 * sin(k)) * (1. - u), a + u * 5.),
            );
        }
    }
    if q.heal > 0 {
        for i in 0..33 {
            let phase = (i as f32 * 0.326 + t * 0.84) % 1.;
            let a = i as f32 * 2.35 + phase * 2.5;
            let pos = s.position + Vec3::new(sin(a) * 0.79, phase * 2.47, cos(a) * 0.79);
            add(
                "@bud",
                i,
                bead(pos, 0.04 * sin(phase * PI) * ease(q.heal as f32 / 22.), a),
            );
        }
    }
    if q.aimed {
        let origin = s.objective();
        let r = if q.fighting() { 1.2 } else { 0.54 };
        for i in 0..22 {
            let k = i as f32;
            let a = k * 2.4 + t * 2.7;
            let h = (t * 0.63 + k * 0.381) % 1.;
            let d = Vec3::new(
                cos(a) * r * (1. - h * 0.34),
                0.48 + 1.23 * h,
                sin(a) * r * (1. - h * 0.34),
            );
            add("@rain", i + 40, bead(origin + d, 0.018 * sin(h * PI), a));
        }
    }
    if q.fighting() && q.beat == Beat::Open {
        let rise = ease(q.clock as f32 / 16.) * ease((OPEN as f32 - q.clock as f32) / 18.);
        add(
            "@eddy",
            0,
            Pose {
                translation: q.hart,
                rotation: yaw(t * 2.69),
                scale: Vec3::new(1., rise, 1.),
            },
        );
        for i in 0..65 {
            let k = i as f32;
            let a = k * 2.39996 + t * 0.61;
            let r = 0.57 + rise * (0.42 + 0.4 * sin(k * 7.37));
            let h = 0.13 + rise * (1.56 + 1.46 * cos(k * 17.82)) + 0.135 * sin(t * 4.8 + k);
            add(
                "@rain",
                i + 80,
                bead(
                    q.hart + Vec3::new(r * cos(a), h, r * sin(a)),
                    (0.023 + 0.015 * sin(k * 2.9)) * rise,
                    a,
                ),
            );
        }
    }
    if q.flow > 0 {
        for i in 0..63 {
            let k = i as f32;
            let mut x = crate::quest::SEAL.x - (t * 3.1 + k * 3.21) % (crate::quest::SEAL.x - 4.42);
            if i < 17 && q.water() > 4.37 {
                x = q.water() + 0.93 * sin(k)
            }
            if x < q.water() || (x - s.position.x).abs() > 19. {
                continue;
            }
            let h = (t * 1.7 + k * 1.38) % 1.;
            add(
                "@rain",
                i + 180,
                bead(
                    Vec3::new(x, 0.052 + 0.16 * sin(h * PI), -1. + 0.23 * sin(k * 3.43)),
                    0.022 * sin(h * PI),
                    k + t,
                ),
            );
        }
    }
}

fn lily(s: &Walk, t: f32, add: &mut impl FnMut(&'static str, usize, Pose)) {
    use crate::skywalk::{bloom, SPRING};
    let opening = bloom(s.position);
    for tier in 0..3 {
        let k = tier as f32;
        let f = ease((opening - 0.18 * k) / 0.64);
        for j in 0..8 {
            let a = (j as f32 + 0.44 * k) * PI / 4. + 0.035 * t;
            let turn = yaw(a);
            let root =
                SPRING + Vec3::Y * (0.39 + k * 0.095) + crate::forward(-a) * (0.17 - 0.04 * k);
            let mut bud = at(
                root,
                turn * pitch(0.16 - f * (1.12 - 0.27 * k) + 0.041 * sin(2.1 * t + a)),
            );
            bud.scale = Vec3::ONE * (1.04 - 0.153 * k);
            add("@petal", tier * 8 + j, bud);
        }
    }
    let h = 0.93 + 1.16 * opening + 0.073 * sin(2.1 * t);
    let mut drop = at(SPRING + Vec3::Y * h, yaw(-0.74 * t));
    drop.scale = Vec3::ONE * (0.33 + 1.25 * opening);
    add("@dewdrop", 0, drop);
    for i in 0..27 {
        let k = i as f32;
        let u = (k * 0.38197 + t * (0.185 + k * 0.0015)) % 1.;
        let a = k * 2.39 + u * 5.2 + t * 0.56;
        let r = (1.34 - 0.95 * u) * (0.77 + 0.23 * sin(k * 0.48 + t));
        let mut spark = at(
            SPRING + Vec3::new(r * cos(a), 0.38 + u * (h + 0.58), r * sin(a)),
            yaw(a),
        );
        spark.scale =
            Vec3::ONE * (0.001 + opening * sin(u * PI) * (0.62 + 0.25 * sin(k * 8.46 + t * 3.1)));
        add("@mist", i, spark);
    }
}
