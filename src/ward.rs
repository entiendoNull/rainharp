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
pub(crate) fn sample(bytes: &[u8], frame: u32) -> Vec3 {
    let v = |index: usize| {
        let i = 12 * frame as usize + 4 * index;
        f32::from_le_bytes(bytes[i..i + 4].try_into().unwrap())
    };
    Vec3::new(v(0), v(1), v(2))
}
fn socket(s: &Walk, bytes: &[u8], frame: u32) -> Vec3 {
    traveller::placement(s).transform(sample(bytes, frame))
}
// Local +X follows the bill. Each outer wing lags its shoulder and folds
// against the body before the push off the bed of the spring.
fn herons(s: &Walk, add: &mut impl FnMut(&'static str, usize, Pose)) {
    if (s.position.x - COURT.x).abs() > 99. || s.realm.flight >= 540 {
        return;
    }
    let level = crate::realm::POOLS[0][4];
    for (i, (x, z, delay, side)) in [
        (176.2, -2.61, 0, -1.),
        (178.1, 0.82, 9, 1.),
        (180., -2.23, 18, -1.),
    ]
    .into_iter()
    .enumerate()
    {
        let t = s.realm.flight.saturating_sub(delay) as f32 / 60.;
        let u = (t - 0.16).max(0.);
        let spread = ease(t / 0.31);
        let rise = ease(u / 0.62);
        let stroke = (t - 0.1) * (13.1 - i as f32 * 0.73);
        let lift = 2.27 * u * ease(u / 0.93) + 0.075 * rise * sin(stroke - 0.83);
        let forward = u * (2.92 + 2.6 * ease(u / 2.1));
        let turn = side * (0.29 + 0.17 * ease(t / 1.7));
        let push = 0.072 * ease(t / 0.11) * ease((0.31 - t) / 0.20);
        let pos = Vec3::new(
            x + forward,
            level + 0.53 + lift - push,
            z + side * forward * 0.27,
        );
        let rot = yaw(turn)
            * Quat::from_axis_angle(
                Vec3::Z,
                0.21 * spread - 0.17 * rise + 0.043 * sin(stroke) * rise,
            );
        let size = (1. - ease((t - 6.7) / 1.9)) * (1.16 - 0.07 * i as f32);
        if size < 0.001 {
            continue;
        }
        let mut part = |name, offset, rotation| {
            add(
                name,
                i,
                Pose {
                    translation: pos + rot.rotate(offset * size),
                    rotation: rot * rotation,
                    scale: Vec3::ONE * size,
                },
            )
        };
        part("@heron", Vec3::ZERO, Quat::IDENTITY);
        part(
            "@shanks",
            Vec3::new(-0.055, -0.035, 0.),
            Quat::from_axis_angle(Vec3::Z, -1.46 * ease(u / 0.66)),
        );
        for (dir, inner, outer) in [(-1., "@wingL", "@pinionL"), (1., "@wingR", "@pinionR")] {
            let swivel = Quat::from_axis_angle(Vec3::Y, -dir * 1.41 * (1. - spread));
            let beat = 0.16 + 0.78 * sin(stroke) * (0.73 + 0.27 * ease((3. - t) / 1.8));
            let arm = swivel * pitch(-dir * (beat * spread + 0.15 * (1. - spread)));
            let joint = Vec3::new(0.032, 0.036, dir * 0.086);
            part(inner, joint, arm);
            let wrist = joint + arm.rotate(Vec3::Z * (dir * 0.485));
            let lag = spread * (0.43 * cos(stroke) + 0.11);
            let fold = Quat::from_axis_angle(Vec3::Y, dir * 2.85 * (1. - spread));
            part(outer, wrist, arm * pitch(dir * lag) * fold);
        }
    }
}

pub fn parts(s: &Walk, mut add: impl FnMut(&'static str, usize, Pose)) {
    let t = s.ticks as f32 / 60.;
    s.tack(&mut add);
    herons(s, &mut add);
    for (i, [x, z, age, power]) in s.realm.rings.into_iter().enumerate() {
        let hoof = power > 0.9;
        if power == 0. || age >= if hoof { 0.72 } else { 0.4 } {
            continue;
        }
        let Some(y) = crate::realm::waterline(Vec3::new(x, 0., z)) else {
            continue;
        };
        let count = if hoof { 48 } else { 15 };
        for j in 0..count {
            let k = (i * 48 + j) as f32;
            let a = k * 2.3999;
            let vertical = if hoof {
                2.65 + 0.86 * sin(k * 7.37)
            } else {
                1.33 + 0.57 * sin(k * 7.37)
            };
            let h = age * (vertical - 4.9 * age);
            if h < 0. {
                continue;
            }
            let radial = if hoof { 2.27 } else { 1.12 } + 0.58 * cos(k * 8.34);
            let dir = Vec3::new(cos(a), 0., sin(a));
            let outward = dir * (0.035 + radial * age);
            let mut drop = at(
                Vec3::new(x, y + h, z) + outward,
                Quat::from_axis_angle(
                    Vec3::Y.cross(dir),
                    exact_game_core::math::atan2(radial, vertical - 9.8 * age),
                ),
            );
            let size =
                (0.017 + 0.009 * cos(34.56 * k)) * power * ease((vertical / 4.9 - age) / 0.28);
            drop.scale = Vec3::new(1., 1.4 + 2.7 * ease(1. - age * 4.), 1.) * size;
            add("@spray", i * 48 + j, drop);
        }
    }
    if s.position.x < 55. && s.position.z < -17. {
        lily(s, t, &mut add);
    }
    if s.position.x < 65. {
        add(
            "@note",
            0,
            at(
                HARP + Vec3::new(0., 1.65, 0.04),
                pitch(0.082 * sin(t * 11.)),
            ),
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
    let path: &[u8] = if s.quest.action == Action::Spin {
        include_bytes!("../assets/spin.bin")
    } else if s.quest.action == Action::Finish {
        include_bytes!("../assets/finish.bin")
    } else if s.quest.backhand {
        include_bytes!("../assets/backhand.bin")
    } else {
        include_bytes!("../assets/tip.bin")
    };
    socket(s, path, frame)
}

fn palm(s: &Walk, frame: u32) -> Vec3 {
    // art/dawn.py writes two standing tracks, a hip-local track per draw
    // pose, then the hip transforms of the three looping leg clips.
    use traveller::CAST_KEYS;
    const STRIDE: u32 = 61;
    let hands = include_bytes!("../assets/hand.bin");
    const HIPS: u32 = (2 + EQUIPPED + 1) * CAST_KEYS;
    let Some(pace) = traveller::cast_pace(s) else {
        let key = frame + u32::from(s.quest.equip >= 22) * CAST_KEYS;
        return socket(s, hands, key);
    };
    let p = sample(hands, (2 + s.quest.equip) * CAST_KEYS + frame);
    let at = |i| {
        let start = HIPS + (pace as u32 * STRIDE + i) * 4;
        let hip = |j| sample(hands, start + j);
        hip(3) + hip(0) * p.x + hip(1) * p.y + hip(2) * p.z
    };
    let phase = s.stride * 60.;
    let i = phase as u32;
    let a = at(i);
    traveller::placement(s).transform(a + (at(i + 1) - a) * (phase - i as f32))
}

// A cast follows the animated palm. The two instant spells gather at
// the braced arm and the heart respectively.
pub struct Charge {
    pub tip: Vec3,
    pub bloom: f32,
    pub gather: f32,
    pub progress: f32,
    pub colour: [f32; 3],
}
pub fn charge(s: &Walk) -> Option<Charge> {
    let q = s.quest;
    if s.riding() {
        return None;
    }
    let (frame, duration, tip, spell, fade) = if q.action == Action::Draw && q.frame < 21 {
        (q.frame, 18, palm(s, q.frame), q.spell, 1.)
    } else if q.interrupted > 0 && q.frame < 6 {
        let age = q.interrupted - 1;
        (
            age,
            18,
            palm(s, age),
            q.spell,
            ease(1. - q.frame as f32 / 6.),
        )
    } else if q.shoving() && q.shield > SHIELD - 14 {
        let palms = include_bytes!("../assets/veil.bin");
        let offset = if q.equip >= 22 { palms.len() / 2 } else { 0 };
        let frame = SHIELD - q.shield;
        (frame, 10, socket(s, &palms[offset..], frame), 2, 1.)
    } else if q.heal > 60 {
        (85 - q.heal, 22, s.position + Vec3::Y * 1.32, 4, 1.)
    } else {
        return None;
    };
    let progress = ((frame as f32 + 0.4) / duration as f32).min(1.);
    let bloom =
        (progress / 0.36).min(1.) * fade * (1. - frame.saturating_sub(duration) as f32 / 3.);
    let gather = ((progress - 0.47) / 0.53).max(0.);
    let colour = match spell {
        3 => [1., 0.265, 0.038],
        2 => [0.26, 0.4, 1.],
        4 => [0.1, 1., 0.34],
        _ => [0.084, 0.73, 1.],
    };
    Some(Charge {
        tip,
        bloom,
        gather: gather * gather,
        progress,
        colour,
    })
}
pub fn stream(s: &Walk) -> Option<(Vec3, Vec3, f32)> {
    let q = s.quest;
    let f = q.frame as f32;
    if q.action == Action::Draw {
        let hand = palm(s, q.frame);
        let target = q.cast_point(s.position) + Vec3::Y * if q.connected { 1.43 } else { 0.03 };
        let u = ease((f + 1.) / 19.);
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
