//! One set of clocks per hunter. The camera follows a single threat, but
//! sight, motion, casts and collisions apply to every hunter in the valley.
use crate::{
    forward,
    quest::*,
    realm::{self, point},
    Walk,
};
use exact_game_core::{
    math::{cos, sin, Vec3},
    Data,
};
pub const VANISH: u32 = 34;
pub const SMOKE: u32 = 98;
pub const POSTS: [(f32, f32); 22] = [
    (287., -3.),
    (292., 4.),
    (333., -51.),
    (343., -44.),
    (401., 26.),
    (481., -5.),
    (486., 3.),
    (493., -1.),
    (549., 68.),
    (578., -49.),
    (668., -4.),
    (674., 4.),
    (282., -30.),
    (298., -34.),
    (844., -2.),
    (852., 4.),
    (866., 38.),
    (877., -2.),
    (896., 1.),
    (893., -1.),
    (872., -44.),
    (933., 56.),
];
pub fn lizard(id: usize) -> bool {
    id >= 14 && id < POSTS.len()
}
pub fn style(id: usize) -> usize {
    (id - 14) % 3
}
fn mountain(id: usize) -> bool {
    POSTS[id].0 >= realm::FOOTHILLS
}
pub fn health(id: usize) -> u32 {
    if lizard(id) {
        [54, 48, 72][style(id)]
    } else if mountain(id) {
        84
    } else {
        48
    }
}
pub fn reward(i: usize) -> u32 {
    if lizard(i) {
        35
    } else if mountain(i) {
        40
    } else {
        25
    }
}
pub const NONE: u32 = POSTS.len() as u32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Hunter {
    pub at: Vec3,
    pub facing: f32,
    pub phase: f32,
    pub speed: f32,
    pub hp: u32,
    pub beat: Beat,
    pub clock: u32,
    pub run: f32,
    pub stagger: u32,
    pub recoil: Vec3,
    pub alert: u32,
    pub seen: Vec3,
    pub destination: u32,
    pub pause: u32,
    pub reverse: bool,
    pub recover: bool,
}
// The clips plant at the source rig's 1.36 scale. Convert that ground
// travel to the scale of the Ashbound before advancing either foot.
pub(crate) const SCALE: f32 = 1.53;
pub(crate) const RUN: f32 = 4.38 * SCALE / 1.36;
pub(crate) const CHARGE: f32 = 8.1;
pub(crate) const BOUND: f32 = 2.8;
pub(crate) const WALK: f32 = 2.85 * SCALE / 1.36;

