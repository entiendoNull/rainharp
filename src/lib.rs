#![forbid(unsafe_code)]
use exact_game_core::math::{atan2, cos, sin, Pose, Quat, Vec3};
use exact_game_core::*;
use exact_game_web::{Capabilities, Renderer, WebGame};
mod hud;
pub mod hunt;
pub mod market;
pub mod quest;
pub mod realm;
pub mod ride;
mod scene;
pub use scene::grade;
pub mod score;
mod skywalk;
use quest::{Action, Quest};
pub mod sound;
pub mod traveller;
pub mod ward;
pub const IDENTITY: Identity = Identity {
    logic: 0x7668_6172_7a61_6105,
    content: 0,
};
pub const SEED: u64 = 62;
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Args {
    pub paused: bool,
    pub walk_test: bool,
    pub fight_test: bool,
    pub ride_test: bool,
    pub market_test: bool,
    pub hall_test: bool,
    pub vhar: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Walk {
    pub position: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub heading: f32,
    pub stride: f32,
    pub gait: f32,
    pub ticks: u32,
    pub footfalls: u32,
    pub arm_length: f32,
    pub portrait: f32,
    pub quest: Quest,
    pub rowan: ride::Rowan,
    pub realm: realm::Realm,
    pub pack: hunt::Pack,
    pub market: market::Market,
}
pub struct TheGame;
components! {resources:[Walk]}
fn forward(yaw: f32) -> Vec3 {
    Vec3::new(sin(yaw), 0., -cos(yaw))
}
fn right(yaw: f32) -> Vec3 {
    Vec3::new(cos(yaw), 0., sin(yaw))
}
impl Walk {
    fn advance(&mut self, input: &Input, args: &Args, cues: &mut quest::Cues) {
        self.ticks = self.ticks.wrapping_add(1);
        let p = input.player(Player(0));
        let held = |name| p.held(name) as u8 as f32;
        let [x, y] = p.axis("look");
        self.yaw += x + 0.035 * (held("east") - held("west"));
        self.pitch = (self.pitch + y + 0.022 * (held("up") - held("down"))).clamp(-0.88, 0.68);
        let q = &mut self.quest;
        if x.abs() + y.abs() > 0.0001
            || ["east", "west", "up", "down"].iter().any(|key| p.held(key))
        {
            q.steer = 75;
        }
        let lock = q.fighting() || q.aftermath() && q.age < 48;
        q.focus += ((lock as u8 as f32) - q.focus) * 0.065;
        if lock
            && !q.aimed
            && q.steer == 0
            && (q.hart - self.position).length() > 1.06
            && (q.beat != quest::Beat::Rush || q.action == Action::Step)
        {
            let relative = q.hart - self.position;
            let target = quest::angle(relative) - 0.58 * ward::ease((7. - relative.length()) / 5.);
            let d = target - self.yaw;
            self.yaw += (0.061 * atan2(sin(d), cos(d))).clamp(-0.049, 0.049);
            self.pitch += (-0.061 - self.pitch) * 0.044;
        }
        let mut wish = forward(self.yaw) * (held("forward") - held("back"))
            + right(self.yaw) * (held("right") - held("left"));
        let mut speed = if p.held("walk") {
            1.6
        } else if p.held("sprint") {
            7.
        } else {
            4.6
        };
        if args.hall_test {
            wish = skywalk::tour(self);
        }
        if args.market_test {
            // Jog the length of the busiest street, turning to face the return route.
            let half = self.ticks % 900;
            let tick = half % 450;
            if self.ticks == 1 {
                self.position = Vec3::new(29., 0., -1.6);
                self.heading = std::f32::consts::FRAC_PI_2;
            }
            self.yaw = std::f32::consts::PI
                * (0.5 + (half / 450) as f32 + ward::ease((tick as f32 - 303.) / 138.));
            self.pitch = -0.08;
            wish = if (10..300).contains(&tick) {
                forward(self.yaw)
            } else {
                Vec3::ZERO
            };
        }
        if args.walk_test {
            // Repeat the same walk and return with the live simulation and camera.
            let half = self.ticks % 900;
            let tick = half % 450;
            let pan = ((tick as f32 - 260.) / 172.).clamp(0., 1.);
            self.yaw = std::f32::consts::PI * ((half / 450) as f32 + pan * pan * (3. - 2. * pan));
            self.pitch = -0.15 * (1. - cos(std::f32::consts::TAU * self.ticks as f32 / 450.)) * 0.5;
            wish = if (12..252).contains(&tick) {
                forward(self.yaw)
            } else {
                Vec3::ZERO
            };
            speed = 1.6;
        }
        let mut demo = "";
        if args.fight_test {
            if self.ticks % 1080 == 1 {
                self.pack = hunt::Pack::default();
                self.quest = Quest {
                    life: quest::MAX_LIFE,
                    mana: 100.,
                    ..Quest::default()
                };
                self.position = realm::point(hunt::POSTS[0].0 - 13., -1.);
                self.heading = std::f32::consts::FRAC_PI_2;
                self.yaw = self.heading;
            }
            demo = match self.ticks % 540 {
                131 | 337 => "shield",
                248 => "renewal",
                75 | 298 => "cast",
                168 | 202 | 259 | 362 | 397 | 433 | 468 => "primary",
                _ => "",
            };
        }
        if args.ride_test {
            // Ride the same road as the player, including the two busiest patrols.
            if self.ticks == 1 {
                self.position = realm::point(196., -1.);
                self.rowan.at = self.position;
                self.rowan.mounted = true;
                self.rowan.seat = ride::SWING;
                self.heading = self.rowan.heading;
            }
            self.yaw = std::f32::consts::FRAC_PI_2
                + std::f32::consts::PI * ward::ease((self.ticks as f32 - 2600.) / 155.);
            self.pitch = -0.10;
            wish = forward(self.yaw);
        }
        let riding = self.ride(
            p.pressed("use"),
            wish,
            args.ride_test || p.held("sprint"),
            p.held("walk"),
        );
        self.intents(input, wish, demo, cues);
        let greeting = self.greet(
            riding || wish.length_squared() > 0. || p.pressed("use") || p.pressed("cancel"),
            cues,
        );
        let inspect = if riding { 0. } else { held("portrait") };
        self.portrait += (inspect - self.portrait).clamp(-0.035, 0.035);
        if riding || greeting {
            self.resolve(cues);
            self.arm_length = self.camera_arm().4.min(self.arm_length + 0.036);
            return;
        }
        let q = self.quest;
        if q.aimed && q.action == Action::Free {
            speed *= 0.90;
        } else if q.action == Action::Draw || q.cutting() || q.shield > 0 {
            speed *= 0.51;
        }
        if q.shoving() && q.shield >= quest::SHIELD - 15 {
            let frame = (quest::SHIELD - q.shield) as f32;
            // Keep the planted feet in art/dawn.py fixed through the weight transfer.
            let travel = ward::ease((frame - 2.) / 12.) - ward::ease((frame - 3.) / 12.);
            self.velocity = q.push * (30. * travel);
            if q.shield == quest::SHIELD - 10 {
                self.quest.impact(0.39, 1.);
            }
        } else if q.finishing() {
            self.velocity = Vec3::ZERO;
        } else if q.action == Action::Step {
            self.velocity = q.dash * q.step_speed();
        } else {
            self.velocity += (wish.normalize_or_zero() * speed - self.velocity) * 0.26;
        }
        let prev = self.position;
        let mut next = prev + self.velocity * (1. / 60.);
        // Step into physical reach before contact. Manual retreat
        // and a dodge can still break the approach.
        if q.action == Action::Swing && q.fighting() && q.frame < q.contact_frame() {
            let gap = q.hart - prev;
            let remaining = q.contact_frame() - q.frame;
            if gap.length() <= quest::REACH && gap.dot(wish) >= 0. && remaining <= 13 {
                let step = ((gap.length() - 1.82) / remaining as f32).clamp(0., 0.17);
                if gap.length() >= 1.82 {
                    next = prev + gap.normalize_or_zero() * step;
                }
            }
        }
        next = quest::walkable(prev, next);
        next = self.around_residents(next);
        next = self.beside_rowan(next);
        next = self.pack.separate(prev, next, &self.quest);
        self.velocity = (next - prev) * 60.;
        self.velocity.y = 0.;
        self.position = next;
        let moved = (next - prev).length();
        self.gait += (moved * 60. - self.gait) * 0.24;
        if moved < 0.0001 && self.gait < 0.03 {
            self.gait = 0.;
            // Far from the origin, a one-ULP step survives damping indefinitely.
            self.velocity = Vec3::ZERO;
        }
        if moved > 0.0001 {
            let facing = if wish.length_squared() > 0.05 {
                wish
            } else {
                self.velocity
            };
            if !(q.action == Action::Draw || q.cutting() || q.shield > 0)
                && !q.aimed
                && !(q.fighting() && q.action == Action::Step)
            {
                self.heading = quest::turn(self.heading, quest::angle(facing), 0.29);
            }
            let step = traveller::stride(self.gait);
            self.stride = (self.stride + moved / step) % 1.;
        }
        if q.aimed
            || (q.action == Action::Draw || q.cutting() || q.shield > 0)
            || (q.fighting() && q.action == Action::Step)
        {
            let at = if q.shoving() {
                next + q.push
            } else if q.action == Action::Draw || q.finishing() {
                q.target
            } else if q.cutting() {
                q.hart
            } else {
                self.objective()
            };
            self.heading = quest::turn(self.heading, quest::angle(at - next), 0.29);
        }
        self.resolve(cues);
        self.quest.frame_duel(self.position, self.yaw);
        self.arm_length = self.camera_arm().4.min(self.arm_length + 0.036);
    }
    // Settle nearer the saddle on approach, then open out into daylight.
    fn ford(&self) -> f32 {
        if self.quest.steady || !self.rowan.mounted {
            return 0.;
        }
        let d = (self.position.x - quest::COURT.x).abs();
        self.seated() * ward::ease((22. - d) / 15.) * ward::ease(self.gait / 8.)
    }
    fn camera_arm(&self) -> (Vec3, Vec3, Vec3, Vec3, f32) {
        let q = self.quest;
        let close = q.focus * (1. - self.portrait);
        // Keep the full approach lane in sight when several guards close at once.
        let basin = ward::ease((self.position.x - realm::MOUTH) / 40.);
        let a = q.accent() * close * (1. - 0.79 * basin);
        let relative = q.hart - self.position;
        // Approach from the shoulder. Only swing round the midpoint when
        // both actors fit, and never write the cinematic angle into movement.
        let dodge = if q.action == Action::Step && !q.steady {
            sin(std::f32::consts::PI * q.frame as f32 / 24.)
        } else {
            0.
        };
        let recoil = if q.steady || q.finishing() {
            0.
        } else {
            ward::ease(1. - ward::contact(self) / 14.)
        };
        let push = a * q.finish_push();
        let overhead = if q.action == Action::Finish { push } else { 0. };
        let turn = push - overhead;
        let angle = self.yaw - a * 1.41 + 0.54 * overhead + 0.68 * turn;
        let dir = forward(angle) * 3.;
        let slope = if self.position.x > 184. {
            let a = self.position + dir;
            let b = self.position - dir;
            ((realm::ground(a.x, a.z) - realm::ground(b.x, b.z)) / 6.).clamp(-0.49, 0.42)
        } else {
            skywalk::incline(self.position, forward(angle))
        };
        // Raise the boom over an intervening horse as the rider steps off.
        // Taper across both ends of the barrel and leave targeting alone.
        let mut cover = 0_f32;
        let to_horse = self.rowan.at - self.position;
        if to_horse.length_squared() < 52. && !q.aimed {
            for along in [-0.74, 0., 0.88] {
                let d = to_horse + forward(self.rowan.heading) * along;
                let depth = -d.dot(forward(angle));
                let gap = (d.dot(right(angle)) - 0.18 * depth).abs();
                let cross = ward::ease((1.38 - gap) / 1.08)
                    * ward::ease((5.65 - depth) / 1.42)
                    * ward::ease((depth - 0.18) / 1.6);
                cover = cover.max(cross);
            }
        }
        let lift = cover * (1. - self.seated()) * (1. - close) * (1. - self.portrait);
        // Lift the view over the grass and leave the kneeling pose above the belt.
        let finish = if q.finishing() {
            a * ward::ease(q.pose_frame() / 20.)
                * ward::ease(
                    (q.action_end().min(q.contact_frame() + 34) as f32 - q.pose_frame()) / 19.,
                )
        } else {
            0.
        };
        let overlook = ward::ease((self.position.x - 755.) / 23.)
            * ward::ease((836. - self.position.x) / 33.)
            * ward::ease((dir.x - 1.6) / 1.4);
        let pitch = (self.pitch + overlook * (0.092 + 0.067 * self.seated() - 0.72 * slope)
            - 0.40 * lift
            - 0.05236
            - self.seated() * 0.093
            + 0.73 * slope)
            * (1. - a)
            + 0.111 * a
            - 0.36 * finish
            + 0.13 * push;
        let line = forward(angle) * cos(pitch) + Vec3::Y * sin(pitch);
        let side = right(angle);
        let seat = self.seated();
        // Follow the raised hands, then keep the crouch clear of the belt.
        let hands = overhead
            * ward::ease((q.pose_frame() - 23.) / 13.)
            * ward::ease((48. - q.pose_frame()) / 10.);
        // Give the backswing room above the hero during the leap.
        let leap = turn
            * ward::ease((q.pose_frame() - 13.) / 10.)
            * ward::ease((40. - q.pose_frame()) / 10.);
        // Keep the near blade and both flanking guards in frame during a melee.
        let court = basin * close * (1. - a);
        let height = 1.95 + 0.46 * leap + 0.36 * court + 0.35 * seat
            - 0.31 * self.ford()
            - 0.574 * close
            - 0.08 * a
            - 0.15 * finish;
        let pivot =
            self.position + Vec3::Y * (height + 0.39 * push + 0.21 * overhead + 0.28 * hands);
        let shoulder = 0.80 + 0.17 * close - 0.95 * a - turn - 0.10 * overhead;
        let arm = side * shoulder + relative * (0.49 * a)
            - line
                * (4.5 + 0.92 * court + 2.7 * seat - 1.28 * self.ford() - 0.94 * close
                    + 0.32 * dodge
                    + 0.37 * recoil
                    + 0.28 * a
                    + 0.38 * finish
                    + 0.16 * overhead
                    + 0.82 * leap);
        let mut len = 1f32;
        let h = Vec3::new(arm.x, 0., arm.z);
        let distance = h.length();
        let obstacles = [
            (-7.2, -1., 3.3, 18.),
            (8., 5., 2.8, 18.),
            (-2.55, -3.35, 0.96, 1.5),
            (34., -7.37, 0.41, 4.),
            (48., -7.37, 0.41, 4.),
            (34., 5.37, 0.41, 4.),
            (48., 5.37, 0.41, 4.),
            (40., 5.16, 2.42, 4.3),
            (4.37, -3.38, 1.05, 3.9),
            (56., -3.54, 0.42, 5.),
            (56., 1.54, 0.42, 5.),
            (28., -3.54, 0.42, 5.),
            (28., 1.54, 0.42, 5.),
            (18., -7.9, 2.1, 14.),
            (18., 5.9, 2.1, 14.),
            (-18.7, -14., 3.64, 10.),
            (-12., -36., 4.1, 14.),
            (-6.9, -36.8, 2.1, 12.4),
            (0.93, -32.47, 1.56, 16.),
            (14.86, -33.02, 1.5, 16.),
            (14.2, -20., 3.55, 11.),
            (26.5, -37., 4.3, 16.),
            (29., -32., 3.6, 17.),
            (7., -57., 3.22, 20.),
        ];
        let gallery = (0..12).filter_map(|i| {
            if self.position.z > -34. {
                return None;
            }
            let a = (i as f32 + 0.5) * std::f32::consts::TAU / 12.;
            (sin(a) >= -0.84).then(|| (7. + 7.88 * cos(a), -47.4 - 7.88 * sin(a), 0.38, 17.4))
        });
        for (x, z, radius, height) in obstacles.into_iter().chain(gallery) {
            let origin = self.position - Vec3::new(x, self.position.y, z);
            let along = -origin.dot(h) / distance;
            let nearest = along.clamp(0., distance);
            let gap = (origin + h * (nearest / distance)).length() - radius;
            // Keep the near plane clear. Soften the approach to a tangent before
            // the line intersects, and let the camera pass above the kiln.
            let lowest = pivot.y + arm.y.min(0.) * ((along + radius) / distance).clamp(0., 1.);
            // A slim post passing beside the player needs much less clearance
            // than a tree. Fade in as it crosses behind the shoulder.
            let margin = if radius <= 0.5 { 0.39 } else { 1.2 };
            let clearance = gap
                .max(4. * (lowest - height))
                .max(margin * (1. - along / 1.55));
            if clearance >= margin {
                continue;
            }
            let inset = (radius * radius - (gap + radius) * (gap + radius))
                .max(0.)
                .sqrt();
            let contact = ((nearest - inset.max(0.35)) / distance).clamp(0.13, 1.);
            let u = (clearance / margin).clamp(0., 1.);
            len = len.min(contact + (1. - contact) * u * u * (3. - 2. * u));
        }
        if self.position.x > 184. {
            for &[x, z, r, high] in realm::COVER {
                let base = Vec3::new(x, 0., z);
                let delta = base - Vec3::new(pivot.x, 0., pivot.z);
                if delta.length_squared() > (distance + r + 1.) * (distance + r + 1.) {
                    continue;
                }
                let f = (delta.dot(h) / h.length_squared()).clamp(0., 1.);
                let edge = (delta - h * f).length() - r;
                if edge < 0.7 && pivot.y + arm.y * f < realm::ground(x, z) + high + 0.3 {
                    // On the summit the trunk centre lies beyond the end of the boom.
                    // Intersect the actual ray with the trunk before clamping to the arm.
                    let along = if x > realm::MOUTH {
                        delta.dot(h) / h.length_squared()
                    } else {
                        f
                    };
                    let offset = delta - h * along;
                    let k = (along
                        - ((r * r - offset.length_squared()).max(0.).sqrt() + 0.18) / distance)
                        .clamp(0.18, 1.);
                    len = len.min(k + (1. - k) * ward::ease(edge / 0.7));
                }
            }
        }
        if self.position.x > realm::MOUTH {
            // Trace the near plane under lintels. The camera already follows ground height.
            for i in 1..=36 {
                let t = i as f32 / 36.;
                if t > len {
                    break;
                }
                let eye = pivot + arm * t;
                if realm::under_roof(eye) {
                    len = (t - 1. / 36.).max(0.10);
                    break;
                }
            }
        }
        (pivot, arm, side, line, len)
    }
    fn horse_portrait(&self) -> (Vec3, f32) {
        let neck = self.rowan.at + forward(self.rowan.heading) * 0.92;
        let gap = neck - self.position;
        let pair = ward::ease((2.12 - gap.length()) / 1.17) * (1. - self.seated());
        (gap, pair)
    }
    pub fn field_of_view(&self) -> f32 {
        let q = self.quest;
        let zoom = if q.steady || q.steer > 0 {
            0.
        } else {
            let aim = ward::ease(q.zoom);
            let recoil = if q.finishing() {
                0.
            } else {
                ward::ease(1. - ward::contact(self) / 12.)
            };
            (0.085 + 0.223 * q.finish_push()) * q.accent() + 0.115 * aim
                - 0.067 * recoil
                - 0.045 * q.surge()
        };
        let impulse = q.kick()
            * (0.068 - 0.108 * ward::ease((q.jolt as f32 - 10.) / 7.))
            * if q.finishing() { 0.45 } else { 1. };
        let close = 0.31 - 0.15 * self.horse_portrait().1;
        0.96 - impulse - close * ward::ease(self.portrait) - zoom * (1. - self.portrait)
    }
    pub fn camera(&self) -> Camera {
        let (pivot, arm, mut side, mut line, limit) = self.camera_arm();
        let kick = self.quest.kick() * (1. - self.portrait);
        if kick > 0. {
            let time = (quest::KICK - self.quest.jolt) as f32;
            let up = side.cross(line);
            let struck = self.quest.hurt > 30;
            let lateral = self.quest.direction
                * if struck {
                    0.027 * cos(time * 0.35)
                } else {
                    0.012 * cos(time * 0.91)
                };
            let pitch = if struck {
                0.029 * cos(time * 0.39)
            } else {
                0.018 * cos(time * 1.35)
            };
            line = (line + (side * lateral + up * pitch) * kick * kick).normalize_or_zero();
            side = line.cross(Vec3::Y).normalize_or_zero();
        }
        let len = self.arm_length.min(limit);
        let mut eye = pivot + arm * len;
        eye.y = eye.y.max(self.position.y + 0.45) + 0.4 * (1. - len);
        // A wall shortens the boom. Keep the head on the left of the
        // frame as the view closes in, without changing the player's aim.
        let squeeze = ward::ease((2.35 - (arm * len).length()) / 1.75) * (1. - self.portrait);
        if squeeze > 0. {
            eye.y += (self.position.y + 1.79 + arm.y * len - eye.y) * squeeze;
            eye += side * ((0.39 - arm.dot(side) * len).max(0.) * squeeze);
        }
        let close = self.portrait * self.portrait * (3. - 2. * self.portrait);
        let focus = self.position + Vec3::Y * (1.665 + 0.8 * self.seated());
        // Widen the portrait near the mane, keeping player-controlled orbit.
        let (gap, pair) = self.horse_portrait();
        let focus = focus + (gap * 0.49 - Vec3::Y * 0.42) * pair;
        let portrait = focus - line * (4.5 * len).min(0.92 + 3.02 * pair);
        eye += (portrait - eye) * close;
        if eye.x > 184. {
            eye.y = eye.y.max(realm::ground(eye.x, eye.z) + 0.68);
        }
        Camera::new(
            Pose {
                translation: eye,
                rotation: Quat::from_columns(side, side.cross(line), -line),
                ..Pose::IDENTITY
            },
            Lens::perspective(self.field_of_view(), 0.07),
        )
    }
}
impl Game for TheGame {
    type Args = Args;
    fn registration() -> Registration {
        Registration::new()
            .hz(60)
            .pause("paused")
            .list(list())
            .list(exact_game_render_core::list())
            .list(exact_game_3d::list())
            .list(exact_game_2d::hud_list())
            .list(exact_game_3d::effects_list())
            .list(exact_game_3d::animation_list())
            .list(exact_game_clips::list())
            .list(exact_game_3d::lamp_list())
            .list(exact_game_3d::local_shadow_list())
            .list(exact_game_post::list())
            .list(exact_game_post::grade_list())
            .list(exact_game_post::tone_map_list())
            .list(exact_game_post::ao_list())
            .list(exact_game_post::contact_shadows_list())
            .list(exact_game_post::bloom_list())
            .list(scene::list())
            .list(exact_game_audio::list())
    }
    fn setup(w: &mut World, args: &Args) {
        let mut start = Walk {
            quest: Quest {
                life: quest::MAX_LIFE,
                mana: 100.,
                ..Quest::default()
            },
            arm_length: 1.,
            ..Walk::default()
        };
        if args.vhar {
            start.position = realm::point(766., -1.);
            start.yaw = std::f32::consts::FRAC_PI_2;
            start.heading = start.yaw;
            start.pitch = -0.04;
            start.realm.region = 2;
            start.rowan.at = realm::point(767., 1.);
        }
        w.insert_resource(start);
    }
    fn tick(w: &mut World, input: &Input, args: &Args) {
        let mut step = None;
        let mut cues = Vec::new();
        let ticks;
        let basin;
        {
            let mut s = w.resource_mut::<Walk>();
            let before = s.stride;
            let prior = s.rowan.frame();
            s.advance(input, args, &mut cues);
            s.make_room(&mut cues);
            s.idle_horse(&mut cues);
            s.walk_market();
            let x = s.position.x;
            basin = x > realm::MOUTH;
            let danger = s.quest.fighting() || s.pack.focus != hunt::NONE;
            if danger && !basin && s.realm.hold == 0 && s.realm.tension < 0.25 {
                cues.push("downbeat");
            }
            s.realm.update(x, danger);
            let pos = s.position;
            let velocity = s.velocity;
            s.realm.flush_herons(pos, velocity, &mut cues);
            // Resolve this tick’s alerts before letting the hand leave the grip.
            if !s.keep_drawn() && s.quest.action == Action::Free && !s.quest.shoving() {
                s.quest.equip = s.quest.equip.saturating_sub(1);
            }
            ticks = s.ticks;
            let crossed = |phase| {
                if before > s.stride {
                    phase > before || phase <= s.stride
                } else {
                    phase > before && phase <= s.stride
                }
            };
            let mut footprint = s.rowan.transfer(prior, &mut cues);
            if s.rowan.mounted && s.rowan.seat == ride::SWING && s.gait > 0.4 {
                // In the gallop the hind pair land first. The trot is diagonal.
                let phases = if s.gait > 7.5 {
                    [0.39, 0.53, 0., 0.14]
                } else {
                    [0., 0.5, 0.5, 0.]
                };
                if let Some(leg) = phases.iter().position(|&t| crossed(t)) {
                    let at = s.rowan.at
                        + forward(s.rowan.heading) * if leg < 2 { 1.19 } else { -0.17 }
                        + right(s.rowan.heading) * if leg % 2 == 0 { -0.21 } else { 0.21 };
                    footprint = Some((at, true, 0.12 + 0.078 * ward::ease(s.gait / 11.)));
                }
            } else if !s.riding() && s.quest.shoving() {
                if s.quest.shield == quest::SHIELD - 10 {
                    footprint = Some((s.position + s.quest.push * 0.30, false, 0.22));
                }
            } else if !s.riding() && (crossed(0.) || crossed(0.5)) {
                footprint = Some((traveller::footfall(&s), false, 0.165));
            }
            if let Some((at, hoof, volume)) = footprint {
                step = Some(s.footstep(at, hoof, volume));
            }
            if cues.contains(&"hoof") {
                let at = s.rowan.at;
                let gain = 0.13 / (1. + 0.16 * (at - s.position).length());
                let (name, volume, variation) = s.footstep(at, true, gain);
                step = step.or(Some((name, volume, variation)));
            }
        }
        // Several attackers can connect on one tick. Play coincident samples
        // once and leave headroom for overlapping impacts.
        for (i, &name) in cues.iter().enumerate() {
            if cues[..i].contains(&name) {
                continue;
            }
            if name == "hoof" {
                continue;
            }
            let gain = match name {
                "whirl" => {
                    sound::cue(w, &format!("cleave{}", ticks % 3), 0.55, 0.79);
                    continue;
                }
                "splash" | "wade" | "distant" => {
                    let level = match name {
                        "splash" => 0.32,
                        "wade" if !cues.contains(&"splash") => 0.14,
                        "distant" if !cues.contains(&"wade") && !cues.contains(&"splash") => 0.048,
                        _ => continue,
                    };
                    sound::variant(w, "splash", level, ticks);
                    continue;
                }
                "brace" | "glaive" | "hiss" | "fall" => {
                    let level = match name {
                        "brace" => 0.20,
                        "glaive" => 0.35,
                        "hiss" => 0.23,
                        _ => 0.28,
                    };
                    sound::variant(w, name, level, ticks);
                    continue;
                }
                "storm" | "break" if basin => 0.37,
                "gather" | "ward" if basin => 0.30,
                "deflect" if basin => 0.21,
                "storm" | "break" => 0.64,
                "ash" => 0.31,
                "gather" | "ward" => 0.57,
                "deflect" => 0.32,
                "exhale" => 0.26,
                "wings" => 0.32,
                "stone" => 0.32,
                "downbeat" if basin => 0.30,
                "downbeat" => 0.41,
                "strap" | "saddle" | "stirrup" | "rustle" => {
                    let level = match name {
                        "saddle" => 0.23,
                        "strap" => 0.16,
                        "rustle" => 0.08,
                        _ => 0.15,
                    };
                    sound::variant(w, name, level, ticks);
                    continue;
                }
                "flesh" | "armor" | "wood" | "rock" | "clash" | "block" | "crush" | "rake"
                | "slash" | "cleave" | "tread" | "snarl" | "lunge" => {
                    let level = match name {
                        "snarl" => 0.25,
                        "lunge" => 0.33,
                        "tread" => 0.17,
                        "rake" | "slash" => 0.34,
                        "cleave" => 0.46,
                        "block" => 0.48,
                        "crush" => 0.55,
                        _ => 0.52,
                    };
                    sound::variant(w, name, if basin { level * 0.72 } else { level }, ticks);
                    continue;
                }
                _ => 0.48,
            };
            sound::cue(w, name, gain, 1.);
        }
        if let Some((name, gain, n)) = step {
            sound::variant(w, &name, gain, n);
        }
    }
    fn present(read: &Read, p: &mut Present, _: &Settings) {
        p.global(|out| scene::place(out, &read.resource::<Walk>()));
        p.global(|out| {
            let s = read.resource::<Walk>();
            scene::moving(out, &s);
            sound::ambience(&s, out);
        });
    }
    fn view(read: &Read, view: &mut ViewTick) {
        let s = read.resource::<Walk>();
        view.camera(s.camera());
        grade(view, &s, true);
        hud::draw(&s, view);
    }
}
impl WebGame for TheGame {
    fn renderer(c: Capabilities, g: u32, l: u64) -> Renderer {
        Renderer::for_post(c, g, l)
    }
    fn producers(r: &mut Renderer) {
        scene::register(r);
    }
    fn identity() -> Identity {
        IDENTITY
    }
}
#[cfg(target_arch = "wasm32")]
exact_game_web::export!(TheGame);
#[cfg(not(target_arch = "wasm32"))]
pub fn bindings() -> exact_game_native::Bindings {
    let mut b = exact_game_native::Bindings::new();
    for (id, digit) in quest::BELT
        .into_iter()
        .zip(["Digit1", "Digit2", "Digit3", "Digit4"])
    {
        b.bind_action(Player(0), quest::ABILITIES[id], digit)
            .unwrap();
    }
    for (a, k) in [
        ("use", "KeyE"),
        ("cancel", "Escape"),
        ("cast", "KeyF"),
        ("dodge", "KeyQ"),
        ("shield", "KeyR"),
        ("primary", "MouseLeft"),
        ("primary", "KeyJ"),
        ("shield", "MouseRight"),
        ("dodge", "Space"),
        ("aim", "KeyK"),
        ("hide", "KeyP"),
        ("steady", "KeyV"),
        ("help", "KeyH"),
        ("forward", "KeyW"),
        ("back", "KeyS"),
        ("left", "KeyA"),
        ("right", "KeyD"),
        ("walk", "KeyX"),
        ("portrait", "KeyC"),
        ("sprint", "ShiftLeft"),
        ("east", "ArrowRight"),
        ("west", "ArrowLeft"),
        ("up", "ArrowUp"),
        ("down", "ArrowDown"),
    ] {
        b.bind_action(Player(0), a, k).unwrap();
    }
    b.bind_axis(
        Player(0),
        "look",
        "PointerMotion",
        exact_game_input::AxisConfig::new(0., 0.0035).unwrap(),
    )
    .unwrap();
    b
}
