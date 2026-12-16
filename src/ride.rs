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
pub const SWING: u32 = 90;
const LIMIT: f32 = crate::realm::END;
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Rowan {
    pub at: Vec3,
    pub heading: f32,
    pub mounted: bool,
    pub seat: u32,
    foot: Vec3,
    pub left: bool,
    pub approach: bool,
    pub braking: bool,
    rein: f32,
    shelter: Vec3,
    pub trot: f32,
    phase: f32,
}
impl Default for Rowan {
    fn default() -> Self {
        Self {
            at: Vec3::new(40., 0., 1.62),
            heading: FRAC_PI_2,
            mounted: false,
            seat: 0,
            foot: Vec3::ZERO,
            left: true,
            approach: false,
            braking: false,
            rein: 0.,
            shelter: Vec3::ZERO,
            trot: 0.,
            phase: 0.,
        }
    }
}
impl Walk {
    pub fn riding(&self) -> bool {
        self.rowan.mounted || self.rowan.seat > 0
    }
    pub fn seated(&self) -> f32 {
        ease((self.rowan.seat as f32 - 31.) / 23.)
    }
    pub fn can_mount(&self) -> bool {
        !self.riding()
            && !self.rowan.approach
            && self.rowan.trot < 0.01
            && !self.quest.fighting()
            && self.quest.equip == 0
            && self.quest.action == Action::Free
            && (self.position - self.rowan.at).length() < 3.68
    }
    // A capsule under the neck and barrel lets the traveller round either end.
    pub fn beside_rowan(&self, next: Vec3) -> Vec3 {
        let r = self.rowan;
        let d = next - r.at;
        if d.length_squared() > 4.41 || r.trot > 0. {
            return next;
        }
        let dir = forward(r.heading);
        let closest = r.at + dir * d.dot(dir).clamp(-0.88, 1.10);
        let v = Vec3::new(next.x - closest.x, 0., next.z - closest.z);
        if v.length_squared() >= 0.66 * 0.66 {
            return next;
        }
        let n = if v.length_squared() > 0.00001 {
            v.normalize_or_zero()
        } else {
            right(r.heading)
        };
        quest::walkable(self.position, closest + n * 0.66)
    }
    fn flank(&self, preferred: bool) -> Option<(bool, Vec3)> {
        let r = self.rowan;
        for left in [preferred, !preferred] {
            let at = r.at + right(r.heading) * if left { -0.72 } else { 0.72 }
                - forward(r.heading) * 0.1;
            let foot = quest::walkable(r.at, at);
            if (at - foot).length() < 0.34
                && self
                    .pack
                    .hunters
                    .iter()
                    .all(|h| !h.alive() || (h.at - foot).length() > 1.35)
            {
                return Some((left, foot));
            }
        }
        None
    }
    fn dismount(&mut self) {
        if let Some((left, foot)) = self.flank(self.rowan.left) {
            self.rowan.left = left;
            self.rowan.foot = foot;
            self.rowan.mounted = false;
            self.velocity = Vec3::ZERO;
            self.gait = 0.;
            self.rowan.rein = 0.;
        }
        self.rowan.braking = false;
    }
    pub fn ride(&mut self, interact: bool, wish: Vec3, fast: bool, walk: bool) -> bool {
        if interact && self.can_mount() {
            let left = (self.position - self.rowan.at).dot(right(self.rowan.heading)) <= 0.;
            if let Some((left, foot)) = self.flank(left).filter(|(side, _)| *side == left) {
                self.rowan.foot = foot;
                self.rowan.left = left;
                self.rowan.approach = true;
            }
        } else if interact && self.rowan.seat == SWING {
            self.rowan.braking = true;
        }
        if self.rowan.approach {
            if self.quest.fighting() {
                self.rowan.approach = false;
                return false;
            }
            let r = self.rowan;
            let side = right(r.heading) * if r.left { -1. } else { 1. };
            let rel = self.position - r.at;
            let along = rel.dot(forward(r.heading));
            // Walk around the nose or tail before turning toward the stirrup.
            let goal = if rel.dot(side) < 0.68 && along.abs() > 0.85 {
                r.at + forward(r.heading) * along + side * 0.76
            } else {
                r.foot
            };
            let delta = goal - self.position;
            let dist = delta.length();
            let turn = if dist > 0.38 {
                quest::angle(delta)
            } else {
                r.heading
            };
            self.heading = quest::turn(self.heading, turn, 0.153);
            let speed = (self.gait + 0.19).min(2.35).min((10. * dist).sqrt());
            let step = delta.normalize_or_zero() * (speed / 60.).min(dist);
            let next = self.beside_rowan(quest::walkable(self.position, self.position + step));
            self.velocity = (next - self.position) * 60.;
            self.gait = self.velocity.length();
            self.stride =
                (self.stride + self.gait / 60. / crate::traveller::stride(self.gait)) % 1.;
            self.position = next;
            if dist > 0.04 && self.gait < 0.015 {
                self.rowan.approach = false;
                return false;
            }
            if (r.foot - self.position).length() < 0.004
                && dist < 0.004
                && forward(self.heading).dot(forward(r.heading)) > 0.999
            {
                self.rowan.approach = false;
                self.rowan.mounted = true;
                self.position = r.foot;
                self.heading = r.heading;
                self.gait = 0.;
                self.stride = 0.;
                self.velocity = Vec3::ZERO;
            }
            return true;
        }
        if !self.riding() {
            return false;
        }
        if self.rowan.braking && self.velocity.length() < 0.14 && self.gait < 0.32 {
            self.dismount();
        }
        let r = &mut self.rowan;
        if r.seat < SWING || !r.mounted {
            r.seat = if r.mounted { r.seat + 1 } else { r.seat - 1 };
            let t = ease((r.seat as f32 - 29.) / 43.);
            self.position = r.foot + (r.at - r.foot) * t;
            if r.seat == 0 {
                r.phase = self.stride;
            }
            self.heading = r.heading;
            return true;
        }
        // Come alongside the channel as Rowan approaches either narrow gate.
        let mut wish = if r.braking {
            Vec3::ZERO
        } else {
            wish.normalize_or_zero()
        };
        if wish.x.abs() > 0.97
            && ((46.0..62.0).contains(&r.at.x) || (r.at.x > 153. && r.at.x < 206.))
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
        let candidate = r.at + dir * (pace / 60.);
        let mut at = if candidate.x > 184. {
            crate::realm::land(candidate, 0.79)
        } else {
            quest::walkable(r.at, candidate)
        };
        let stop = at.x < 30.3;
        at.x = at.x.clamp(30.3, LIMIT);
        let delta = at - r.at;
        self.position = at;
        r.at = at;
        self.heading = r.heading;
        self.velocity = Vec3::new(delta.x, 0., delta.z) * 60.;
        self.gait += (self.velocity.length() - self.gait) * 0.24;
        self.stride = (self.stride + delta.length() / self.horse_stride()) % 1.;
        if stop {
            self.rowan.braking = true;
        }
        true
    }
    // Give the rider space to fight. Rowan goes to the empty flank, then waits.
    pub fn make_room(&mut self, cues: &mut quest::Cues) {
        if self.riding() || self.rowan.approach {
            return;
        }
        let r = &mut self.rowan;
        if r.trot == 0. && self.quest.fighting() && (r.at - self.position).length() < 3. {
            let away = right(r.heading) * if r.left { 1. } else { -1. };
            r.shelter = crate::realm::land(r.at + away * 9. + forward(r.heading) * 2., 1.);
            r.trot = 0.01;
        }
        if r.trot == 0. {
            return;
        }
        let d = r.shelter - r.at;
        r.heading = quest::turn(r.heading, quest::angle(d), 0.065);
        let wanted = (d.length() * 6.).sqrt().min(4.5)
            * forward(r.heading).dot(d.normalize_or_zero()).max(0.18);
        r.trot += (wanted - r.trot).clamp(-0.15, 0.12);
        let at = crate::realm::land(r.at + forward(r.heading) * (r.trot / 60.), 0.86);
        let step = (at - r.at).length();
        let phase = r.phase;
        r.phase = (phase + step / 3.45) % 1.;
        if r.phase < phase || phase < 0.5 && r.phase >= 0.5 {
            cues.push("hoof");
        }
        r.at = at;
        if d.length() < 0.18 || step < 0.0004 {
            r.trot = 0.;
        }
    }
    pub fn horse_phase(&self) -> f32 {
        if self.riding() {
            self.stride
        } else {
            self.rowan.phase
        }
    }
    pub fn horse_stride(&self) -> f32 {
        3.45 + 2.25 * ease((self.gait - 6.) / 4.)
    }
    pub fn horse_gait(&self) -> (f32, f32) {
        let speed = if self.rowan.seat == SWING {
            self.gait
        } else {
            self.rowan.trot
        };
        (ease(speed / 3.), ease((speed - 6.) / 4.))
    }
    pub fn horse_pose(&self) -> Pose {
        let t = self.horse_phase() * TAU;
        let (moving, fast) = self.horse_gait();
        let mix = |a: f32, b: f32| moving * (a + (b - a) * fast);
        let dir = forward(self.rowan.heading) * 0.90;
        let y = |v: Vec3| crate::realm::ground(v.x, v.z);
        let grade =
            exact_game_core::math::atan2(y(self.rowan.at - dir) - y(self.rowan.at + dir), 1.8);
        let tilt = grade.clamp(-0.39, 0.39) + mix(0.013 * sin(t), 0.061 * sin(t - 1.3823));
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
        let lift = horse.rotation.rotate(Vec3::Y * 0.8075);
        Pose {
            translation: self.position + (horse.translation - self.rowan.at + lift) * u,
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
        let t = self.horse_phase() * TAU;
        let (moving, fast) = self.horse_gait();
        let nod = sin((2. - fast) * t - 0.9);
        let slack = ease((self.rowan.seat as f32 - 63.) / 26.);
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