impl Hunter {
    fn start(&mut self, beat: Beat) {
        self.beat = beat;
        self.clock = 0;
    }
    fn interrupt(&mut self, id: usize, beat: Beat) {
        // Once planted, keep the interrupted clip's phase for the recoil.
        // On returning to the chase the stride blends in from rest.
        if lizard(id) {
            let frame = match self.beat {
                Beat::Coil => 18. * self.clock as f32 / SWEEP as f32,
                Beat::Sweep => sweep_frame(self.clock) as f32,
                Beat::Tired if self.recover => (48 + self.clock).min(56) as f32,
                _ => 0.,
            };
            self.recover = frame > 0.;
            if self.recover {
                self.phase = frame / 56.;
            }
        }
        self.start(beat);
    }
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    pub fn visible(&self, p: Vec3) -> bool {
        (self.at - p).length_squared() < 86. * 86. && (self.alive() || self.clock < VANISH)
    }
    fn move_to(&mut self, p: Vec3) {
        self.at = realm::land(Vec3::new(p.x.max(214.), 0., p.z), 0.84);
    }
    fn follow(&mut self, goal: Vec3, pace: f32) {
        let dir = (goal - self.at).normalize_or_zero();
        let wanted = angle(dir);
        self.facing = turn(self.facing, wanted, 0.087);
        let v = forward(self.facing);
        let next = self.at + v * (pace / 60. * v.dot(dir).max(0.));
        self.move_to(next);
    }
    fn see(&self, pos: Vec3) -> bool {
        let d = pos - self.at;
        let dist = d.length_squared();
        pos.x > 210.
            && dist < if self.alert > 0 { 34. * 34. } else { 24. * 24. }
            && (dist < 7. * 7.
                || self.alert > 0
                || forward(self.facing).dot(d.normalize_or_zero()) > 0.08)
            && realm::visible(self.at + Vec3::Y * 1.86, pos + Vec3::Y * 1.26)
    }
    fn roam(&mut self, id: usize, base: Vec3) {
        if lizard(id) {
            let (dx, dz) = match id {
                16 => (1.38, 0.),
                18 | 19 => (3.4, 0.),
                20 => (15., 0.),
                _ => (5., 3.2),
            };
            let sign = if self.destination % 2 == 0 { 1. } else { -1. };
            let goal = point(base.x + sign * dx, base.z + sign * dz);
            if (self.at - goal).length() < 0.45 || self.clock > 1300 {
                self.destination = 1 - self.destination % 2;
                self.clock = 0;
            }
            if self.clock < 62 {
                self.facing = turn(self.facing, angle(goal - self.at), 0.065);
            } else {
                self.follow(goal, 1.36);
            }
            return;
        }
        let a = self.destination as f32 * 1.5707964 + id as f32 * 1.78;
        let goal = point(base.x + cos(a) * 5.8, base.z + sin(a) * 4.3);
        if (goal - self.at).length() < 0.65 || self.clock > 460 {
            self.destination = (self.destination + 1) % 4;
            self.clock = 0;
        }
        self.follow(goal, 1.58);
    }
    // Sweep the skinned wrist and talons against the traveller's vertical capsule.
    fn connects(&self, p: Vec3, q: &Quest) -> bool {
        const PATH: &[u8; 57 * 24] = include_bytes!("../assets/claw.bin");
        let joint = |frame: u32, index: usize| {
            let coord = |axis: usize| {
                let i = frame as usize * 24 + index * 12 + axis * 4;
                f32::from_le_bytes(PATH[i..i + 4].try_into().unwrap()) * SCALE
            };
            self.at
                + forward(self.facing) * coord(2)
                + Vec3::Y * coord(1)
                + crate::right(self.facing) * (coord(0) * if self.reverse { 1. } else { -1. })
        };
        let f = sweep_frame(self.clock);
        let r = 0.51 + q.veil_radius();
        for j in 0..=1 {
            let from = joint(f - 1, j) - p;
            let to = joint(f, j) - p;
            let v = to - from;
            let flat = Vec3::new(v.x, 0., v.z);
            let mut d =
                from + v * ((-from.dot(flat)) / flat.length_squared().max(0.00001)).clamp(0., 1.);
            d.y -= d.y.clamp(0.36, 1.58);
            if d.length_squared() < r * r {
                return true;
            }
        }
        false
    }
    fn blade_hits(&self, id: usize, p: Vec3, q: &Quest) -> bool {
        let tracks: [&[u8; 2 * 57 * 2 * 12]; 3] = [
            include_bytes!("../assets/fen0.bin"),
            include_bytes!("../assets/fen1.bin"),
            include_bytes!("../assets/fen2.bin"),
        ];
        let path = tracks[style(id)];
        let f = sweep_frame(self.clock) + 57 * u32::from(self.reverse);
        let d = p - self.at;
        let target = Vec3::new(
            -d.dot(crate::right(self.facing)),
            d.y,
            d.dot(forward(self.facing)),
        );
        let radius = 0.39 + q.veil_radius();
        // Sweep between adjacent hand poses. The sharpened edge starts at
        // the bronze collar, 36% of the distance from the grip to the tip.
        let sample = |i| crate::ward::sample(path, i);
        let grip = sample(2 * f - 2);
        let tip = sample(2 * f - 1);
        let travel = sample(2 * f) - grip;
        let arc = sample(2 * f + 1) - tip;
        (0..=4).any(|i| {
            let t = i as f32 * 0.25;
            let a = grip + travel * t - target;
            let edge = tip + arc * t - target - a;
            let flat = Vec3::new(edge.x, 0., edge.z);
            let u = (-a.dot(flat) / flat.length_squared().max(0.001)).clamp(0.36, 1.);
            let mut delta = a + edge * u;
            delta.y -= delta.y.clamp(0.31, 1.59);
            delta.length_squared() < radius * radius
        })
    }
    fn advance(&mut self, id: usize, p: Vec3, pacing: bool, q: &mut Quest, cues: &mut Cues) {
        if self.pause > 0 {
            self.pause -= 1;
            return;
        }
        self.clock = self.clock.saturating_add(1);
        if !self.alive() {
            if self.clock <= 16 && self.recoil != Vec3::ZERO {
                let t = self.clock as f32;
                let travel = crate::ward::ease((t + 4.) / 20.) - crate::ward::ease((t + 3.) / 20.);
                self.move_to(self.at + self.recoil * travel);
            }
            return;
        }
        let (x, z) = POSTS[id];
        let base = point(x, z);
        let dir = p - self.at;
        let gap = dir.length();
        // The ford patrol holds the way back once the rider clears the second arch.
        // Leave a close opponent engaged if the fight spills across the boundary.
        let guard_ford = matches!(id, 14 | 15) && p.x > 868. && gap > 5.;
        let sees = !guard_ford && self.see(p) && (base - p).length() < 48.;
        if sees {
            if self.alert == 0 {
                cues.push(if lizard(id) { "hiss" } else { "snarl" });
            }
            self.alert = 150;
            self.seen = p;
        } else {
            self.alert = self.alert.saturating_sub(1);
            if guard_ford || p.x < 208. || gap > 42. || (base - self.at).length() > 47. {
                self.alert = 0;
            }
        }
        // Keep the stagger planted while the two actors share a finishing beat.
        if q.finishing() && !q.landed && id as u32 == q.victim {
            self.facing = turn(self.facing, angle(dir), 0.065);
            return;
        }
        if self.stagger > 0 {
            self.stagger -= 1;
        }
        if self.alert == 0 {
            if self.beat != Beat::Roam {
                self.start(Beat::Roam);
            }
            self.roam(id, base);
            return;
        }
        if self.beat == Beat::Roam || pacing && matches!(self.beat, Beat::Paw | Beat::Coil) {
            self.start(Beat::Hunt);
        }
        let rush = self.beat == Beat::Rush;
        let mut hit = false;
        match self.beat {
            Beat::Hunt => {
                // Pace a moving horse. Commit when it stops or the rider lands.
                if pacing {
                    if gap > 2.65 {
                        self.follow(self.seen, if lizard(id) { 5.76 } else { 8.4 });
                    } else {
                        self.facing = turn(self.facing, angle(dir), 0.087);
                    }
                } else if sees
                    && gap
                        < (if lizard(id) {
                            [2.26, 1.94, 2.38][style(id)]
                        } else {
                            2.45
                        }) + q.veil_radius()
                {
                    self.reverse = !self.reverse;
                    self.recover = false;
                    self.start(Beat::Coil);
                    cues.push(if lizard(id) { "brace" } else { "lunge" });
                } else if sees
                    && !lizard(id)
                    && (5.0..11.9).contains(&gap)
                    && self.clock > 13 + (id % 3) as u32 * 11
                {
                    self.recover = false;
                    self.start(Beat::Paw);
                    cues.push("lunge");
                } else if (self.at - self.seen).length() > 0.25 {
                    if lizard(id) {
                        let flank = if id % 2 == 0 { 1. } else { -1. };
                        let offset = Vec3::new(-dir.z, 0., dir.x).normalize_or_zero()
                            * flank
                            * ((gap - 3.) * 0.52).clamp(0., 3.8);
                        let goal =
                            if sees && realm::visible(self.at + Vec3::Y, p + offset + Vec3::Y) {
                                p + offset
                            } else {
                                self.seen
                            };
                        self.follow(goal, if gap > 6. { 5.76 } else { 4.5 });
                    } else {
                        self.follow(self.seen, if gap > 7. { 9.6 } else { 6.85 });
                    }
                }
            }
            Beat::Paw => {
                if self.clock < WINDUP - 15 && sees {
                    self.facing = turn(self.facing, angle(dir), 0.079);
                    self.run = (gap - 1.42).clamp(0., 13.);
                }
                if self.clock >= WINDUP {
                    // The last launch key is the right-foot plant of the run.
                    self.phase = 0.5;
                    self.start(Beat::Rush);
                    cues.push("stone");
                }
            }
            Beat::Rush => {
                let v = forward(self.facing);
                let advance = self.run.min(RUSH_STEP);
                let prev = self.at;
                self.move_to(prev + v * advance);
                self.run -= advance;
                let near = dir - v * dir.dot(v).clamp(0., advance);
                hit = near.length() < q.clearance() + 0.52 && dir.dot(v) > 0.;
                if hit || self.run <= 0. || (prev - self.at).length() < advance * 0.52 {
                    self.start(Beat::Tired);
                }
            }
            Beat::Coil => {
                if self.clock < SWEEP - 12 && sees {
                    self.facing = turn(self.facing, angle(dir), 0.091);
                }
                if self.clock >= SWEEP {
                    self.start(Beat::Sweep);
                    cues.push(if lizard(id) { "glaive" } else { "rake" });
                }
            }
            Beat::Sweep => {
                hit = (4..=13).contains(&self.clock)
                    && if lizard(id) {
                        self.blade_hits(id, p, q)
                    } else {
                        self.connects(p, q)
                    };
                if sweep_frame(self.clock) == 48 {
                    self.recover = true;
                    self.start(Beat::Tired);
                }
            }
            Beat::Open | Beat::Tired | Beat::Break
                if self.clock
                    > match self.beat {
                        Beat::Tired if self.recover => 13,
                        Beat::Tired => 21,
                        Beat::Break => 23,
                        _ => OPEN,
                    } =>
            {
                self.start(Beat::Hunt)
            }
            _ => {}
        }
        if hit && sees {
            if q.shield > 0 {
                q.parry = PARRY;
                self.interrupt(id, Beat::Break);
                self.stagger = REBOUND;
                q.impact(0.71, if self.reverse { -1. } else { 1. });
                self.pause = 2;
                cues.push("block");
                cues.push("deflect");
            } else if q.hurt == 0 && !(q.action == Action::Step && q.frame < 19) {
                q.life = q
                    .life
                    .saturating_sub(if rush || mountain(id) && !lizard(id) {
                        3
                    } else {
                        2
                    });
                q.hurt = HURT;
                // Push along the rushing shoulder, or across the arc of the claw.
                let side = if rush {
                    forward(self.facing).dot(crate::right(q.facing))
                } else if lizard(id) {
                    -crate::right(self.facing).dot(crate::right(q.facing))
                } else if self.reverse {
                    -1.
                } else {
                    1.
                };
                q.impact(if rush { 1.18 } else { 0.96 }, side);
                self.pause = if rush { 4 } else { 3 };
                cues.push(if lizard(id) { "armor" } else { "crush" });
            }
        }
        if self.stagger > 0 {
            self.move_to(self.at - dir.normalize_or_zero() * (self.stagger as f32 * 0.006));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Notice {
    pub at: Vec3,
    pub amount: u32,
    pub xp: u32,
    pub age: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Pack {
    pub xp: u32,
    pub notices: [Notice; 10],
    next: u32,
    pub hunters: [Hunter; POSTS.len()],
    pub focus: u32,
}
impl Default for Pack {
    fn default() -> Self {
        Self {
            xp: 0,
            notices: [Notice {
                at: Vec3::ZERO,
                amount: 0,
                xp: 0,
                age: 0,
            }; 10],
            next: 0,
            hunters: std::array::from_fn(|i| {
                let (x, z) = POSTS[i];
                Hunter {
                    at: point(x, z),
                    hp: health(i),
                    facing: -1.57,
                    destination: (i % 4) as u32,
                    ..Hunter::default()
                }
            }),
            focus: NONE,
        }
    }
}
impl Pack {
    pub fn separate(&mut self, prev: Vec3, mut next: Vec3, q: &Quest) -> Vec3 {
        if next.x < 209. {
            return next;
        }
        for hunter in &mut self.hunters {
            if !hunter.alive() {
                continue;
            }
            let d = hunter.at - next;
            let gap = q.clearance();
            if d.length_squared() < gap * gap {
                let v = if d.length_squared() > 0.00001 {
                    d.normalize_or_zero()
                } else {
                    -forward(hunter.facing)
                };
                if q.shield > 0 {
                    hunter.move_to(hunter.at + v * (gap - d.length()));
                }
                if (hunter.at - next).length() < gap - 0.003 {
                    next = walkable(prev, hunter.at - v * gap);
                }
            }
        }
        next
    }
    fn damage(&mut self, p: Vec3, q: &mut Quest, arc: &[Vec3], cues: &mut Cues) -> Option<usize> {
        let cast = q.action == Action::Draw && q.frame == 18;
        let cut = q.cutting() && q.frame == q.contact_frame();
        if !(cast || cut) || q.landed {
            return None;
        }
        q.landed = true;
        if cast {
            q.target = q.cast_point(p);
            q.spring = q.target;
            q.resonance = 64;
            cues.push(if q.spell == 3 { "break" } else { "storm" });
        }
        let mut struck = None;
        let mut force = 0.0_f32;
        let mut contact = "flesh";
        for (i, h) in self.hunters.iter_mut().enumerate() {
            if !h.alive() {
                continue;
            }
            if q.finishing() && (q.victim != i as u32 || h.hp > melee_damage(h.beat)) {
                continue;
            }
            let d = h.at - p;
            let in_range = if cut {
                // Each sample spans from the traveller to the baked blade tip.
                // The longer approach distance never counts as a hit.
                arc.iter().any(|tip| {
                    let v = *tip - p;
                    let blade = Vec3::new(v.x, 0., v.z);
                    let along = (d.dot(blade) / blade.length_squared().max(0.001)).clamp(0., 1.);
                    (d - blade * along).length_squared() <= 0.75 * 0.75
                })
            } else {
                d.length() <= reach(q.spell)
                    && (h.at - q.target).length() < if q.spell == 3 { 6.25 } else { 2.72 }
            };
            if !in_range || !realm::visible(p + Vec3::Y * 1.35, h.at + Vec3::Y * 1.35) {
                continue;
            }
            if h.alert == 0 {
                h.alert = 170;
                h.seen = p;
            }
            let heavy = q.finishing() || cut && h.beat == Beat::Open || cast && q.spell == 3;
            let amount = if cast {
                if q.spell == 3 {
                    SUNBURST
                } else {
                    UPWELL
                }
            } else {
                melee_damage(h.beat)
            };
            let braced = matches!(h.beat, Beat::Rush | Beat::Sweep)
                || (h.beat == Beat::Coil && h.clock > SWEEP - 10);
            let dealt = h.hp.min(amount);
            h.hp = h.hp.saturating_sub(amount);
            let xp = if h.alive() { 0 } else { reward(i) };
            self.xp += xp;
            self.notices[self.next as usize] = Notice {
                at: h.at,
                amount: dealt,
                xp,
                age: 0,
            };
            self.next = (self.next + 1) % self.notices.len() as u32;
            force = force.max(if q.action == Action::Spin {
                1.16
            } else if q.finishing() {
                1.
            } else if heavy {
                0.80
            } else if xp > 0 {
                0.65
            } else {
                0.44
            });
            if braced {
                contact = "clash";
            } else if mountain(i) && contact != "clash" {
                contact = "armor";
            }
            if !h.alive() {
                if q.action == Action::Spin {
                    // Carry the fall along the sweep from the instant of contact.
                    let sweep = arc[arc.len() - 1] - arc[0];
                    let across = Vec3::new(sweep.x, 0., sweep.z).normalize_or_zero();
                    h.recoil = (across * 0.74 + d.normalize_or_zero()).normalize_or_zero() * 0.90;
                }
                cues.push(if lizard(i) { "fall" } else { "ash" });
            }
            h.pause = if cut && q.finishing() {
                0
            } else if heavy {
                2
            } else {
                1
            };
            if !(braced && cut && !heavy && h.alive()) {
                h.interrupt(
                    i,
                    if !h.alive() {
                        Beat::Fallen
                    } else if cast && q.spell == 1 {
                        Beat::Open
                    } else {
                        Beat::Break
                    },
                );
                h.stagger = if cast { REBOUND } else { 8 };
            }
            if struck.is_none() || i as u32 == self.focus {
                struck = Some(i);
            }
        }
        if struck.is_some() {
            q.impact(
                force,
                if q.action == Action::Swing && !q.backhand {
                    1.
                } else {
                    -1.
                },
            );
        }
        if cut {
            if struck.is_some() {
                if q.finishing() {
                    q.finisher_cooldown = 180;
                }
                q.freeze = if q.finishing() { 0 } else { 1 };
                cues.push(if q.finishing() && contact == "flesh" {
                    "crush"
                } else {
                    contact
                });
            } else {
                q.miss = 25;
            }
        }
        struck
    }
}
fn melee_damage(beat: Beat) -> u32 {
    SLASH + if beat == Beat::Open { OPEN_BONUS } else { 0 }
}

impl Walk {
    pub(crate) fn choose_finisher(&mut self, wish: Vec3) {
        let q = &self.quest;
        let p = self.position;
        let Some(h) = self.pack.hunters.get(self.pack.focus as usize) else {
            return;
        };
        let d = h.at - p;
        if !h.alive()
            || h.hp > melee_damage(h.beat)
            || q.finisher_cooldown > 0
            || q.shield > 0
            || q.aimed
            || matches!(h.beat, Beat::Rush | Beat::Sweep | Beat::Paw)
            || !(1.26..=2.24).contains(&d.length())
            || d.y.abs() > 0.22
            || forward(self.heading).dot(d.normalize_or_zero()) < 0.90
            || wish.dot(d) < -0.05
            || !realm::visible(p + Vec3::Y, h.at + Vec3::Y)
            || self.pack.hunters.iter().enumerate().any(|(i, other)| {
                i as u32 != self.pack.focus && other.alive() && (other.at - p).length() < 6.5
            })
        {
            return;
        }
        // One roll per lethal input. Replays and restores take the same branch.
        let action = match self.ticks.wrapping_mul(0x9e37_79b9) >> 29 {
            0 | 1 | 6 => Action::Spin,
            2 | 3 | 7 => Action::Finish,
            _ => return,
        };
        let mut pose = *self;
        pose.heading = angle(d);
        pose.quest.action = action;
        let hit = pose.quest.contact_frame();
        let tip = crate::ward::tip_at(&pose, hit);
        if (tip - h.at - Vec3::Y * 1.24).length() > 0.85 {
            return;
        }
        // Refuse the turn on an uphill bank or beside a trunk.
        for f in 0..=pose.quest.action_end() {
            let at = crate::ward::tip_at(&pose, f);
            if at.y < realm::ground(at.x, at.z) + 0.07 || !realm::visible(p + Vec3::Y, at) {
                return;
            }
        }
        let victim = &mut self.pack.hunters[self.pack.focus as usize];
        if victim.beat != Beat::Open {
            victim.start(Beat::Tired);
            victim.recover = false;
        }
        self.quest.action = action;
        self.quest.chain = 0;
        self.quest.victim = self.pack.focus;
    }

    pub fn resolve(&mut self, cues: &mut Cues) {
        let riding = self.riding();
        let pacing = riding
            && (self.rowan.seat < crate::ride::SWING || self.gait > 1. || self.rowan.braking);
        let p = self.position;
        let q = &mut self.quest;
        let pack = &mut self.pack;
        for note in &mut pack.notices {
            note.age = note.age.saturating_add(1);
        }
        if q.action == Action::Draw && q.connected && q.frame <= 18 {
            if let Some(h) = self.pack.hunters.get(q.victim as usize) {
                if h.alive() && realm::visible(p + Vec3::Y * 1.35, h.at + Vec3::Y * 1.35) {
                    q.target = h.at;
                }
            }
        }
        let contact = q.cutting() && q.frame == q.contact_frame() && !q.landed;
        let span = if q.finishing() { 1 } else { 3 };
        let mut tips = [Vec3::ZERO; 7];
        let arc = &mut tips[..2 * span + 1];
        if contact {
            for (i, tip) in arc.iter_mut().enumerate() {
                *tip = crate::ward::tip_at(self, self.quest.frame + i as u32 - span as u32);
            }
        }
        let impact = self.pack.damage(p, &mut self.quest, arc, cues);
        if p.x > realm::MOUTH && (contact || self.quest.resonance == 64 && self.quest.frame == 18) {
            let at = if contact {
                arc[span]
            } else {
                self.quest.spring
            };
            if realm::waterline(at).is_some() {
                self.realm.ripple(at, true);
                cues.push("splash");
            }
        }
        if contact && impact.is_none() {
            let tip = arc[span];
            if let Some(material) = realm::strike_surface(p, tip) {
                cues.push(material);
                self.quest.miss = 0;
                self.quest.impact(0.39, -1.);
            }
        }
        let q = &mut self.quest;
        let pack = &mut self.pack;
        // The lookout can warn the stair guard across the courtyard, even
        // when roots obscure their view. They still need sight to strike.
        if self.realm.alarm == 0
            && p.x > 848.
            && pack.hunters[16].alive()
            && (pack.hunters[16].see(p)
                || pack.hunters[17..20].iter().any(|h| h.alive() && h.see(p)))
        {
            self.realm.alarm = 420;
            cues.push("downbeat");
            for h in &mut pack.hunters[17..20] {
                if h.alive() && (h.at - p).length() < 42. {
                    h.seen = p;
                    h.alert = 240;
                }
            }
        }
        let mut target = NONE;
        let mut nearest = 1e6;
        for i in 0..pack.hunters.len() {
            let (others, tail) = pack.hunters.split_at_mut(i);
            let h = &mut tail[0];
            let prev = h.at;
            if lizard(i) && (p.x - h.at.x).abs() > 125. && h.alert == 0 && h.alive() {
                continue;
            }
            let life = q.life;
            if impact != Some(i) {
                h.advance(i, p, pacing, q, cues);
            }
            if lizard(i) && q.life < life && realm::waterline(p).is_some() {
                self.realm.ripple(p, true);
                cues.push("splash");
            }
            if !h.alive() {
                continue;
            }
            for other in others {
                if !other.alive() {
                    continue;
                }
                let delta = h.at - other.at;
                if delta.length_squared() < 1.72 * 1.72 {
                    let axis = if delta.length_squared() < 0.0001 {
                        Vec3::X
                    } else {
                        delta.normalize_or_zero()
                    };
                    let nudge = axis * ((1.72 - delta.length()) * 0.5);
                    h.move_to(h.at + nudge);
                    other.move_to(other.at - nudge);
                }
            }
            let delta = h.at - p;
            let gap = if riding { 1.86 } else { q.clearance() };
            if delta.length_squared() < gap * gap {
                let axis = if delta.length_squared() > 0.001 {
                    delta.normalize_or_zero()
                } else {
                    -forward(h.facing)
                };
                h.move_to(p + axis * gap);
            }
            let dist = (h.at - prev).length();
            let phase = h.phase;
            if matches!(h.beat, Beat::Roam | Beat::Hunt | Beat::Rush) {
                let stride = if lizard(i) {
                    if h.beat == Beat::Roam {
                        1.36
                    } else {
                        BOUND
                    }
                } else if h.beat == Beat::Roam {
                    WALK
                } else if h.beat == Beat::Rush {
                    CHARGE
                } else {
                    RUN
                };
                h.phase = (h.phase + dist / stride) % 1.;
                h.speed += (dist * 60. - h.speed) * 0.32;
            } else if !matches!(h.beat, Beat::Paw | Beat::Coil) {
                h.speed = 0.;
            }
            if lizard(i)
                && (h.at - p).length() < 20.
                && realm::waterline(h.at).is_some()
                && (h.phase < phase
                    || phase < 0.5 && h.phase >= 0.5
                    || h.beat == Beat::Sweep && h.clock == 7 && h.pause == 0)
            {
                self.realm.ripple(h.at, h.beat == Beat::Sweep);
                let range = (h.at - p).length();
                if range < 6. {
                    cues.push("wade");
                } else if range < 13. {
                    cues.push("distant");
                }
            }
            if h.alert == 0 {
                continue;
            }
            let distance = (h.at - p).length();
            if matches!(h.beat, Beat::Hunt | Beat::Rush)
                && dist > 0.001
                && distance < 13.
                && (h.phase < phase || phase < 0.5 && h.phase >= 0.5)
            {
                if !lizard(i) || realm::waterline(h.at).is_none() {
                    cues.push("tread");
                }
            }
            let score = distance
                - if i as u32 == pack.focus {
                    if q.cutting() {
                        6.
                    } else {
                        1.4
                    }
                } else {
                    0.
                };
            if score < nearest {
                nearest = score;
                target = i as u32;
            }
        }
        if q.life == 0 {
            self.realm.hold = 0;
            self.realm.tension = 0.;
            self.position = point(
                if p.x > realm::MOUTH {
                    784.
                } else if p.x > 437. {
                    436.
                } else {
                    204.
                },
                -1.,
            );
            self.rowan = crate::ride::Rowan::default();
            self.rowan.at = point(self.position.x + 1.6, 1.);
            self.velocity = Vec3::ZERO;
            self.gait = 0.;
            self.yaw = std::f32::consts::FRAC_PI_2;
            self.heading = self.yaw;
            self.pitch = -0.12;
            for h in &mut pack.hunters {
                h.alert = 0;
            }
            pack.focus = NONE;
            *q = Quest {
                life: MAX_LIFE,
                mana: 100.,
                retry: 180,
                hidden: q.hidden,
                steady: q.steady,
                ..Quest::default()
            };
            return;
        }
        let prev = pack.focus;
        pack.focus = target;
        if target != NONE && !riding {
            if !q.fighting() {
                q.enter(Stage::Fight);
            }
            let h = pack.hunters[target as usize];
            q.hart = h.at;
            q.facing = h.facing;
            q.beat = h.beat;
            q.run = h.run;
            q.clock = h.clock;
            q.seams = h.hp;
        } else if q.fighting() {
            if let Some(i) = impact
                .or_else(|| (prev != NONE).then_some(prev as usize))
                .filter(|&i| !pack.hunters[i].alive())
            {
                q.enter(Stage::Aftermath);
                q.hart = pack.hunters[i].at;
                q.beat = Beat::Fallen;
                q.clock = 0;
                q.queued = false;
            } else {
                q.enter(Stage::Explore);
            }
        } else if q.stage == Stage::Aftermath {
            q.clock = q.age;
            if !q.aftermath() {
                q.enter(Stage::Explore);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn opening() -> Walk {
        let mut s = Walk {
            position: point(257., -1.),
            heading: std::f32::consts::FRAC_PI_2,
            ..Walk::default()
        };
        s.pack.focus = 0;
        for h in &mut s.pack.hunters {
            h.hp = 0;
        }
        let h = &mut s.pack.hunters[0];
        h.at = point(259., -1.);
        h.hp = SLASH;
        h.beat = Beat::Break;
        s.quest.hart = h.at;
        s.quest.target = h.at;
        s.quest.stage = Stage::Fight;
        s.quest.action = Action::Swing;
        s
    }
    #[test]
    fn only_a_clear_lethal_strike_can_become_a_finisher() {
        let mut counts = [0; 3];
        for t in 0..100 {
            let mut s = opening();
            s.ticks = t;
            let mut eligible = s;
            eligible.choose_finisher(Vec3::ZERO);
            counts[match eligible.quest.action {
                Action::Swing => 0,
                Action::Finish => 1,
                Action::Spin => 2,
                a => panic!("unexpected attack {a:?}"),
            }] += 1;
            for invalid in 0..8 {
                let mut w = s;
                let h = &mut w.pack.hunters[0];
                match invalid {
                    0 => h.hp = SLASH + 1,
                    1 => h.at.x += 1.,
                    2 => h.at.y += 1.,
                    3 => h.beat = Beat::Sweep,
                    4 => w.quest.finisher_cooldown = 1,
                    5 => w.heading = 0.,
                    6 => w.quest.shield = 4,
                    _ => {
                        w.pack.hunters[1].at = point(257., 3.);
                        w.pack.hunters[1].hp = 48;
                    }
                }
                w.choose_finisher(Vec3::ZERO);
                assert_eq!(w.quest.action, Action::Swing, "case {invalid}, tick {t}");
            }
        }
        assert!(
            counts[0] >= 22 && counts[1] >= 35 && counts[2] >= 35,
            "{counts:?}"
        );
    }
    #[test]
    fn the_approach_is_not_the_contact_volume() {
        for action in [Action::Swing, Action::Finish, Action::Spin] {
            for gap in [-1.6, 3.25] {
                let mut s = opening();
                s.pack.hunters[0].at = point(s.position.x + gap, -1.);
                s.quest.action = action;
                s.quest.frame = s.quest.contact_frame();
                let mut cues = vec![];
                s.resolve(&mut cues);
                assert_eq!(s.pack.hunters[0].hp, SLASH);
                assert_eq!(s.pack.xp, 0);
                assert!(s.pack.notices.iter().all(|n| n.xp == 0));
                assert!(!cues.contains(&"ash"));
            }
        }
    }
}
