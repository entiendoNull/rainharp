//! Rowan's seat, gait and steering share Rimewatch's distance clock.
use crate::{
    forward,
    quest::{self, Action},
    right,
    ward::ease,
    Walk,
};
use exact_game_core::{
    math::{cos, sin, Lerp, Pose, Quat, Vec3},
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
    pub pivot: u32,
    pub turn: f32,
    rein: f32,
    shelter: Vec3,
    pub trot: f32,
    phase: f32,
    idle: Idle,
    pub(crate) greeting: Greeting,
}
impl Rowan {
    fn inward(&self) -> f32 {
        self.heading
            + if self.left {
                70_f32.to_radians()
            } else {
                -70_f32.to_radians()
            }
    }

    pub(crate) fn transfer(
        &self,
        before: f32,
        cues: &mut quest::Cues,
    ) -> Option<(Vec3, bool, f32)> {
        let now = self.frame();
        if (before - now).abs() > 2. || now == before {
            return None;
        }
        let passed = |frame| {
            if self.mounted {
                before < frame && now >= frame
            } else {
                before > frame && now <= frame
            }
        };
        // Lead the leather recordings by their onset. The rider settles
        // at frame 79. On the way down, leave both boot contacts clear.
        let contacts: &[_] = if self.mounted {
            &[
                (10., "rustle"),
                (48., "stirrup"),
                (52., "strap"),
                (56., "rustle"),
                (75., "saddle"),
                (82., "stirrup"),
            ]
        } else {
            &[(85., "strap"), (66., "rustle"), (49., "strap")]
        };
        for &(frame, name) in contacts {
            if passed(frame) {
                cues.push(name);
            }
        }
        if !self.mounted && (passed(31.) || passed(6.)) {
            let side = if self.left { -1. } else { 1. };
            let near = passed(6.);
            let offset = right(self.inward()) * 0.072 * side - forward(self.inward()) * 0.049;
            return Some((
                self.foot + offset * if near { 1. } else { -1. },
                false,
                if near { 0.19 } else { 0.31 },
            ));
        }
        None
    }

