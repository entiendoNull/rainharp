use crate::Walk;
use exact_game_core::math::{atan2, cos, sin, sqrt, Pose, Quat, Vec3};
use std::f32::consts::{PI, TAU};

fn joint(p: Vec3, rotation: Quat) -> Pose {
    Pose {
        translation: p,
        rotation,
        ..Pose::IDENTITY
    }
}
fn bend(angle: f32) -> Quat {
    Quat::from_axis_angle(Vec3::X, angle)
}
fn turn(angle: f32) -> Quat {
    Quat::from_axis_angle(Vec3::Y, angle)
}
fn roll(angle: f32) -> Quat {
    Quat::from_axis_angle(Vec3::Z, angle)
}
pub fn stride(speed: f32) -> f32 {
    1.54 + 1.46 * ((speed - 1.6) / 3.).clamp(0., 1.) + ((speed - 4.6) / 2.4).clamp(0., 1.)
}

struct Foot {
    target: Vec3,
    lift: f32,
    swing: f32,
}
fn foot(phase: f32, speed: f32, side: f32) -> Foot {
    let length = stride(speed);
    let contact = 0.73 / length;
    let air = ((phase - contact) / (1. - contact)).max(0.);
    let arc = sin(PI * air);
    let moving = (speed / 1.5).clamp(0., 1.);
    let run = (speed / 6.).min(1.);
    let sweep = if phase < contact {
        phase * length - 0.365
    } else {
        0.365 * cos(PI * air) + 0.106 * sin(2. * PI * air)
    };
    let lift = arc * arc * (0.105 + run * 0.26) * moving;
    Foot {
        target: Vec3::new(
            side * 0.10,
            0.085 + lift,
            sweep * moving + 0.053 * side * (1. - moving),
        ),
        lift,
        swing: cos(TAU * (phase - 0.5 * contact)) * moving,
    }
}
pub fn pose(s: &Walk, part: &str) -> Pose {
    let speed = s.velocity.length();
    let run = (speed / 6.).min(1.);
    let t = s.ticks as f32 / 60.;
    let root = joint(s.position, turn(-s.heading));
    let side = if part.ends_with('L') { -1. } else { 1. };
    let phase = (s.stride + if side < 0. { 0.5 } else { 0. }) % 1.;
    let ankle = foot(phase, speed, side);
    let hip_height = 0.905 - 0.046 * run + 0.022 * run * sin(2. * TAU * s.stride - 0.7);
    let sway = 0.022 * sin(TAU * s.stride) * speed.min(1.);
    let hip = Vec3::new(sway, hip_height, 0.);
    let chest = joint(
        hip,
        turn(0.172 * run * sin(TAU * s.stride - 0.8))
            * bend(-0.19 * run + 0.011 * sin(2.4 * t))
            * roll(sway),
    );
    let pose = match part {
        "body" => chest,
        "head" => chest.compose(joint(
            Vec3::new(0., 0.61, 0.),
            bend(0.086 * run + 0.031 * sin(1.47 * t)) * turn(-0.076 * sin(1.33 * t)),
        )),
        "capeL" | "capeR" => chest.compose(joint(
            Vec3::new(0., 0.454, 0.126),
            bend(-0.072 - 0.5 * run - 0.03 * sin(t * 2.7 + side) - 0.128 * run * ankle.swing)
                * roll(0.035 * side + 0.036 * sin(t * 2.2 + side * 0.4)),
        )),
        "sleeveL" | "sleeveR" | "armL" | "armR" => {
            let shoulder = chest.compose(joint(
                Vec3::new(side * 0.216, 0.423, 0.),
                bend(-0.158 - 0.33 * run - (0.23 + 0.46 * run) * ankle.swing)
                    * roll(side * (0.127 + 0.12 * run)),
            ));
            if part.starts_with("arm") {
                shoulder.compose(joint(Vec3::new(0., -0.288, 0.), bend(0.343 + 1.04 * run)))
            } else {
                shoulder
            }
        }
        "bootL" | "bootR" => joint(ankle.target, bend(-ankle.lift * 1.72)),
        _ => {
            let origin = hip + Vec3::new(side * 0.1, 0., 0.);
            let d = ankle.target - origin;
            let length = d.length().min(0.8499);
            // Solve the two rigid links in the sagittal plane, keeping the sole on its target.
            let along = (0.42 * 0.42 - 0.43 * 0.43 + length * length) / (2. * length);
            let height = sqrt((0.42 * 0.42 - along * along).max(0.));
            let angle = atan2(-d.z, -d.y);
            let thigh = joint(origin, bend(angle + atan2(height, along)));
            if part.starts_with("shin") {
                joint(
                    thigh.transform(Vec3::new(0., -0.42, 0.)),
                    bend(angle - atan2(height, length - along)),
                )
            } else {
                thigh
            }
        }
    };
    root.compose(pose)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planted_soles_hold_the_same_world_position() {
        for speed in [1.6, 4.6, 7.] {
            let mut s = Walk {
                velocity: Vec3::new(0., 0., -speed),
                ..Walk::default()
            };
            let contact = pose(&s, "bootR").translation;
            for half_tick in 1..13 {
                let distance = speed * half_tick as f32 / 120.;
                s.position.z = -distance;
                s.stride = distance / stride(speed);
                let foot = pose(&s, "bootR");
                assert!((contact - foot.translation).length() < 0.0001);
                assert!((foot.transform(Vec3::new(0., -0.085, -0.157)).y).abs() < 0.0001);
            }
        }
    }
}
