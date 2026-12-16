//! Rowan's seat, gait and steering share Rimewatch's distance clock.
use crate::{
    forward,
    quest::{self, Action},
    right,
    ward::ease,
    Walk,
};
use exact_game_core::{
    math::{cos, sin, Pose, Quat, Vec3},
    Data,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
pub const SWING: u32 = 42;
const LIMIT: f32 = quest::RETREAT - 4.3;
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Rowan {
    pub at: Vec3,
    pub heading: f32,
    pub mounted: bool,
    pub seat: u32,
    foot: Vec3,
    rein: f32,
}
impl Default for Rowan {
    fn default() -> Self {
        Self {
            at: Vec3::new(40., 0., 1.62),
            heading: FRAC_PI_2,
            mounted: false,
            seat: 0,
            foot: Vec3::ZERO,
            rein: 0.,
        }
    }
}
impl Walk {
    pub fn riding(&self) -> bool {
        self.rowan.mounted || self.rowan.seat > 0
    }
    pub fn seated(&self) -> f32 {
        ease((self.rowan.seat as f32 / SWING as f32 - 0.20) / 0.80)
    }
    pub fn can_mount(&self) -> bool {
        !self.riding()
            && !self.quest.fighting()
            && self.quest.equip == 0
            && self.quest.action == Action::Free
            && (self.position - self.rowan.at).length() < 3.68
    }
    fn dismount(&mut self) {
        let r = &mut self.rowan;
        let side = right(r.heading);
        let mut foot = r.at;
        for dir in [-side, side, -forward(r.heading) * 1.6] {
            let at = quest::walkable(r.at, r.at + dir * 1.14);
            if (at - r.at).length() > 1.01 {
                foot = at;
                break;
            }
        }
        r.foot = foot;
        r.mounted = false;
        self.velocity = Vec3::ZERO;
        self.gait = 0.;
        r.rein = 0.;
    }
    pub fn ride(&mut self, interact: bool, wish: Vec3, fast: bool, walk: bool) -> bool {
        if interact && self.can_mount() {
            self.rowan.mounted = true;
            self.rowan.foot = self.position;
            self.gait = 0.;
            self.velocity = Vec3::ZERO;
            self.stride = 0.;
        } else if interact && self.rowan.seat == SWING {
            self.dismount();
        }
        if !self.riding() {
            return false;
        }
        let r = &mut self.rowan;
        if r.seat < SWING || !r.mounted {
            r.seat = if r.mounted { r.seat + 1 } else { r.seat - 1 };
            let u = r.seat as f32 / SWING as f32;
            let step = r.at + (r.foot - r.at).normalize_or_zero() * 0.76;
            self.position =
                r.foot + (step - r.foot) * ease(u * 2.7) + (r.at - step) * ease((u - 0.32) / 0.68);
            self.heading = quest::turn(self.heading, r.heading, 0.23);
            return true;
        }
        // Come alongside the channel as Rowan approaches either narrow gate.
        let mut wish = wish.normalize_or_zero();
        if wish.x.abs() > 0.97
            && ((46.0..62.0).contains(&r.at.x) || (r.at.x > 153. && wish.x > 0.))
            && (r.at.z + 1.).abs() < 3.75
        {
            wish.z += (-1. - r.at.z) * 0.27;
        }
        let mut steer = 0.;
        if wish.length_squared() > 0.05 {
            let rate = 0.105 - 0.064 * ease((self.gait - 1.) / 10.);
            let heading = quest::turn(r.heading, quest::angle(wish), rate);
            steer = (heading - r.heading) / rate;
            r.heading = heading;
        }
        r.rein += (steer - r.rein) * 0.16;
        let dir = forward(r.heading);
        let goal = if walk {
            2.6
        } else if fast {
            11.6
        } else {
            5.85
        };
        let speed = self.velocity.length();
        let wanted = goal * dir.dot(wish.normalize_or_zero()).max(0.);
        let distance = if dir.x > 0. {
            LIMIT - r.at.x
        } else {
            r.at.x - 30.3
        };
        let safe = (distance.max(0.) * 32.).sqrt().max(1.45);
        let pace = speed + (wanted.min(safe) - speed).clamp(-0.29, 0.146);
        let mut at = quest::walkable(r.at, r.at + dir * (pace / 60.));
        let stop = at.x > LIMIT || at.x < 30.3;
        at.x = at.x.clamp(30.3, LIMIT);
        let delta = at - r.at;
        self.position = at;
        r.at = at;
        self.heading = r.heading;
        self.velocity = delta * 60.;
        self.gait += (self.velocity.length() - self.gait) * 0.24;
        self.stride = (self.stride + delta.length() / self.horse_stride()) % 1.;
        if stop {
            self.dismount();
        }
        true
    }
    pub fn horse_stride(&self) -> f32 {
        3.45 + 2.25 * ease((self.gait - 6.) / 4.)
    }
    pub fn horse_gait(&self) -> (f32, f32) {
        let speed = if self.rowan.mounted { self.gait } else { 0. };
        (ease(speed / 3.), ease((speed - 6.) / 4.))
    }
    pub fn horse_pose(&self) -> Pose {
        let t = self.stride * TAU;
        let (moving, fast) = self.horse_gait();
        let mix = |a: f32, b: f32| moving * (a + (b - a) * fast);
        let tilt = mix(0.013 * sin(t), 0.061 * sin(t - 1.3823));
        let bounce = mix(
            -0.056 - 0.038 * cos(2. * t - 1.94779),
            -0.058 + 0.068 * cos(t - 5.5292),
        );
        Pose {
            translation: self.rowan.at + Vec3::Y * (bounce * 1.08),
            rotation: Quat::from_axis_angle(Vec3::Y, PI - self.rowan.heading)
                * Quat::from_axis_angle(Vec3::X, tilt),
            scale: Vec3::splat(1.08),
        }
    }
    pub fn rider_pose(&self) -> Pose {
        let u = self.seated();
        let horse = self.horse_pose();
        let lift = horse.rotation.rotate(Vec3::Y * (1.734 - 0.9265));
        Pose {
            translation: self.position
                + (horse.translation - self.rowan.at + lift) * u
                + Vec3::Y * (0.17 * sin(u * PI)),
            rotation: horse.rotation
                * Quat::from_axis_angle(Vec3::Z, 0.13 * self.rowan.rein * ease(self.gait / 6.)),
            scale: Vec3::splat(1.09),
        }
    }
    pub fn tack(&self, mut add: impl FnMut(&'static str, usize, Pose)) {
        if (self.rowan.at - self.position).length() > 68. {
            return;
        }
        let p = self.horse_pose();
        add("@tack", 0, p);
        let t = self.stride * TAU;
        let (moving, fast) = self.horse_gait();
        let nod = sin((2. - fast) * t - 0.9);
        let slack = self.seated();
        for i in 0..2 {
            let sign = i as f32 * 2. - 1.;
            let bit = Vec3::new(
                sign * 0.112,
                1.486 - moving * (0.03 * cos(t) + 0.068 * nod),
                1.311,
            );
            let held = Vec3::new(
                sign * 0.144,
                1.808 - 0.04 * moving * nod,
                0.30 + moving * (0.02 + 0.05 * fast),
            );
            let grip = held * slack + Vec3::new(sign * 0.206, 1.428, 0.034) * (1. - slack);
            let mut a = p.transform(bit);
            for j in 1..=8 {
                let v = j as f32 / 8.;
                let b = p.transform(
                    bit + (grip - bit) * v + Vec3::new(sign * 0.093, -0.095, 0.) * sin(v * PI),
                );
                let axis = (b - a).normalize_or_zero();
                let side = axis.cross(Vec3::Y).normalize_or_zero();
                add(
                    "@rein",
                    8 * i + j,
                    Pose {
                        translation: a,
                        rotation: Quat::from_columns(side, side.cross(axis), -axis),
                        scale: Vec3::new(1., 1., (b - a).length()),
                    },
                );
                a = b;
            }
        }
    }
}
