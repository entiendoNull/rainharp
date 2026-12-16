//! The Missing Note. All clocks count fixed steps. Animation and sound read
//! the same moment of contact, including the first frame after a reload.
use crate::{forward, right, Walk};
use exact_game_core::{
    math::{atan2, cos, sin, Vec3},
    Data, Input, Player,
};

pub const KEEPER: Vec3 = Vec3::new(-1.39, 0., -2.85);
pub const HARP: Vec3 = Vec3::new(4.37, 0., -3.38);
pub const COURT: Vec3 = Vec3::new(177., 0., -1.);
pub const SEAL: Vec3 = Vec3::new(COURT.x + 8., 0., -1.);
pub const ENTRY: f32 = COURT.x - 6.6;
pub const RETREAT: f32 = COURT.x - 8.05;
pub const REACH: f32 = 4.2;
pub const WINDUP: u32 = 84;
pub const SWEEP: u32 = 65;
pub const CONTACT: u32 = 14;
pub const FINISH: u32 = 41;
pub const EQUIPPED: u32 = 59;
pub const SHIELD: u32 = 84;
const COURT_LIMIT: f32 = 7.45;
const BODY_GAP: f32 = 1.22;
pub const REBOUND: u32 = 16;
pub const PARRY: u32 = 25;

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub enum Stage {
    #[default]
    Meet,
    Lesson,
    Trail,
    Fight,
    Freed,
    Return,
    Home,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub enum Beat {
    #[default]
    Rise,
    Paw,
    Rush,
    Coil,
    Sweep,
    Tired,
    Open,
    Break,
    Leap,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub enum Action {
    #[default]
    Free,
    Draw,
    Swing,
    Finish,
    Step,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Quest {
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
    pub recharge: u32,
    pub parry: u32,
    pub recoil: Vec3,
    pub equip: u32,
    pub resonance: u32,
    pub spring: Vec3,
    pub water_clock: u32,
    pub zoom: f32,
    pub queued: bool,
    pub aimed: bool,
    pub connected: bool,
    pub focus: f32,
    pub orbit: f32,
    pub steer: u32,
    pub steady: bool,
    pub hidden: bool,
    pub retry: u32,
    pub miss: u32,
    pub flow: u32,
    pub controls: bool,
}
impl Quest {
    pub fn fighting(&self) -> bool {
        self.stage == Stage::Fight
    }
    pub fn released(&self) -> bool {
        self.stage == Stage::Freed && self.age < 140
    }
    pub fn water(&self) -> f32 {
        SEAL.x - self.flow as f32 * 0.175
    }
    pub fn playing(&self) -> bool {
        self.stage == Stage::Home || self.stage == Stage::Return && self.water() <= 2.92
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
    pub fn contact_frame(&self) -> u32 {
        if self.action == Action::Finish {
            FINISH
        } else {
            CONTACT
        }
    }
    pub fn cutting(&self) -> bool {
        matches!(self.action, Action::Swing | Action::Finish)
    }
    pub fn ward(&self) -> f32 {
        crate::ward::ease((SHIELD - self.shield) as f32 / 10.)
            * crate::ward::ease(self.shield as f32 / 16.)
    }
    pub fn veil_radius(&self) -> f32 {
        1.4 * self.ward()
    }
    fn clearance(&self) -> f32 {
        // Leave space for the leaning torso and the raised forearm.
        BODY_GAP + self.veil_radius() + 0.24 * self.ward()
    }
    fn push(&mut self, axis: Vec3, distance: f32) {
        // Stop at the rim along the impulse, without sliding around the court.
        let offset = self.hart - COURT;
        let along = offset.dot(axis);
        let room = (COURT_LIMIT * COURT_LIMIT - offset.length_squared() + along * along)
            .max(0.)
            .sqrt()
            - along;
        self.hart += axis * distance.min(room.max(0.));
    }
    pub(crate) fn separate(&mut self, prev: Vec3, next: Vec3) -> Vec3 {
        if !self.fighting() || next.x < RETREAT {
            return next;
        }
        let veiled = self.shield > 0;
        if !veiled && self.beat == Beat::Rush && self.action != Action::Step && self.parry == 0 {
            return next;
        }
        let delta = self.hart - next;
        let gap = self.clearance();
        if delta.length_squared() >= gap * gap {
            return next;
        }
        let axis = if delta.length_squared() > 0.000001 {
            delta.normalize_or_zero()
        } else {
            -forward(self.facing)
        };
        if veiled {
            self.push(axis, gap - delta.length());
        }
        // When the Ashbound has its back to the wall, the traveller yields.
        walkable(prev, self.hart - axis * gap)
    }
    fn rebounding(&self) -> bool {
        self.parry > 0 && matches!(self.beat, Beat::Rush | Beat::Sweep)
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
        let motion = if self.steady || self.steer > 0 {
            0.
        } else if self.shield > 0 && self.beat == Beat::Rush {
            // Start the turn before the oncoming body disappears behind the glow.
            0.68 * self.ward() * ease((7.7 - distance) / 3.2)
        } else if distance > REACH + 0.4 {
            0.
        } else if self.released() {
            ease((58. - self.age as f32) / 42.)
        } else if self.fighting() {
            let frame = self.frame as f32;
            match self.action {
                Action::Finish => ease((frame + 1.) / 36.),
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
    fn strike(&self) -> Action {
        if self.beat == Beat::Open && self.seams == 1 {
            Action::Finish
        } else {
            Action::Swing
        }
    }
    fn enter(&mut self, stage: Stage) {
        self.stage = stage;
        self.age = 0;
    }
    fn start(&mut self, beat: Beat) {
        self.beat = beat;
        self.clock = 0;
    }
    fn act(&mut self, action: Action) {
        self.action = action;
        self.frame = 0;
        self.queued = false;
    }
    fn safe(&mut self) {
        self.enter(Stage::Trail);
        self.start(Beat::Rise);
        self.act(Action::Free);
        self.life = 3;
        self.seams = 2;
        self.hurt = 0;
        self.shield = 0;
        self.parry = 0;
        self.recoil = Vec3::ZERO;
        self.recharge = 0;
        self.resonance = 0;
        self.hart = Vec3::ZERO;
        self.orbit = 0.;
        self.aimed = false;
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
    pub fn objective(&self) -> Vec3 {
        match self.quest.stage {
            Stage::Meet => KEEPER,
            Stage::Lesson | Stage::Return | Stage::Home => HARP,
            Stage::Trail => {
                if self.position.x < 4. {
                    Vec3::new(6., 0., -1.)
                } else {
                    COURT
                }
            }
            Stage::Fight => self.quest.hart,
            Stage::Freed => SEAL,
        }
    }
    pub fn cast_range(&self) -> bool {
        match self.quest.stage {
            Stage::Lesson => (self.position - HARP).length() < 3.66,
            Stage::Fight => (self.position - self.quest.hart).length() < 10.5,
            _ => false,
        }
    }
    pub fn intents(&mut self, input: &Input, wish: Vec3, demo: &str, cues: &mut Cues) {
        let p = input.player(Player(0));
        let pos = self.position;
        let riding = self.riding();
        let range = self.cast_range();
        let target = self.objective();
        let q = &mut self.quest;
        q.age = q.age.saturating_add(1);
        if !q.rebounding() {
            q.clock = q.clock.saturating_add(1);
        }
        for n in [
            &mut q.hurt,
            &mut q.shield,
            &mut q.recharge,
            &mut q.parry,
            &mut q.resonance,
            &mut q.cooldown,
            &mut q.retry,
            &mut q.miss,
            &mut q.steer,
        ] {
            *n = n.saturating_sub(1);
        }
        if p.pressed("hide") {
            q.hidden = !q.hidden
        }
        if p.pressed("steady") {
            q.steady = !q.steady
        }
        if p.pressed("help") {
            q.controls = !q.controls
        }
        if p.pressed("use") {
            match q.stage {
                Stage::Meet if (pos - KEEPER).length() < 2.65 => {
                    q.enter(Stage::Lesson);
                    cues.push("breath");
                    self.heading = angle(KEEPER - pos);
                }
                Stage::Freed if (pos - SEAL).length() < 3. && !q.released() => {
                    q.enter(Stage::Return);
                    cues.push("pour");
                }
                Stage::Home if (pos - KEEPER).length() < 2.65 => {
                    q.safe();
                    q.flow = 0;
                    q.enter(Stage::Lesson);
                }
                _ => {}
            }
        }
        if matches!(q.stage, Stage::Return | Stage::Home) {
            q.flow = (q.flow + 1).min(1100);
            if q.stage == Stage::Return && q.playing() && (pos - HARP).length() < 4.25 {
                q.enter(Stage::Home);
                cues.push("resolve");
            }
        }
        // Reverse the same clip on retreat or once the freed spirit clears.
        if q.action == Action::Free {
            if q.fighting() && (q.age > 23 || self.gait < 0.1) {
                q.equip = (q.equip + 1).min(EQUIPPED);
                if q.equip == 23 {
                    cues.push("unsling")
                }
            } else if !q.fighting() && (!q.released() || q.age > 58) {
                q.equip = q.equip.saturating_sub(1);
            }
        }
        q.frame = q.frame.saturating_add(1);
        let end = match q.action {
            Action::Draw => 38,
            Action::Swing => 34,
            Action::Finish => 67,
            Action::Step => 24,
            Action::Free => u32::MAX,
        };
        if q.frame >= end || (q.action == Action::Draw && q.queued && q.frame >= 22) {
            q.act(if q.queued && q.fighting() {
                q.strike()
            } else {
                Action::Free
            });
        }
        if riding {
            q.aimed = false;
            q.zoom = (q.zoom - 0.09).max(0.);
            return;
        }
        q.aimed = p.held("aim") && matches!(q.stage, Stage::Lesson | Stage::Fight);
        q.zoom += ((q.aimed as u8 as f32) - q.zoom).clamp(-0.09, 0.07);
        let pressed = |key| p.pressed(key) || demo == key;
        let primary = pressed("primary");
        let lift = q.stage == Stage::Lesson || q.fighting() && q.beat == Beat::Tired;
        let cast = pressed("cast") || primary && (lift || q.aimed);
        if pressed("shield") && q.fighting() && q.recharge == 0 {
            q.shield = SHIELD;
            q.recharge = 123;
            cues.push("ward");
        }
        if pressed("dodge") && q.cooldown == 0 {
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
        } else if cast
            && (q.stage == Stage::Lesson || q.fighting() && q.equip == EQUIPPED)
            && q.action == Action::Free
        {
            q.act(Action::Draw);
            q.connected = range;
            q.target = if range {
                target
            } else {
                pos + forward(self.yaw) * 2.1
            };
            cues.push(if q.fighting() { "gather" } else { "lift" });
        } else if !q.aimed && primary && !lift && q.fighting() && q.equip == EQUIPPED {
            if q.action == Action::Free || (q.action == Action::Draw && q.frame >= 22) {
                q.act(q.strike());
            } else if q.cutting() || q.action == Action::Draw {
                q.queued = true
            }
        }
        // The lift retimes the water and the Ashbound's breathing together.
        // Leave the simulation and dodge window on the 60 Hz input clock.
        let rate = match (q.action, q.frame) {
            (Action::Finish, 9..=34) => 1,
            (Action::Finish, FINISH..=46) => 0,
            _ => 3,
        };
        q.water_clock = q.water_clock.wrapping_add(rate);
        if q.action == Action::Finish && q.frame == 5 {
            cues.push("swell");
        }
        if q.cutting() && q.frame + 7 == q.contact_frame() {
            cues.push("slip")
        }
    }
    pub fn resolve(&mut self, cues: &mut Cues) {
        let q = &mut self.quest;
        let pos = self.position;
        if q.fighting() && pos.x < RETREAT {
            q.safe();
            q.age = 260;
            return;
        }
        if q.stage == Stage::Trail && pos.x >= ENTRY {
            q.enter(Stage::Fight);
            q.start(Beat::Rise);
            q.hart = Vec3::new(COURT.x + 5.3, 0., -1.);
            q.facing = angle(pos - q.hart);
            q.life = 3;
            q.seams = 2;
            q.retry = 0;
            cues.push("stone");
        }
        let d = pos - q.hart;
        let distance = d.length();
        if q.action == Action::Draw && q.frame == 18 {
            q.resonance = 64;
            q.spring = q.target;
            if q.stage == Stage::Lesson && q.connected {
                q.enter(Stage::Trail);
                cues.push("resolve");
            } else if q.fighting() && q.beat == Beat::Tired && q.connected {
                q.start(Beat::Open);
                q.spring = q.hart;
                cues.push("storm");
            } else {
                q.miss = 50
            }
        }
        if !q.fighting() {
            return;
        }
        if q.cutting() && q.frame == q.contact_frame() && distance <= REACH {
            if q.beat == Beat::Open {
                q.seams -= 1;
                cues.push(if q.seams == 0 { "release" } else { "break" });
                if q.seams == 0 {
                    q.start(Beat::Leap);
                    q.enter(Stage::Freed);
                    q.queued = false;
                } else {
                    q.start(Beat::Break);
                }
                return;
            } else if q.beat != Beat::Break {
                cues.push("stone");
                q.miss = 36;
            }
        }
        if q.rebounding() {
            let elapsed = PARRY - q.parry;
            let remaining = 1. - elapsed as f32 / REBOUND as f32;
            let speed = if q.beat == Beat::Rush { 0.124 } else { 0.083 };
            q.push(q.recoil, speed * remaining * remaining);
            if elapsed >= REBOUND {
                q.start(Beat::Tired);
                q.recoil = Vec3::ZERO;
                cues.push("breath");
            }
            return;
        }
        let mut hit = false;
        match q.beat {
            Beat::Rise | Beat::Break if q.clock >= 91 => {
                q.start(if distance < 4.4 {
                    Beat::Coil
                } else {
                    Beat::Paw
                });
                cues.push("scrape");
            }
            Beat::Paw => {
                if q.clock < WINDUP - 30 {
                    q.facing = turn(q.facing, angle(d), 0.065);
                    q.run = (distance - 1.42).max(0.);
                }
                if q.clock >= WINDUP {
                    q.start(Beat::Rush);
                    cues.push("stone")
                }
            }
            Beat::Rush => {
                let advance = 0.246_f32.min(q.run);
                let dir = forward(q.facing);
                let next = q.hart + dir * advance;
                let gap = q.clearance();
                let along = d.dot(dir);
                let nearest = d - dir * along.min(advance);
                if q.shield > 0 && along > 0. && nearest.length_squared() <= gap * gap {
                    // Test the whole step. Both ends can be outside on a grazing hit.
                    let chord = (gap * gap - d.length_squared() + along * along)
                        .max(0.)
                        .sqrt();
                    q.hart += dir * (along - chord).clamp(0., advance);
                    hit = true;
                } else {
                    let wall = (next - COURT).length() > COURT_LIMIT;
                    if !wall {
                        q.hart = next;
                    }
                    q.run -= advance;
                    hit = (pos - q.hart - dir * 0.58).length() < 1.29;
                    if (q.run <= 0. || wall) && !(hit && q.shield > 0) {
                        q.start(Beat::Tired);
                        cues.push("breath")
                    }
                }
            }
            Beat::Coil => {
                if q.clock < SWEEP - 25 {
                    q.facing = turn(q.facing, angle(d), 0.095);
                }
                if q.clock >= SWEEP {
                    q.start(Beat::Sweep);
                    cues.push("slip")
                }
            }
            Beat::Sweep => {
                hit = (5..=12).contains(&q.clock)
                    && distance < 3.65
                    && d.dot(forward(q.facing)) > -0.75;
                if q.clock >= 25 {
                    q.start(Beat::Tired);
                    cues.push("breath")
                }
            }
            Beat::Open | Beat::Tired if q.clock > if q.beat == Beat::Open { 260 } else { 184 } => {
                q.start(if distance < 4.4 {
                    Beat::Coil
                } else {
                    Beat::Paw
                });
                cues.push("scrape");
            }
            _ => {}
        }
        if hit && q.shield > 0 {
            q.parry = PARRY;
            q.recoil = (q.hart - pos).normalize_or_zero();
            q.run = 0.;
            cues.push("deflect");
        } else if hit && q.hurt == 0 && !(q.action == Action::Step && q.frame < 19) {
            q.life -= 1;
            q.hurt = 65;
            cues.push("thud");
            if q.life == 0 {
                q.safe();
                q.retry = 210;
                q.equip = 0;
                self.position = Vec3::new(RETREAT - 3.95, 0., -1.);
                self.velocity = Vec3::ZERO;
                self.gait = 0.;
                self.yaw = std::f32::consts::FRAC_PI_2;
                self.heading = self.yaw;
                self.pitch = -0.12;
            }
        }
    }
}

// Slide onto the closest walkable point. The overlaps make both mouths
// of the bridge traversable even when approached on a diagonal.
pub fn walkable(prev: Vec3, next: Vec3) -> Vec3 {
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
        (-1.39, -2.85, 0.61),
        (SEAL.x, -1., 1.04),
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
    next
}
pub fn road(x: f32) -> f32 {
    -1. + 2.45 * sin((x - 58.) * (std::f32::consts::TAU / 56.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn veil_holds_at_the_court_rim_and_stops_pushing_on_release() {
        let mut q = Quest {
            stage: Stage::Fight,
            beat: Beat::Tired,
            shield: SHIELD - 10,
            hart: COURT + Vec3::X * 7.12,
            ..Quest::default()
        };
        let mut hero = q.hart - Vec3::X * 1.28;
        for _ in 0..15 {
            hero = q.separate(hero, hero + Vec3::X * 0.1);
            assert!((q.hart - COURT).length() <= COURT_LIMIT + 0.001);
            assert!((q.hart - hero).x > 2.82);
        }
        let pinned = q.hart;
        q.shield = 0;
        let closer = hero + Vec3::X;
        assert_eq!(q.separate(hero, closer), closer);
        assert_eq!(q.hart, pinned);
    }

    #[test]
    fn a_glancing_charge_cannot_cross_the_veil_between_ticks() {
        let mut w = Walk {
            position: COURT,
            quest: Quest {
                stage: Stage::Fight,
                beat: Beat::Rush,
                facing: std::f32::consts::FRAC_PI_2,
                shield: SHIELD - 12,
                run: 6.,
                ..Quest::default()
            },
            ..Walk::default()
        };
        let gap = w.quest.clearance();
        w.quest.hart = COURT + Vec3::new(-0.123, 0., gap - 0.001);
        let mut cues = Vec::new();
        w.resolve(&mut cues);
        assert_eq!(cues, vec!["deflect"]);
        assert!(w.quest.hart.x < COURT.x);
        assert!(((w.quest.hart - COURT).length() - gap).abs() < 0.001);
    }
}
