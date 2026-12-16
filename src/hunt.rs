//! One set of clocks per Ashbound. The camera follows a single threat, but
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
pub const POSTS: [(f32, f32); 12] = [
    (259., -3.),
    (264., 4.),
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
];
pub fn health(id: usize) -> u32 {
    if id < 5 {
        3
    } else {
        4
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
    pub alert: u32,
    pub seen: Vec3,
    pub destination: u32,
}
impl Hunter {
    fn start(&mut self, beat: Beat) {
        self.beat = beat;
        self.clock = 0;
    }
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    pub fn visible(&self, p: Vec3) -> bool {
        (self.at - p).length_squared() < 86. * 86. && (self.alive() || self.clock < 55)
    }
    fn move_to(&mut self, p: Vec3) {
        self.at = realm::land(Vec3::new(p.x.max(214.), 0., p.z), 0.84);
    }
    fn follow(&mut self, goal: Vec3, pace: f32) {
        let dir = (goal - self.at).normalize_or_zero();
        let wanted = angle(dir);
        self.facing = turn(self.facing, wanted, 0.065);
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
        let a = self.destination as f32 * 1.5707964 + id as f32 * 1.78;
        let goal = point(base.x + cos(a) * 5.8, base.z + sin(a) * 4.3);
        if (goal - self.at).length() < 0.65 || self.clock > 460 {
            self.destination = (self.destination + 1) % 4;
            self.clock = 0;
        }
        self.follow(goal, 1.58);
    }
    fn advance(&mut self, id: usize, p: Vec3, riding: bool, q: &mut Quest, cues: &mut Cues) {
        self.clock = self.clock.saturating_add(1);
        if !self.alive() {
            return;
        }
        let (x, z) = POSTS[id];
        let base = point(x, z);
        let dir = p - self.at;
        let gap = dir.length();
        let sees = self.see(p) && (base - p).length() < 48.;
        if sees {
            if self.alert == 0 && !riding {
                cues.push("scrape");
            }
            self.alert = 150;
            self.seen = p;
        } else {
            self.alert = self.alert.saturating_sub(1);
            if p.x < 208. || gap > 42. || (base - self.at).length() > 47. {
                self.alert = 0;
            }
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
        if self.beat == Beat::Roam {
            self.start(Beat::Hunt);
        }
        let mut hit = false;
        match self.beat {
            Beat::Hunt => {
                if sees && gap < 3.19 {
                    self.start(Beat::Coil);
                    cues.push("scrape");
                } else if sees
                    && (5.0..11.9).contains(&gap)
                    && self.clock > 24 + (id % 3) as u32 * 22
                {
                    self.start(Beat::Paw);
                    cues.push("scrape");
                } else if (self.at - self.seen).length() > 0.25 {
                    self.follow(self.seen, if gap > 7. { 5.38 } else { 3.52 });
                }
            }
            Beat::Paw => {
                if self.clock < WINDUP - 23 && sees {
                    self.facing = turn(self.facing, angle(dir), 0.079);
                    self.run = (gap - 1.42).clamp(0., 13.);
                }
                if self.clock >= WINDUP {
                    self.start(Beat::Rush);
                    cues.push("stone");
                }
            }
            Beat::Rush => {
                let v = forward(self.facing);
                let advance = self.run.min(0.246);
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
                if self.clock < SWEEP - 21 && sees {
                    self.facing = turn(self.facing, angle(dir), 0.091);
                }
                if self.clock >= SWEEP {
                    self.start(Beat::Sweep);
                    cues.push("slip");
                }
            }
            Beat::Sweep => {
                hit = (5..=12).contains(&self.clock)
                    && gap < 3.65
                    && dir.dot(forward(self.facing)) > 0.;
                if self.clock >= 25 {
                    self.start(Beat::Tired);
                }
            }
            Beat::Open | Beat::Tired | Beat::Break
                if self.clock
                    > match self.beat {
                        Beat::Tired => 68,
                        Beat::Break => 36,
                        _ => 76,
                    } =>
            {
                self.start(Beat::Hunt)
            }
            _ => {}
        }
        if hit && sees {
            if q.shield > 0 {
                q.parry = PARRY;
                self.start(Beat::Break);
                self.stagger = REBOUND;
                cues.push("deflect");
            } else if q.hurt == 0 && !(q.action == Action::Step && q.frame < 19) {
                q.life = q.life.saturating_sub(1);
                q.hurt = 64;
                cues.push("thud");
            }
        }
        if self.stagger > 0 {
            self.move_to(self.at - dir.normalize_or_zero() * (self.stagger as f32 * 0.006));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Pack {
    pub hunters: [Hunter; POSTS.len()],
    pub focus: u32,
}
impl Default for Pack {
    fn default() -> Self {
        Self {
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
    fn damage(&mut self, p: Vec3, q: &mut Quest, cues: &mut Cues) -> Option<usize> {
        let cast = q.action == Action::Draw && q.frame == 18;
        let cut = q.cutting() && q.frame == q.contact_frame();
        if !(cast || cut) {
            return None;
        }
        if cast {
            q.spring = q.target;
            q.resonance = 64;
            cues.push(if q.spell == 3 { "break" } else { "storm" });
        }
        let mut struck = None;
        for (i, h) in self.hunters.iter_mut().enumerate() {
            if !h.alive() {
                continue;
            }
            let d = h.at - p;
            let in_range = if cut {
                d.length() < REACH
                    && (i as u32 == self.focus
                        || d.normalize_or_zero()
                            .dot((q.target - p).normalize_or_zero())
                            > 0.46)
            } else {
                (h.at - q.target).length() < if q.spell == 3 { 6.25 } else { 2.72 }
            };
            if !in_range || !realm::visible(p + Vec3::Y * 1.35, h.at + Vec3::Y * 1.35) {
                continue;
            }
            if h.alert == 0 {
                h.alert = 170;
                h.seen = p;
            }
            let amount = if q.action == Action::Finish
                || cut && h.beat == Beat::Open
                || cast && q.spell == 3
            {
                2
            } else {
                1
            };
            h.hp = h.hp.saturating_sub(amount);
            h.start(if !h.alive() {
                Beat::Leap
            } else if cast && q.spell == 1 {
                Beat::Open
            } else {
                Beat::Break
            });
            h.stagger = if cast { REBOUND } else { 8 };
            if struck.is_none() || i as u32 == self.focus {
                struck = Some(i);
            }
        }
        if let Some(i) = struck {
            if cut || !self.hunters[i].alive() {
                cues.push(if !self.hunters[i].alive() {
                    "release"
                } else {
                    "break"
                });
            }
        } else if cut {
            q.miss = 25;
        }
        struck
    }
}
impl Walk {
    pub fn resolve(&mut self, cues: &mut Cues) {
        let riding = self.riding();
        let p = self.position;
        let q = &mut self.quest;
        let pack = &mut self.pack;
        let impact = pack.damage(p, q, cues);
        let mut target = NONE;
        let mut nearest = 1e6;
        for i in 0..pack.hunters.len() {
            let (others, tail) = pack.hunters.split_at_mut(i);
            let h = &mut tail[0];
            let prev = h.at;
            if impact != Some(i) {
                h.advance(i, p, riding, q, cues);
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
            h.phase = (h.phase + dist / (4.38 * 1.53)) % 1.;
            h.speed += (dist * 60. - h.speed) * 0.25;
            if h.alert == 0 {
                continue;
            }
            let score = (h.at - p).length()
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
            self.position = point(if p.x > 437. { 436. } else { 204. }, -1.);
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
                flow: 1100,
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
                q.enter(Stage::Freed);
                q.hart = pack.hunters[i].at;
                q.beat = Beat::Leap;
                q.clock = 0;
                q.queued = false;
            } else {
                q.enter(Stage::Explore);
            }
        } else if q.stage == Stage::Freed {
            q.clock = q.age;
            if !q.released() {
                q.enter(Stage::Explore);
            }
        }
    }
}
