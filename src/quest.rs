//! Traveller actions. All clocks count fixed steps. Animation and sound read
//! the same moment of contact, including the first frame after a reload.
use crate::{forward, right, Walk};
use exact_game_core::{
    math::{atan2, cos, sin, Vec3},
    Data, Input, Player,
};

pub const HARP: Vec3 = Vec3::new(4.37, 0., -3.38);
pub const COURT: Vec3 = Vec3::new(177., 0., -1.);
pub const ENTRY: f32 = COURT.x - 6.6;
pub const MAX_LIFE: u32 = 6;
pub const HURT: u32 = 47;
pub const ABILITIES: [&str; 4] = ["upwell", "veil", "sunburst", "renewal"];
// Slots run left to right. Spell IDs also index mana, cooldowns and art.
pub const BELT: [usize; 4] = [1, 3, 0, 2];
pub const COST: [f32; 4] = [16., 18., 32., 28.];
pub const DELAY: [u32; 4] = [70, 150, 230, 520];
pub const SLASH: u32 = 12;
pub const OPEN_BONUS: u32 = 12;
pub const UPWELL: u32 = 18;
pub const SUNBURST: u32 = 30;
pub const REACH: f32 = 4.2;
pub const WINDUP: u32 = 30;
pub const RUSH_STEP: f32 = 0.317;
pub const SWEEP: u32 = 20;
// Snap out of the coil, keep every contact sample, then accelerate
// the recovery once the claws have passed the far shoulder.
pub(crate) const fn sweep_frame(t: u32) -> u32 {
    match t {
        0 => 18,
        1..=13 => 19 + t,
        14..=20 => 32 + 2 * (t - 13),
        _ => 48,
    }
}
pub fn reach(spell: u32) -> f32 {
    if spell == 3 {
        15.
    } else {
        20.
    }
}
pub const KICK: u32 = 17;
// Leave time for the rest of the cast and the overhead to connect.
pub const OPEN: u32 = 80;
pub const CONTACT: u32 = 14;
pub const FINISH: u32 = 41;
pub const SPIN: u32 = 36;
pub const EQUIPPED: u32 = 59;
pub const SHIELD: u32 = 84;

