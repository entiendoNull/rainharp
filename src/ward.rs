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
pub fn keeper(s: &Walk) -> Pose {
    let t = s.ticks as f32 / 60.;
    let d = s.position - KEEPER;
    let look = 2.18 + 0.38 * sin(t * 0.49);
    let diff = angle(d) - look;
    let a = look + atan_diff(diff) * ease((4.7 - d.length()) / 2.);
    Pose {
        scale: Vec3::new(0.94, 0.986 + 0.003 * sin(t * 2.7), 0.94),
        ..at(KEEPER, yaw(a))
    }
}
fn atan_diff(d: f32) -> f32 {
    exact_game_core::math::atan2(sin(d), cos(d))
}
pub fn staff(s: &Walk) -> Pose {
    let f = s.quest.frame;
    let bytes = include_bytes!("../assets/hand.bin");
    let v = |index: usize| {
        let i = 12 * f as usize + 4 * index;
        f32::from_le_bytes(bytes[i..i + 4].try_into().unwrap())
    };
    let t = f as f32;
    let a = ease((t - 5.) / 15.);
    let direction = yaw(1.38 - 3.1 * a) * pitch(0.61 - 0.95 * a);
    let mut pose = traveller::placement(s).compose(at(Vec3::new(v(0), v(1), v(2)), direction));
    pose.scale = pose.scale * (0.001 + ease(t / 6.) * ease((34. - t) / 9.));
    pose
}
pub fn parts(s: &Walk, mut add: impl FnMut(&'static str, usize, Pose)) {
    let q = s.quest;
    let t = s.ticks as f32 / 60.;
    add("@keeper", 0, keeper(s));
    let mut lock = at(
        SEAL + Vec3::Y * (2.71 + 0.065 * sin(t * 1.61)),
        yaw(t * 0.44),
    );
    lock.scale = Vec3::ONE * (1. - 0.997 * ease(q.flow as f32 / 63.));
    add("@lock", 0, lock);
    if q.action == Action::Swing {
        add("@rod", 0, staff(s))
    }
    if q.playing() || (q.stage == Stage::Trail && q.age < 95) {
        let v = if q.playing() {
            1.
        } else {
            ease((95. - q.age as f32) / 28.)
        };
        let mut a = at(
            HARP + Vec3::new(0., 1.65, 0.04),
            pitch(0.082 * sin(t * 11.)),
        );
        a.scale = Vec3::ONE * v;
        add("@note", 0, a);
    }
    if !q.fighting() && !q.released() {
        return;
    }
    let f = q.clock as f32;
    let mut p = q.hart;
    let mut face = q.facing;
    let mut tilt = 0.;
    let mut head = 0.038 * cos(t * 2.7);
    let mut swing = 0.044 * sin(t * 2.);
    let mut paw = 0.;
    let mut stride = 0.;
    let mut scale = 1.;
    let mut lean = 0.;
    match q.beat {
        Beat::Rise => {
            let u = ease(f / 65.);
            p.y -= 2.2 * (1. - u);
            head -= 0.66 * (1. - u);
            tilt = 0.22 * sin(PI * u);
            swing -= 0.52 * (1. - u);
        }
        Beat::Paw => {
            let u = ease(f / 36.);
            head -= 0.82 * u;
            tilt -= 0.1 * u;
            paw = (sin(f * 0.178).max(0.) * ease((76. - f) / 15.)) * 0.73;
            swing += 0.115 * sin(f * 0.33) * paw;
        }
        Beat::Rush => {
            head -= 0.87;
            tilt -= 0.071;
            stride = 1.;
            lean = sin(f * 0.305);
            p.y += 0.21 * lean.abs();
            swing += 0.069 * lean;
        }
        Beat::Coil => {
            let u = ease(f / 48.);
            swing -= 1.09 * u;
            head -= 0.36 * u;
            tilt -= 0.12 * u;
            paw = u * 0.61;
        }
        Beat::Sweep => {
            swing += -1.09 + 2.55 * ease(f / 14.);
            head -= 0.43;
            tilt -= 0.13;
            paw = 0.61 * (1. - ease(f / 13.));
        }
        Beat::Tired => {
            head -= 0.88 + 0.066 * sin(t * 5.);
            tilt -= 0.12;
        }
        Beat::Open => {
            head += -0.88 + 1.14 * ease(f / 28.);
            tilt += 0.1 * sin(f * 0.09);
            swing += 0.21 * sin(f * 0.12);
        }
        Beat::Break | Beat::Leap => {
            let release = q.beat == Beat::Leap;
            let tick = if release {
                (f - 3.).max(0.) * 0.36 + (f - 35.).max(0.) * 0.64
            } else {
                f
            };
            let bounce = sin(PI * (tick / 42.).min(1.));
            tilt += 0.295 * bounce;
            head += bounce * 0.27 + 0.15 * cos(tick * 0.26);
            swing += 0.33 * sin(tick * 0.37) * bounce;
            paw = 0.8 * bounce;
            if release {
                let u = ease((tick - 26.) / 36.);
                let a = atan_diff(-0.49 - face);
                face += a * u;
                let run = (tick - 42.).max(0.);
                stride = ease(run / 12.);
                lean = sin(run * 0.18);
                p += crate::forward(face) * (run * stride * 0.209);
                p.y += (0.61 + 0.62 * lean) * stride;
                scale = 1. - 0.999 * ease((run - 44.) / 30.);
            }
        }
    }
    let body = Pose {
        scale: Vec3::ONE * scale,
        ..at(
            p + Vec3::Y * (1.416 * scale + 0.019 * sin(t * 3.1)),
            yaw(face) * pitch(tilt),
        )
    };
    add("@hart", 0, body);
    let neck = body.compose(at(Vec3::new(0., 0.162, -0.654), yaw(swing) * pitch(head)));
    add("@neck", 0, neck);
    add(
        "@brow",
        0,
        neck.compose(at(
            Vec3::new(0., 0.735, -0.39),
            pitch(-0.41 * head) * yaw(-0.23 * swing),
        )),
    );
    for k in 0..4 {
        let front = k < 2;
        let x = if k % 2 == 0 { -0.235 } else { 0.235 };
        let z = if front { -0.553 } else { 0.69 };
        let wave = if k % 2 == 0 {
            lean
        } else {
            sin(f * 0.305 + 0.64)
        };
        let lift = if k == 0 { paw } else { 0. };
        let bend = wave * stride * (if front { 0.79 } else { -0.7 }) + lift;
        let thigh = body.compose(at(Vec3::new(x, 0., z), pitch(-tilt - bend)));
        let knee = Vec3::new(0., -0.641, if front { 0.074 } else { -0.16 });
        let ankle = thigh.compose(at(
            knee,
            pitch(bend * 0.73 + lift * 0.86 + stride * (if front { 0.61 } else { -0.54 })),
        ));
        add(if front { "@fore" } else { "@hind" }, k, thigh);
        add(if front { "@shin" } else { "@hock" }, k, ankle);
    }
}

pub fn contact(s: &Walk) -> f32 {
    let q = s.quest;
    if q.released() || (q.fighting() && q.beat == Beat::Break) {
        if q.released() {
            (q.clock as f32 - 3.).max(0.) * 0.6
        } else {
            q.clock as f32
        }
    } else {
        200.
    }
}
pub fn stream(s: &Walk) -> Option<(Vec3, Vec3, f32)> {
    let q = s.quest;
    let f = q.frame as f32;
    let hand = s.position
        + crate::right(s.heading) * 0.24
        + crate::forward(s.heading) * 0.43
        + Vec3::Y * 1.39;
    if q.action == Action::Draw {
        let target = q.target + Vec3::Y * if q.connected { 1.43 } else { 0.03 };
        let u = ease((f + 1.) / 17.);
        return Some((
            hand,
            hand + (target - hand) * u,
            ease(f / 8.) * ease((38. - f) / 15.),
        ));
    }
    if q.action == Action::Swing && (7..=24).contains(&q.frame) {
        let tip = staff(s).transform(Vec3::new(0., 0., -1.24));
        let target = q.hart + Vec3::Y * 1.44;
        if (target - tip).length() <= 5.4 {
            return Some((
                tip,
                tip + (target - tip) * ease((f - 6.) / 8.),
                ease((f - 6.) / 6.) * ease((25. - f) / 11.),
            ));
        }
    }
    None
}

pub fn water(s: &Walk, mut add: impl FnMut(&'static str, usize, Pose)) {
    let q = s.quest;
    let t = s.ticks as f32 / 60.;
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
    if q.aimed || (q.stage == Stage::Lesson && s.cast_range()) {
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
    let timer = contact(s);
    if q.fighting() && q.beat == Beat::Open || timer < 58. {
        let rise = if timer < 58. {
            1.
        } else {
            ease(q.clock as f32 / 31.)
        };
        let v = ease(1. - timer.min(58.) / 58.);
        let scatter = if timer < 58. { 1. - v } else { 0. };
        let weight = if timer < 58. {
            1. - ease(timer / 18.)
        } else {
            rise * ease((260. - q.clock as f32) / 23.)
        };
        if weight > 0. {
            add(
                "@eddy",
                0,
                Pose {
                    translation: q.hart,
                    rotation: yaw(t * 2.69),
                    scale: Vec3::new(1. + scatter, weight, 1. + scatter),
                },
            );
        }
        for i in 0..84 {
            let k = i as f32;
            let a = k * 2.39996 + t * 0.61;
            let r =
                0.57 + rise * (0.42 + 0.4 * sin(k * 7.37)) + scatter * (1.2 + 1.09 * sin(k * 1.3));
            let h = (0.13
                + rise * (1.56 + 1.46 * cos(k * 17.82))
                + 0.135 * sin(t * 4.8 + k)
                + scatter * (2.5 + sin(k * 3.1))
                - scatter * scatter * 6.2)
                .max(0.036);
            let d = Vec3::new(r * cos(a), h, r * sin(a));
            add(
                "@rain",
                i + 80,
                bead(
                    q.hart + d,
                    (0.023 + 0.015 * sin(k * 2.9)) * rise * (1. - scatter),
                    a,
                ),
            );
        }
    }
    if timer < 51. {
        let u = timer / 51.;
        for i in 0..25 {
            let k = i as f32;
            let r = 0.35 + u * (2.23 + 1.23 * sin(k));
            let h = (1.34 + 0.42 * sin(k * 4.) + u * (4.4 + 3.1 * cos(k * 3.42)) - u * u * 8.)
                .max(0.04);
            let a = k * 2.399;
            add(
                "@shed",
                i,
                bead(
                    q.hart + Vec3::new(r * cos(a), h, r * sin(a)),
                    (0.84 + 0.33 * sin(k)) * (1. - ease(u)),
                    k + u * 7.,
                ),
            );
        }
    }
    if q.flow > 0 {
        for i in 0..63 {
            let k = i as f32;
            let mut x = 47. - (t * 3.1 + k * 0.793) % 42.58;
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