    pub fn frame(&self) -> f32 {
        let t = self.seat as f32;
        // Hold the saddle on the way out, descend under gravity and absorb
        // the landing. The pose, root, hand sockets and foley share this clock.
        if self.mounted {
            t
        } else {
            t + 3. * ease((t - 47.) / 25.) * ease((90. - t) / 18.)
                - 3. * ease(t / 28.) * ease((50. - t) / 22.)
        }
    }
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
            pivot: 0,
            turn: 0.,
            rein: 0.,
            shelter: Vec3::ZERO,
            trot: 0.,
            phase: 0.,
            idle: Idle::default(),
            greeting: Greeting::default(),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub(crate) struct Greeting {
    wait: u32,
    spent: bool,
    cooldown: u32,
    pub stepping: bool,
    pub frame: u32,
    release: u32,
}
impl Greeting {
    const COOLDOWN: u32 = 180 * 60;
    const DURATION: u32 = 156;
    pub fn weight(self) -> f32 {
        if self.release == 0 {
            1.
        } else {
            ease(self.release as f32 / 8.)
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
struct Idle {
    rest: f32,
    elapsed: u32,
    pause: u32,
    graze: f32,
    blend: f32,
    home: Vec3,
    steps: u32,
    turn: f32,
    walk: f32,
}

impl Walk {
    pub fn idle_horse(&mut self, cues: &mut quest::Cues) {
        let riding = self.riding();
        let busy = self.quest.fighting() || self.pack.focus != crate::hunt::NONE;
        let r = &mut self.rowan;
        let a = &mut r.idle;
        // A separate clock keeps the tail and ears out of step with breathing.
        a.rest = (a.rest + 1. + 0.19 * sin(self.ticks as f32 * 0.0107)) % 720.;
        if (a.elapsed == 0 && a.blend > 0.)
            || r.approach
            || r.greeting.stepping
            || r.greeting.frame > 0
            || r.trot > 0.
            || busy
            || riding
                && (self.gait > 0.04
                    || self.velocity.length() > 0.03
                    || r.seat < SWING
                    || r.braking)
        {
            a.elapsed = 0;
            a.steps = 0;
            a.walk = (a.walk - 0.12).max(0.);
            a.blend = (a.blend - 0.065).max(0.);
            if a.blend == 0. {
                a.graze = 0.;
            }
            return;
        }
        if a.elapsed == 0 {
            a.home = r.at;
            a.pause = if riding {
                183
            } else if r.at.x < 184. {
                932
            } else if r.greeting.cooldown >= Greeting::COOLDOWN - Greeting::DURATION {
                28
            } else {
                127
            };
        }
        a.elapsed = a.elapsed.saturating_add(1);
        let muzzle = r.at + forward(r.heading) * 1.41;
        let grass = crate::realm::pasture(muzzle)
            && (crate::realm::ground(muzzle.x, muzzle.z) - r.at.y).abs() < 0.31;
        let distance = (r.at - self.position).length();
        let room = !riding && distance > 1.92 && distance < 42.;
        if a.graze > 0. {
            a.graze += 1. + 0.13 * sin(self.ticks as f32 * 0.019);
            a.blend = ease(a.graze / 22.) * ease((480. - a.graze) / 22.);
            if a.graze >= 480. {
                a.graze = 0.;
            }
            return;
        }
        let market = (a.home.x - 40.).abs() < 1.1 && (a.home.z - 1.62).abs() < 0.8;
        if a.steps > 0 || a.walk > 0. {
            if !room {
                a.steps = 0;
            }
            let step = if a.steps > 0 {
                ease(a.steps as f32 / 24.)
            } else {
                0.
            };
            a.walk += (step - a.walk).clamp(-0.08, 0.06);
            a.steps = a.steps.saturating_sub(1);
            let heading = quest::turn(r.heading, a.turn, 0.022 * a.walk);
            let goal = r.at + forward(heading) * (a.walk * 0.016);
            let next = if market {
                quest::walkable(r.at, goal)
            } else {
                crate::realm::land(goal, 0.92)
            };
            let d = (next - r.at).length();
            if (next - a.home).length() > if market { 1.12 } else { 2.7 }
                || (next - self.position).length() < 1.85
                || d > 0.024
                || !market && !crate::realm::pasture(next)
            {
                a.steps = 0;
                if room {
                    r.heading = heading;
                }
                return;
            }
            r.at = next;
            r.heading = heading;
            let old = r.phase;
            r.phase = (old + d / 1.48) % 1.;
            if (old * 4.) as i32 != (r.phase * 4.) as i32 {
                cues.push("hoof");
            }
            return;
        }
        if !grass && !(market && room) {
            return;
        }
        a.pause = a.pause.saturating_sub(1);
        if a.pause == 0 {
            let roll = sin(self.ticks as f32 * 0.811);
            if room && (market || a.elapsed < 180 || roll > 0.13) {
                let home = a.home - r.at;
                a.turn = if home.length() > 0.8 {
                    quest::angle(home)
                } else {
                    r.heading + 0.93 * roll
                };
                a.steps = if market {
                    68
                } else {
                    (123. + 31. * roll) as u32
                };
                a.pause = if market {
                    (736. + 200. * roll) as u32
                } else {
                    117
                };
            } else {
                a.graze = 1.;
                a.pause = (484. + 209. * roll) as u32;
            }
        }
    }

    pub fn horse_motion(&self) -> crate::traveller::Performance {
        let r = self.rowan;
        let a = r.idle;
        let (moving, fast) = self.horse_gait();
        let phase = self.horse_phase() * 60.;
        let speed = if self.riding() {
            self.velocity.length() / self.horse_stride()
        } else {
            r.trot / 3.45
        };
        let rest = ("courser-rest", a.rest, 1.);
        let trot = ("courser-trot", phase, speed);
        let (first, second, weight) = if r.greeting.frame > 0 {
            let t = r.greeting.frame as f32;
            let nod = ease((t - 45.) / 37.) * ease((149. - t) / 48.);
            let sample = if r.left { 32. } else { 448. };
            (
                rest,
                ("courser-graze", sample, 0.),
                0.38 * nod * r.greeting.weight(),
            )
        } else if a.blend > 0. {
            (
                if moving > 0.01 { trot } else { rest },
                ("courser-graze", a.graze, 1.),
                ease(a.blend),
            )
        } else if a.walk > 0. {
            (
                rest,
                ("courser-walk", phase, a.walk * 0.96 / 1.48),
                ease(a.walk),
            )
        } else if moving < 1. {
            (rest, trot, moving)
        } else {
            (trot, ("courser-gallop", phase, speed), fast)
        };
        crate::traveller::Performance {
            first,
            second,
            weight,
        }
    }

    // Follow the neck and poll of the same takes used by the skin.
    fn bit(&self, side: f32) -> Vec3 {
        let perf = self.horse_motion();
        let sample = |(clip, tick, _): (&str, f32, f32)| {
            let phase = tick
                / match clip {
                    "courser-rest" => 240.,
                    "courser-graze" => 480.,
                    _ => 60.,
                };
            let t = phase * TAU;
            let rot = |x: f32, y: f32| {
                Quat::from_axis_angle(Vec3::Y, y * PI / 180.)
                    * Quat::from_axis_angle(Vec3::X, x * PI / 180.)
            };
            let (shift, neck, poll) = if clip == "courser-graze" {
                let drop = ease(phase.min(1. - phase) * 5.);
                (
                    Vec3::new(0., -0.072, 0.165) * drop,
                    rot(98. * drop + 2. * cos(t * 4.), 7. * sin(t * 2.)),
                    rot(-55. * drop + 3. * drop * sin(t * 9.), 4. * sin(t * 3.)),
                )
            } else if clip == "courser-rest" {
                (
                    Vec3::ZERO,
                    rot(2. * cos(t), 5. * sin(t)),
                    rot(2.4 * sin(2. * t), 3. * sin(t + 0.4)),
                )
            } else {
                let (pace, n) = match clip {
                    "courser-walk" => (0.38, 2.),
                    "courser-trot" => (0.52, 2.),
                    _ => (1., 1.),
                };
                (
                    Vec3::ZERO,
                    rot(2. * cos(t) + pace * 5. * sin(n * t - 0.9), 1.2 * sin(t)),
                    rot(0., 0.),
                )
            };
            (shift, neck, poll)
        };
        let (offset, a, b) = sample(perf.first);
        let (next, c, d) = sample(perf.second);
        let shift = offset.lerp(next, perf.weight);
        let neck = a.lerp(c, perf.weight);
        let poll = b.lerp(d, perf.weight);
        let base = Vec3::new(0., 1.32, 0.48);
        let head = Vec3::new(0., 1.80, 1.09);
        // Rear edge of the bit ring in Rowan’s bind pose (art/bridle.py).
        let bit = Vec3::new(side * 0.079, 1.49, 1.28);
        base + shift + neck.rotate(head - base + poll.rotate(bit - head))
    }

    pub fn riding(&self) -> bool {
        self.rowan.mounted || self.rowan.seat > 0
    }
    pub fn seated(&self) -> f32 {
        ease((self.rowan.frame() - 31.) / 23.)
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
    fn step_to_rowan(&mut self, goal: Vec3, facing: f32, speed_limit: f32) -> bool {
        let r = self.rowan;
        let delta = goal - self.position;
        let dist = delta.length();
        if dist < 0.004 && (self.position - r.foot).length() < 0.004 {
            self.velocity = Vec3::ZERO;
            self.gait = 0.;
            let remaining = quest::turn(self.heading, facing, 70_f32.to_radians()) - self.heading;
            if r.pivot == 0 && remaining.abs() < 0.03 {
                self.stride = 0.;
                return true;
            } else {
                if r.pivot == 0 {
                    self.rowan.turn = remaining;
                }
                let duration = if self.rowan.turn.abs() < 0.5 { 12 } else { 16 };
                let phase = |i: u32| ease(i as f32 / duration as f32);
                self.heading += self.rowan.turn * (phase(r.pivot + 1) - phase(r.pivot));
                self.rowan.pivot = (r.pivot + 1) % duration;
            }
            return false;
        }
        let turn = if dist > 0.35 {
            quest::angle(delta)
        } else {
            facing
        };
        self.heading = quest::turn(self.heading, turn, 0.108);
        let speed = (self.gait + 0.19).min(speed_limit).min((10. * dist).sqrt());
        let step = delta.normalize_or_zero() * (speed / 60.).min(dist);
        let next = self.beside_rowan(quest::walkable(self.position, self.position + step));
        self.velocity = (next - self.position) * 60.;
        self.gait = self.velocity.length();
        self.stride = (self.stride + self.gait / 60. / crate::traveller::stride(self.gait)) % 1.;
        self.position = next;
        false
    }

    pub(crate) fn greet(&mut self, interrupted: bool, cues: &mut quest::Cues) -> bool {
        let d = self.position - self.rowan.at;
        let unavailable = !self.can_mount()
            || self.quest.aimed
            || self.quest.controls
            || self.quest.shield > 0
            || self.quest.pending > 0
            || self.quest.heal > 0
            || self.pack.focus != crate::hunt::NONE
            || self.realm.tension > 0.;
        let r = &mut self.rowan;
        let g = &mut r.greeting;
        g.cooldown = g.cooldown.saturating_sub(1);
        if d.length_squared() > 16. {
            g.spent = false;
        }
        if interrupted || unavailable || g.release > 0 {
            g.wait = 0;
            if g.stepping {
                g.stepping = false;
                if !r.approach {
                    r.pivot = 0;
                }
            }
            if g.frame > 0 {
                if unavailable && !r.approach {
                    g.frame = 0;
                    g.release = 0;
                } else if g.release == 0 {
                    g.release = 7;
                } else {
                    g.release -= 1;
                    if g.release == 0 {
                        g.frame = 0;
                    }
                }
            }
            return false;
        }
        if g.frame > 0 {
            g.frame = (g.frame + 1) % Greeting::DURATION;
            if g.frame == 53 {
                cues.push("rustle");
            }
            if g.frame == 67 {
                cues.push("exhale");
            }
            return true;
        }
        if !g.stepping {
            let along = d.dot(forward(r.heading));
            let side = d.dot(right(r.heading));
            if g.spent
                || g.cooldown > 0
                || self.gait > 0.03
                || r.idle.walk > 0.
                || !(-0.26..1.26).contains(&along)
                || !(0.64..1.21).contains(&side.abs())
            {
                g.wait = 0;
                return false;
            }
            g.wait += 1;
            // At the stirrup, leave time to walk away before the first grazing pause.
            let delay = if (self.position - r.foot).length() < 0.04 && crate::realm::pasture(r.at) {
                42
            } else {
                540
            };
            if g.wait < delay || r.idle.graze > 0. {
                return false;
            }
            // Only step up on clear, nearly level ground on the current flank.
            let goal =
                r.at + forward(r.heading) * 0.704 + right(r.heading) * (0.672 * side.signum());
            let foot = quest::walkable(self.position, goal);
            g.spent = true;
            if (foot - goal).length() > 0.075 {
                return false;
            }
            r.left = side < 0.;
            r.foot = foot;
            r.pivot = 0;
            g.stepping = true;
            g.wait = 0;
        }
        g.wait += 1;
        if g.wait > 110 {
            g.stepping = false;
            r.pivot = 0;
            return false;
        }
        let facing = r.heading + if r.left { FRAC_PI_2 } else { -FRAC_PI_2 };
        let goal = r.foot;
        if self.step_to_rowan(goal, facing, 1.28) {
            let g = &mut self.rowan.greeting;
            g.stepping = false;
            g.wait = 0;
            g.frame = 1;
            g.cooldown = Greeting::COOLDOWN;
        }
        true
    }

    pub fn ride(&mut self, interact: bool, wish: Vec3, fast: bool, walk: bool) -> bool {
        if interact && self.can_mount() {
            let left = (self.position - self.rowan.at).dot(right(self.rowan.heading)) <= 0.;
            if let Some((left, foot)) = self.flank(left).filter(|(side, _)| *side == left) {
                self.rowan.foot = foot;
                self.rowan.left = left;
                self.rowan.approach = true;
                self.rowan.pivot = 0;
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
            let dist = (goal - self.position).length();
            if self.step_to_rowan(goal, r.inward(), 2.35) {
                self.rowan.approach = false;
                self.rowan.mounted = true;
                self.position = r.foot;
                self.heading = r.heading;
                return true;
            }
            if dist > 0.04 && self.gait < 0.015 {
                self.rowan.approach = false;
                return false;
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
            let t = ease((r.frame() - 29.) / 43.);
            self.position = r.foot + (r.at - r.foot) * t;
            if r.seat == 0 {
                r.phase = self.stride;
            }
            self.heading = if r.seat == 0 { r.inward() } else { r.heading };
            return true;
        }
        // Centre Rowan on the path through either narrow gate.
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
        (ease(speed / 3.), ease((speed - 6.8) / 2.8))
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
        let breathe = (1. - moving) * (1. - self.rowan.idle.walk);
        let rest = self.ticks as f32;
        let shift = (0.007 * sin(rest * 0.019) + 0.005 * sin(rest * 0.0281)) * breathe;
        Pose {
            translation: self.rowan.at + Vec3::Y * (bounce * 1.08),
            rotation: Quat::from_axis_angle(Vec3::Y, PI - self.rowan.heading)
                * Quat::from_axis_angle(Vec3::X, tilt)
                * Quat::from_axis_angle(Vec3::Z, shift),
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
    fn hand(&self, i: u32) -> Vec3 {
        // caravan.py writes the palm centres in actor space, including
        // the loop's closing key. Sample the same clips as traveller::motion.
        let sample = |start: u32, t: f32| {
            let at = |j| crate::ward::sample(include_bytes!("../assets/reins.bin"), start + j);
            let j = t as u32;
            at(j).lerp(at(j + 1), t - j as f32)
        };
        let hand = if self.rowan.seat < SWING {
            let start = 366 + if self.rowan.left { 0 } else { 182 };
            sample(start + i * 91, self.rowan.frame())
        } else {
            let (moving, fast) = self.horse_gait();
            let phase = self.stride * 60.;
            let trot = sample(122 + i * 61, phase);
            if moving < 1. {
                let rest = sample(i * 61, (self.ticks % 240) as f32 * 0.25);
                let arc = sample(730 + i * 61, phase);
                rest.lerp(trot, moving) + arc * (4. * moving * (1. - moving))
            } else {
                trot.lerp(sample(244 + i * 61, phase), fast)
            }
        };
        self.rider_pose().transform(hand)
    }
    pub fn tack(&self, mut add: impl FnMut(&'static str, usize, Pose)) {
        if (self.rowan.at - self.position).length() > 68. {
            return;
        }
        let p = self.horse_pose();
        add("@tack", 0, p);
        let held = ease((self.rowan.frame() - 74.) / 14.);
        // Let the loop hang lower beside the neck until the rider takes up contact.
        let slack = held * (1. - self.horse_gait().0);
        for i in 0..2 {
            let sign = i as f32 * 2. - 1.;
            let bit = self.bit(sign);
            let loose = p.transform(Vec3::new(sign * 0.206, 1.428, 0.034));
            let grip = if held > 0. {
                loose.lerp(self.hand(i as u32), held)
            } else {
                loose
            };
            let lowered = ease((1.36 - bit.y) / 0.82);
            // The stroking forearm presses only the near rein down the shoulder.
            let g = self.rowan.greeting;
            let t = g.frame as f32;
            let press = if self.rowan.left == (sign > 0.) {
                ease((t - 17.) / 20.) * ease((137. - t) / 21.) * g.weight()
            } else {
                0.
            };
            let mut a = p.transform(bit);
            for j in 1..=8 {
                let v = j as f32 / 8.;
                let b = p.transform(bit).lerp(grip, v)
                    + p.rotation.rotate(
                        Vec3::new(
                            sign * (0.093 + 0.028 * slack + 0.115 * lowered - 0.054 * press),
                            -0.095 - 0.078 * slack + 0.07 * lowered - 0.135 * press,
                            0.29 * lowered,
                        ) * (1.08 * sin(v * PI)),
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_quiet_dismount_in_the_meadow_precedes_grazing() {
        let mut s = Walk::default();
        s.rowan.at = crate::realm::point(236., 10.);
        s.position = s.rowan.at;
        s.rowan.mounted = true;
        s.rowan.seat = SWING;
        let mut cues = Vec::new();
        for t in 0..425 {
            s.ticks += 1;
            let riding = s.ride(t == 0, Vec3::ZERO, false, false);
            s.greet(riding, &mut cues);
            s.idle_horse(&mut cues);
            if s.rowan.idle.graze > 0. {
                assert_eq!(s.rowan.greeting.frame, 0);
                assert_eq!(cues, ["rustle", "exhale"]);
                return;
            }
        }
        panic!("Rowan never lowered his head");
    }

    #[test]
    fn one_stroke_per_visit_from_either_flank() {
        for side in [-1., 1.] {
            let mut s = Walk::default();
            let horse = s.rowan.at;
            let foot =
                horse + right(s.rowan.heading) * (0.72 * side) - forward(s.rowan.heading) * 0.1;
            s.position = foot;
            let mut cues = Vec::new();
            s.quest.stage = quest::Stage::Fight;
            for _ in 0..660 {
                assert!(!s.greet(false, &mut cues));
            }
            s.quest.stage = quest::Stage::default();
            for tick in 0..12000 {
                let prior = s.position;
                s.greet(false, &mut cues);
                assert!((s.position - prior).length() < 0.023);
                if s.rowan.greeting.frame == 65 {
                    assert!(tick < 740);
                    assert_eq!(s.rowan.left, side < 0.);
                    assert!((forward(s.heading).dot(right(s.rowan.heading)) + side).abs() < 0.002);
                }
            }
            assert_eq!(cues, ["rustle", "exhale"]);
            s.position = horse + Vec3::X * 5.;
            s.greet(false, &mut cues);
            s.position = foot;
            for _ in 0..800 {
                s.greet(false, &mut cues);
            }
            assert_eq!(cues.len(), 4);
        }
    }

    #[test]
    fn saddle_cues_survive_held_frames_and_each_boot_lands_once() {
        for mounted in [true, false] {
            let mut r = Rowan {
                mounted,
                seat: if mounted { 0 } else { SWING },
                ..Rowan::default()
            };
            let mut cues = Vec::new();
            let mut steps = Vec::new();
            for _ in 0..SWING {
                let t = r.frame();
                assert!(r.transfer(t, &mut cues).is_none());
                if mounted {
                    r.seat += 1;
                } else {
                    r.seat -= 1;
                }
                if let Some((at, hoof, _)) = r.transfer(t, &mut cues) {
                    assert!(!hoof);
                    steps.push((at, r.frame()));
                }
            }
            if mounted {
                assert!(steps.is_empty());
                assert_eq!(
                    cues,
                    ["rustle", "stirrup", "strap", "rustle", "saddle", "stirrup"]
                );
            } else {
                assert_eq!(steps.len(), 2);
                assert!((steps[1].0 - steps[0].0).length() > 0.15);
                assert!((30.0..=31.0).contains(&steps[0].1));
                assert!((5.0..=6.0).contains(&steps[1].1));
                assert_eq!(cues, ["strap", "rustle", "strap"]);
            }
        }
    }
}