const BODY_GAP: f32 = 1.22;
pub const REBOUND: u32 = 16;
pub const PARRY: u32 = 25;

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub enum Stage {
    #[default]
    Explore,
    Fight,
    Aftermath,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub enum Beat {
    #[default]
    Roam,
    Hunt,
    Paw,
    Rush,
    Coil,
    Sweep,
    Tired,
    Open,
    Break,
    Fallen,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub enum Action {
    #[default]
    Free,
    Draw,
    Swing,
    Finish,
    Spin,
    Step,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Sight {
    pub point: Vec3,
    pub hunter: u32,
    pub short: f32,
}
impl Sight {
    pub fn locked(self) -> bool {
        self.hunter != crate::hunt::NONE && self.short == 0.
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Quest {
    pub sight: Sight,
    pub pending: u32,
    pub stage: Stage,
    pub age: u32,
    pub beat: Beat,
    pub clock: u32,
    pub hart: Vec3,
    pub facing: f32,
    pub run: f32,
    pub life: u32,
    pub seams: u32,
    pub action: Action,
    pub frame: u32,
    pub target: Vec3,
    pub dash: Vec3,
    pub cooldown: u32,
    pub hurt: u32,
    pub shield: u32,
    pub push: Vec3,
    pub reuse: [u32; 4],
    pub mana: f32,
    pub selected: u32,
    pub spell: u32,
    pub interrupted: u32,
    pub heal: u32,
    pub parry: u32,

    pub equip: u32,
    pub resonance: u32,
    pub spring: Vec3,
    pub water_clock: u32,
    pub zoom: f32,
    pub queued: bool,
    pub backhand: bool,
    pub chain: u32,
    pub victim: u32,
    pub quarter: u32,
    pub finisher_cooldown: u32,
    pub aimed: bool,
    pub connected: bool,
    pub focus: f32,
    pub orbit: f32,
    pub steer: u32,
    pub steady: bool,
    pub hidden: bool,
    pub retry: u32,
    pub miss: u32,
    pub controls: bool,
    pub jolt: u32,
    pub strength: f32,
    pub direction: f32,
    pub freeze: u32,
    pub landed: bool,
}
impl Quest {
    pub fn impact(&mut self, strength: f32, dir: f32) {
        if self.strength * self.jolt as f32 <= strength * KICK as f32 {
            self.jolt = KICK;
            self.strength = strength;
            self.direction = dir;
        }
    }
    pub fn kick(&self) -> f32 {
        if self.steady || self.aimed || self.steer > 0 {
            return 0.;
        }
        self.strength * crate::ward::ease(self.jolt as f32 / KICK as f32)
    }
    pub fn cast_point(&self, origin: Vec3) -> Vec3 {
        let d = self.target - origin;
        if d.length_squared() > reach(self.spell) * reach(self.spell) {
            origin + d.normalize_or_zero() * reach(self.spell)
        } else {
            self.target
        }
    }
    pub fn fighting(&self) -> bool {
        self.stage == Stage::Fight
    }
    pub fn aftermath(&self) -> bool {
        self.stage == Stage::Aftermath && self.age < 94
    }
    pub fn ready(&self, i: usize) -> bool {
        self.reuse[i] == 0 && self.mana >= COST[i]
    }
    fn can_cast(&self) -> bool {
        match self.action {
            Action::Free => true,
            Action::Swing => self.frame >= CONTACT + 5,
            Action::Draw => self.frame >= 22,
            Action::Step => self.frame >= 19,
            Action::Spin | Action::Finish => false,
        }
    }
    fn spend(&mut self, i: usize) {
        self.reuse[i] = DELAY[i];
        self.mana -= COST[i];
    }
    pub fn shoving(&self) -> bool {
        self.shield > SHIELD - 26 && self.action == Action::Free && self.push != Vec3::ZERO
    }
    fn guard(&mut self, facing: Vec3, cues: &mut Cues) {
        // The ward takes over the casting hand. A released strike can still
        // disperse at its impact point, but an unfinished cast cannot fire.
        if matches!(self.action, Action::Draw | Action::Swing) || self.finishing() && !self.landed {
            self.act(Action::Free);
        }
        self.queued = false;
        self.push = if self.action == Action::Free {
            facing
        } else {
            Vec3::ZERO
        };
        self.spend(1);
        self.shield = SHIELD;
        cues.push("ward");
    }
    fn cancel(&mut self) {
        self.aimed = false;
        self.selected = 0;
        self.pending = 0;
    }
    pub fn step_speed(&self) -> f32 {
        if self.action == Action::Step && self.frame < 19 {
            13.2 * sin((self.frame as f32 + 0.5) * std::f32::consts::PI / 19.)
        } else {
            0.
        }
    }
    pub fn water_time(&self) -> f32 {
        self.water_clock as f32 / 180.
    }
    pub(crate) fn action_end(&self) -> u32 {
        match self.action {
            Action::Draw => 38,
            Action::Swing => 34,
            Action::Finish => 67,
            Action::Spin => 76,
            Action::Step => 24,
            Action::Free => u32::MAX,
        }
    }
    pub fn contact_frame(&self) -> u32 {
        match self.action {
            Action::Finish => FINISH,
            Action::Spin => SPIN,
            _ => CONTACT,
        }
    }
    pub fn pose_frame(&self) -> f32 {
        self.frame as f32 + 0.25 * self.quarter as f32
    }
    // Quarter frames per tick. Both cuts land exactly on their contact key.
    // Input and the camera still run at 60 Hz.
    pub(crate) fn pose_step(&self) -> u32 {
        if self.freeze > 0 {
            return 0;
        }
        if !self.finishing() {
            return 4;
        }
        let left = self.contact_frame() as i32 - self.frame as i32;
        if self.action == Action::Spin {
            // Slow the leap, accelerate through contact, then let the knee
            // absorb the landing before the traveller returns to guard.
            return match self.frame {
                20 if !self.steady => 2,
                21..=26 if !self.steady => 1,
                27..=28 => 2,
                30..=38 => 6,
                42..=62 if !self.steady => {
                    let key = self.frame * 4 + self.quarter;
                    match key {
                        186 | 197 | 211 | 216..=235 | 239 | 241 => 2,
                        _ => 3,
                    }
                }
                _ => 4 - self.quarter,
            };
        }
        match left {
            22..=24 | 14..=15 if !self.steady => 2,
            16..=21 if !self.steady => 1,
            7..=9 | -2..=0 => 6,
            1..=6 => 8,
            // A steady-camera toggle can end the windup between keys.
            _ => 4 - self.quarter,
        }
    }
    pub(crate) fn finish_push(&self) -> f32 {
        if !self.finishing() {
            return 0.;
        }
        let left = self.contact_frame() as f32 - self.pose_frame();
        let ease = crate::ward::ease;
        if self.action == Action::Spin {
            return ease((29. - left) / 16.) * ease((left + 10.) / 23.);
        }
        ease((32. - left) / 17.) * ease((left + 18.) / 34.)
    }
    pub fn finishing(&self) -> bool {
        matches!(self.action, Action::Finish | Action::Spin)
    }
    pub fn cutting(&self) -> bool {
        self.action == Action::Swing || self.finishing()
    }
    pub fn ward(&self) -> f32 {
        crate::ward::ease((SHIELD - self.shield) as f32 / 10.)
            * crate::ward::ease(self.shield as f32 / 16.)
    }
    pub fn veil_radius(&self) -> f32 {
        let age = (SHIELD - self.shield) as f32;
        let surge = crate::ward::ease((age - 5.) / 6.) * crate::ward::ease((20. - age) / 9.);
        (1.4 + 0.30 * surge) * self.ward()
    }
    pub(crate) fn clearance(&self) -> f32 {
        // Leave space for the leaning torso and the raised forearm.
        BODY_GAP + self.veil_radius() + 0.24 * self.ward()
    }
    pub fn surge(&self) -> f32 {
        self.parry as f32 / PARRY as f32
    }
    pub fn accent(&self) -> f32 {
        self.orbit
    }
    pub fn frame_duel(&mut self, position: Vec3, yaw: f32) {
        let diff = self.hart - position;
        let distance = diff.length();
        let visible = diff.normalize_or_zero().dot(forward(yaw));
        let ease = crate::ward::ease;
        let motion = if self.steady || self.steer > 0 || self.aimed {
            0.
        } else if self.shield > 0 && self.beat == Beat::Rush {
            // Start the turn before the oncoming body disappears behind the glow.
            0.68 * self.ward() * ease((7.7 - distance) / 3.2)
        } else if distance > REACH + 0.4 {
            0.
        } else if self.aftermath() {
            ease((58. - self.age as f32) / 42.)
        } else if self.fighting() {
            let frame = self.pose_frame();
            match self.action {
                Action::Finish | Action::Spin => {
                    ease((frame + 2.) / (self.contact_frame() - 17) as f32)
                }
                Action::Swing => 0.48 * ease(frame / 15.) * ease((36. - frame) / 17.),
                Action::Draw => 0.29 * ease(frame / 17.) * ease((39. - frame) / 18.),
                _ => 0.41 * self.ward(),
            }
        } else {
            0.
        };
        let goal = motion * ease((visible - 0.22) / 0.5);
        self.orbit += (goal - self.orbit).clamp(-0.047, 0.046);
    }
    pub(crate) fn enter(&mut self, stage: Stage) {
        self.stage = stage;
        self.age = 0;
    }
    fn act(&mut self, action: Action) {
        if action == Action::Swing {
            self.backhand = self.chain > 0 && !self.backhand;
            self.chain = 55;
        } else if action != Action::Free {
            self.chain = 0;
        }
        self.quarter = 0;
        self.landed = false;
        self.freeze = 0;
        self.interrupted =
            if self.action == Action::Draw && action == Action::Step && self.frame < 21 {
                self.frame + 1
            } else {
                0
            };
        self.push = Vec3::ZERO;
        self.action = action;
        self.frame = 0;
        self.queued = false;
    }
}
pub type Cues = Vec<&'static str>;
pub fn angle(d: Vec3) -> f32 {
    atan2(d.x, -d.z)
}
pub fn turn(from: f32, to: f32, step: f32) -> f32 {
    let d = to - from;
    from + atan2(sin(d), cos(d)).clamp(-step, step)
}
impl Walk {
    // Share one lens query between the reticle, the marker and the cast.
    fn sight(&self, slot: u32) -> Sight {
        let max = reach(slot);
        let cam = self.camera().pose;
        let ray = cam.rotation.rotate(-Vec3::Z);
        let hand = self.position + Vec3::Y * 1.36;
        let mut best = f32::MAX;
        let mut pick = None;
        for (i, h) in self.pack.hunters.iter().enumerate() {
            let d = h.at - self.position;
            if !h.alive() || d.length_squared() > 32. * 32. {
                continue;
            }
            let target = h.at + Vec3::Y * 1.4;
            let rel = target - cam.translation;
            let depth = rel.dot(ray);
            if depth < 0.25 {
                continue;
            }
            // A tall body can be under the reticle even when its centre isn't.
            let mut miss = rel - ray * depth;
            miss.y -= miss.y.clamp(-0.74, 0.74);
            let error = (miss.length() - 0.72).max(0.) / depth;
            let distance = d.length();
            let short = (distance - max).max(0.);
            let tolerance = if short > 0. { 0.062 } else { 0.098 };
            if error > tolerance {
                continue;
            }
            let score = if short > 0. { 1. } else { 0. } + error + distance * 0.0014;
            if score < best
                && crate::realm::visible(cam.translation, target)
                && crate::realm::visible(hand, target)
            {
                best = score;
                pick = Some(Sight {
                    point: if short > 0. {
                        self.position + d * (max / distance)
                    } else {
                        h.at
                    },
                    hunter: i as u32,
                    short,
                });
            }
        }
        if let Some(lock) = pick {
            return lock;
        }

        // Find the ground once, then trim against cover only for an obstructed shot.
        let mut hit = self.position;
        for i in 1..=64 {
            let at = cam.translation + ray * (4.5 + i as f32 * 0.5);
            let floor = if at.x < 184. {
                self.position.y
            } else {
                crate::realm::ground(at.x, at.z)
            };
            hit = Vec3::new(at.x, floor, at.z);
            if at.y <= floor + 0.12 || (hit - self.position).length_squared() >= max * max {
                break;
            }
        }
        let d = hit - self.position;
        let mut len = d.length().min(max);
        let dir = d.normalize_or_zero();
        let sample = |len| {
            let mut at = self.position + dir * len;
            if at.x >= 184. {
                at.y = crate::realm::ground(at.x, at.z);
            }
            let d = at - self.position;
            self.position + d.normalize_or_zero() * d.length().min(max)
        };
        let clear = |at| crate::realm::visible(hand, at + Vec3::Y * 0.12);
        if !clear(sample(len)) {
            let mut last = 0.;
            for _ in 0..6 {
                let mid = (last + len) * 0.5;
                if clear(sample(mid)) {
                    last = mid;
                } else {
                    len = mid;
                }
            }
            len = last;
        }
        Sight {
            point: sample(len),
            hunter: crate::hunt::NONE,
            short: 0.,
        }
    }
    pub fn aim_for(&self, slot: u32) -> (Vec3, bool, bool) {
        let aim = self.sight(slot);
        (aim.point, aim.locked(), aim.short > 0.)
    }
    pub fn aim_point(&self) -> (Vec3, bool) {
        let aim = self.quest.sight;
        (aim.point, aim.locked())
    }
    pub fn objective(&self) -> Vec3 {
        if self.quest.aimed {
            self.aim_point().0
        } else if self.quest.fighting() {
            self.quest.hart
        } else {
            self.position + forward(self.yaw) * 12.
        }
    }
    pub fn keep_drawn(&self) -> bool {
        !self.riding()
            && !self.rowan.approach
            && (self.quest.fighting() || self.quest.equip > 0 && self.realm.tension > 0.)
    }

    pub fn intents(&mut self, input: &Input, wish: Vec3, demo: &str, cues: &mut Cues) {
        let p = input.player(Player(0));
        let pos = self.position;
        let riding = self.riding() || self.rowan.approach;
        let pressed = |key| p.pressed(key) || demo == key;
        let primary = pressed("primary");
        let keep_drawn = self.keep_drawn();
        let previous = self.quest.sight.hunter;
        let slot = BELT.into_iter().find(|&i| pressed(ABILITIES[i]));
        let defense = matches!(slot, Some(1 | 3)) || pressed("shield");
        let aiming = self.quest.aimed || p.held("aim") || matches!(slot, Some(0 | 2));
        if !riding && !defense && (aiming || pressed("cast")) {
            let spell = slot.map_or(self.quest.selected, |i| i as u32 + 1);
            self.quest.sight = self.sight(spell);
            self.quest.queued = false;
        }
        let q = &mut self.quest;
        q.age = q.age.saturating_add(1);
        for n in [
            &mut q.finisher_cooldown,
            &mut q.chain,
            &mut q.jolt,
            &mut q.hurt,
            &mut q.shield,
            &mut q.parry,
            &mut q.resonance,
            &mut q.cooldown,
            &mut q.retry,
            &mut q.miss,
            &mut q.steer,
            &mut q.heal,
        ] {
            *n = n.saturating_sub(1);
        }
        for n in &mut q.reuse {
            *n = n.saturating_sub(1);
        }
        q.mana = (q.mana + if q.fighting() { 0.118 } else { 0.25 }).min(100.);
        if p.pressed("hide") {
            q.hidden = !q.hidden
        }
        if p.pressed("steady") {
            q.steady = !q.steady
        }
        if p.pressed("help") {
            q.controls = !q.controls
        }
        if keep_drawn && q.action == Action::Free && !q.shoving() {
            q.equip = (q.equip + 1).min(EQUIPPED);
            if q.equip == 23 {
                cues.push("unsling")
            }
        }
        let step = q.pose_step();
        q.freeze = q.freeze.saturating_sub(1);
        q.quarter += step;
        q.frame = q.frame.saturating_add(q.quarter / 4);
        q.quarter %= 4;
        if q.frame >= q.action_end() || (q.action == Action::Draw && q.queued && q.frame >= 22) {
            q.act(if q.queued && q.fighting() && q.equip == EQUIPPED {
                Action::Swing
            } else {
                Action::Free
            });
            if q.cutting() {
                q.target = q.hart;
            }
        }
        q.water_clock = q
            .water_clock
            .wrapping_add(if q.finishing() { step.min(3) } else { 3 });
        if riding {
            q.cancel();
            q.zoom = (q.zoom - 0.09).max(0.);
            return;
        }
        let face = if q.fighting() {
            forward(angle(q.hart - pos))
        } else {
            forward(self.yaw)
        };
        let cancel = pressed("cancel") || q.aimed && pressed("shield");
        if cancel {
            q.cancel();
        } else if let Some(i) = slot {
            q.cancel();
            if q.ready(i) {
                if i == 0 || i == 2 {
                    q.selected = i as u32 + 1;
                } else if i == 1 {
                    q.guard(face, cues);
                } else if q.life < MAX_LIFE {
                    q.spend(3);
                    q.heal = 85;
                    q.life = (q.life + 3).min(MAX_LIFE);
                    cues.push("resolve");
                } else {
                    q.miss = 42;
                }
            } else {
                q.miss = 42;
            }
        } else if pressed("shield") && q.ready(1) {
            q.guard(face, cues);
        }
        q.aimed = q.selected != 0 || p.held("aim") && !cancel && !defense;
        q.zoom += ((q.aimed as u8 as f32) - q.zoom).clamp(-0.09, 0.07);
        if pressed("dodge") && q.cooldown == 0 {
            q.cancel();
            q.act(Action::Step);
            q.dash = if wish.length_squared() > 0.01 {
                wish.normalize_or_zero()
            } else if q.fighting() {
                right(angle(q.hart - pos))
            } else {
                -forward(self.heading)
            };
            q.cooldown = 43;
            cues.push("slip");
        } else if !cancel && !defense && (pressed("cast") || primary && q.aimed || q.pending > 0) {
            let i = if q.selected == 3 { 2 } else { 0 };
            let aim = q.sight;
            let click = pressed("cast") || primary && q.aimed;
            let closing = wish.dot((aim.point - pos).normalize_or_zero()) > 0.25;
            // Bind an early click to that hunter. Never spend it on a second
            // enemy, on the ground after a lost lock, or after a retreat.
            if !click && (!q.aimed || previous != aim.hunter || aim.short > 0. && !closing) {
                q.pending = 0;
            } else if !q.ready(i) {
                q.pending = 0;
                q.miss = 33;
            } else if aim.short > 0. || !q.can_cast() {
                q.selected = i as u32 + 1;
                q.aimed = true;
                q.pending = if click {
                    if aim.short == 0. {
                        24
                    } else if closing {
                        150
                    } else {
                        0
                    }
                } else {
                    q.pending.saturating_sub(1)
                };
            } else {
                q.spend(i);
                q.spell = i as u32 + 1;
                q.act(Action::Draw);
                q.target = aim.point;
                q.connected = aim.locked();
                q.victim = aim.hunter;
                q.cancel();
                cues.push("gather");
            }
        } else if !cancel && !defense && primary && !q.aimed && q.fighting() {
            if q.equip == EQUIPPED
                && (q.action == Action::Free || q.action == Action::Draw && q.frame >= 22)
            {
                q.act(Action::Swing);
                q.target = q.hart;
            } else if q.cutting() || q.action == Action::Draw || q.equip < EQUIPPED {
                q.queued = true;
            }
        }
        if q.action == Action::Free && q.queued && q.equip == EQUIPPED && q.fighting() {
            q.act(Action::Swing);
            q.target = q.hart;
        }
        if q.action == Action::Swing && q.frame == 0 {
            self.choose_finisher(wish);
        }
        let q = &self.quest;
        // Start the air sound before acceleration. Its peak is eight ticks
        // away on the pitched spin sample and six on the overhead.
        let lead = match q.action {
            Action::Spin => 9,
            Action::Finish => 10,
            _ => 6,
        };
        let quarter = if q.action == Action::Spin { 2 } else { 0 };
        if q.cutting() && q.frame + lead == q.contact_frame() && q.quarter == quarter {
            cues.push(match q.action {
                Action::Spin => "whirl",
                Action::Finish => "cleave",
                _ => "slash",
            });
        }
    }
}
// Slide onto the closest walkable point. The overlaps make both mouths
// of the bridge traversable even when approached on a diagonal.
pub fn walkable(prev: Vec3, next: Vec3) -> Vec3 {
    if next.x >= 184. {
        return crate::realm::land(next, 0.35);
    }
    let next = Vec3::new(next.x, 0., next.z);
    let mut best = next;
    let mut gap = f32::MAX;
    let mut try_point = |p: Vec3| {
        let d = (next - p).length_squared();
        if d < gap {
            gap = d;
            best = p
        }
    };
    for (base, r) in [
        (Vec3::new(-2., 0., -1.), 7.6),
        (Vec3::new(18., 0., -1.), 4.52),
        (COURT, 8.52),
    ] {
        let d = next - base;
        let n = d.normalize_or_zero();
        let v = next - prev;
        let along = v - n * v.dot(n);
        try_point(if d.length() <= r {
            next
        } else if (prev - base).length() < r + 0.001 && along.length() < 0.34 * v.length() {
            prev
        } else {
            base + n * r
        });
    }
    try_point(Vec3::new(
        next.x.clamp(4.5, 33.),
        0.,
        next.z.clamp(-2.94, 0.94),
    ));
    // The court opens into two covered walks. Narrow the road through the gate.
    try_point(Vec3::new(
        next.x.clamp(30., 54.),
        0.,
        next.z.clamp(-11.4, 9.4),
    ));
    try_point(Vec3::new(
        next.x.clamp(52., 60.),
        0.,
        next.z.clamp(-2.94, 0.94),
    ));
    let x = next.x.clamp(58., ENTRY + 1.);
    let mid = road(x);
    try_point(Vec3::new(x, 0., next.z.clamp(mid - 4.65, mid + 4.65)));
    if gap > 0. || prev.y > 0. {
        if let Some(deck) = crate::skywalk::floor(next) {
            let d = Vec3::new(deck.x - next.x, 0., deck.z - next.z);
            if d.length_squared() < gap {
                return deck;
            }
        }
    }
    let mut next = best;
    if (32. ..48.).contains(&next.x) {
        for &(x, z) in crate::market::NEIGHBOURS {
            let p = Vec3::new(x, 0., z);
            let d = next - p;
            if d.length() < 0.66 {
                next = p + d.normalize_or_zero() * 0.66;
            }
        }
    }
    for (x, z, r) in [
        (-2.55, -3.35, 1.02),
        (34., -7.37, 1.53),
        (48., -7.37, 1.53),
        (34., 5.37, 1.53),
        (48., 5.37, 1.53),
        (37.82, 3.52, 0.49),
        (42.18, 3.52, 0.49),
        (37.82, 5.48, 1.),
        (42.18, 5.48, 1.),
        (4.37, -3.38, 1.08),
        (-7.2, -1., 3.2),
        (8., 5., 2.8),
        (-4., -1., 1.02),
        (-5.3, -3.36, 1.1),
        (3.75, -4., 1.05),
        (4., 2., 1.12),
        (-2.9, 4., 1.16),
    ] {
        let base = Vec3::new(x, 0., z);
        if (next - base).length() < r {
            next = base + (next - base).normalize_or_zero() * r;
        }
    }
    if next.x > 170. {
        next.y = crate::realm::ground(next.x, next.z);
    }
    next
}
pub fn road(x: f32) -> f32 {
    -1. + 2.45 * sin((x - 58.) * (std::f32::consts::TAU / 56.))
}
