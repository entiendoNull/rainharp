//! A market route guides each walker. Only accepted steps advance the gait.
use crate::{
    quest::{angle, turn},
    ward::ease,
    Walk,
};
use exact_game_core::math::{Pose, Quat, Vec3};
use std::f32::consts::PI;

// Endpoints, in walking order. Stagger the pauses at stalls and overlooks.
const ROUTES: &[(f32, f32, f32, f32)] = &[
    (25.2, -2.14, 31.7, -2.14),
    (26.4, 0.11, 35., 0.11),
    (30.9, -8.7, 30.9, 6.6),
    (32.4, 6.9, 32.4, -9.6),
    (43.51, -7.9, 43.51, 7.6),
    (31.7, -10.61, 42.6, -10.61),
    (52., -9.34, 40.5, -9.34),
    (45., 8.32, 31.8, 8.32),
    (42.8, 7.46, 52., 7.46),
    (32.2, -5.34, 49., -5.34),
    (52.5, -2.24, 32.8, -2.24),
    (53., 0.15, 35.9, 0.15),
    (34., 2.58, 37., 2.58),
    (43.2, 2.38, 51., 2.38),
    (52.6, 7.23, 52.6, -8.61),
    (51.4, -9.68, 51.4, 8.3),
    (41.9, -7.63, 41.9, -3.82),
];
// Each group looks into its own circle, leaving the gate, stables and
// walkway open. Their feet stay planted throughout an exchange.
pub const NEIGHBOURS: &[(f32, f32)] = &[
    (34.15, -3.47),
    (35.21, -4.38),
    (44.36, 3.65),
    (45.99, 3.94),
    (44.86, 5.26),
    (40.04, -8.71),
    (41.36, -8.26),
];

#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub clip: &'static str,
    pub frame: f32,
    pub rate: f32,
    pub weight: f32,
}

fn exchange(ticks: u32, i: usize) -> (f32, Motion) {
    let (first, size, period, offset) = match i {
        0..=1 => (0, 2, 293, 182),
        2..=4 => (2, 3, 281, 516),
        _ => (5, 2, 327, 67),
    };
    let clock = ticks as usize % (period * size * 2) + offset;
    let slot = clock / period;
    let speaker = first + slot % size;
    let listener = (speaker + 1 - first) % size + first;
    let (x, z) = NEIGHBOURS[i];
    let (cx, cz) = NEIGHBOURS[first..first + size]
        .iter()
        .fold((0., 0.), |(a, b), &(u, v)| {
            (a + u / size as f32, b + v / size as f32)
        });
    let lead = if i == speaker { listener } else { speaker };
    let (tx, tz) = NEIGHBOURS[lead];
    let mid = angle(Vec3::new(cx - x, 0., cz - z));
    let delay = if i == speaker || i == listener {
        0.
    } else {
        37.
    };
    let t = (clock % period) as f32 - delay;
    let weight = ease(t / 24.) * ease((240. - t) / 34.);
    let face = turn(mid, angle(Vec3::new(tx - x, 0., tz - z)), 0.32 * weight);
    let clip = if i != speaker {
        "listen"
    } else if (slot / size + i) % 2 == 0 {
        "speak"
    } else {
        "reply"
    };
    (
        face,
        Motion {
            clip,
            frame: t.clamp(0., 239.),
            rate: 1.,
            weight,
        },
    )
}
fn place(i: usize, at: Vec3, face: f32) -> Pose {
    let h = 0.947 + (i * 3 % 7) as f32 * 0.023;
    Pose {
        translation: at,
        rotation: Quat::from_axis_angle(Vec3::Y, PI - face),
        scale: Vec3::new(h * (0.92 + 0.066 * (i % 4) as f32), h, h),
    }
}

pub const GARDEN_PAIR: [Vec3; 2] = [Vec3::new(11.25, 12., -46.57), Vec3::new(12.24, 12., -47.69)];

pub fn residents(s: &Walk, mut visit: impl FnMut(usize, usize, Pose, Motion)) {
    if s.position.x > 98. {
        return;
    }
    if s.position.z < -17. {
        for (i, &at) in GARDEN_PAIR.iter().enumerate() {
            let (_, motion) = exchange(s.ticks.wrapping_add(276), i);
            let id = NEIGHBOURS.len() + ROUTES.len() + i;
            let face = angle(GARDEN_PAIR[1 - i] - at);
            visit(id, [0, 3][i], place(id, at, face), motion);
        }
    }
    for (i, &(x, z)) in NEIGHBOURS.iter().enumerate() {
        let at = Vec3::new(x, 0., z);
        if (at - s.position).length() <= 47. {
            let (face, motion) = exchange(s.ticks, i);
            visit(i, i, place(i, at, face), motion);
        }
    }
    // Reuse a costume on distant routes, never swap one during a crossing.
    const LOOK: [usize; ROUTES.len()] = [7, 3, 4, 2, 7, 3, 4, 5, 6, 5, 6, 5, 1, 0, 1, 7, 2];
    for (i, w) in s.market.0.iter().enumerate() {
        if (w.at - s.position).length() > 47. {
            continue;
        }
        let id = i + NEIGHBOURS.len();
        let pose = place(id, w.at, w.face);
        visit(
            id,
            LOOK[i],
            pose,
            Motion {
                clip: "hero-gait",
                frame: w.stride * 60.,
                rate: w.speed / (1.54 * pose.scale.y / 1.09),
                weight: ease(w.speed / pace(i)),
            },
        );
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, exact_game_core::Data)]
struct Walker {
    at: Vec3,
    face: f32,
    stride: f32,
    speed: f32,
    pause: u32,
    waiting: u32,
    back: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
pub struct Market([Walker; ROUTES.len()]);

fn lane(i: usize) -> (Vec3, Vec3) {
    let (x, z, u, v) = ROUTES[i];
    (Vec3::new(x, 0., z), Vec3::new(u, 0., v))
}

fn pace(i: usize) -> f32 {
    1.09 + (i * 7 % 11) as f32 * 0.041
}

impl Default for Market {
    fn default() -> Self {
        let mut walkers = [Walker::default(); ROUTES.len()];
        for i in 0..ROUTES.len() {
            let (a, b) = lane(i);
            let back = i % 2 == 1;
            let face = angle(if back { a - b } else { b - a });
            for j in 0..20 {
                let t = ((i * 13 + j * 7 + 3) % 20) as f32 * 0.05;
                let at = a + (b - a) * t;
                if walkers[..i].iter().all(|w| (w.at - at).length() > 0.86)
                    && (at - Vec3::new(40., 0., 1.62)).length() > 1.62
                {
                    walkers[i] = Walker {
                        at,
                        face,
                        back,
                        stride: t,
                        ..Walker::default()
                    };
                    break;
                }
            }
        }
        Self(walkers)
    }
}

impl Walk {
    pub(crate) fn around_residents(&self, mut next: Vec3) -> Vec3 {
        if !(24.0..55.0).contains(&next.x) && !(next.x < 15. && next.z < -44.) {
            return next;
        }
        let original = next;
        let mut avoid = |at: Vec3| {
            let away = next - at;
            if away.length_squared() < 0.72 * 0.72 {
                next = at + away.normalize_or_zero() * 0.72;
            }
        };
        for w in &self.market.0 {
            avoid(w.at);
        }
        for &(x, z) in NEIGHBOURS {
            avoid(Vec3::new(x, 0., z));
        }
        for at in GARDEN_PAIR {
            avoid(at);
        }
        if next == original {
            next
        } else {
            crate::quest::walkable(self.position, next)
        }
    }

    pub fn walk_market(&mut self) {
        for i in 0..ROUTES.len() {
            let mut w = self.market.0[i];
            let (a, b) = lane(i);
            let goal = if w.back { a } else { b };
            let delta = goal - w.at;
            let lane = if w.back { a - b } else { b - a }.normalize_or_zero();
            // A walker who sidestepped someone can finish the route
            // alongside its endpoint, even if the exact spot is occupied.
            let remaining = delta.dot(lane);
            if remaining < 0.042 && w.pause == 0 {
                w.waiting = 0;
                w.pause = 115 + (i % 4) as u32 * 47;
                w.back = !w.back;
            }
            if w.pause > 0 {
                w.pause -= 1;
                if w.pause < 80 {
                    w.face = turn(w.face, angle(delta), 0.047);
                }
                w.speed = 0.;
                self.market.0[i] = w;
                continue;
            }
            // Look ahead along the lane. Two people meeting head-on both
            // keep right. Yield to crossing traffic inside the final stride.
            let right = Vec3::new(-lane.z, 0., lane.x);
            let mut wish = lane + right * delta.dot(right).clamp(-1., 1.);
            let mut obstacles = [(Vec3::ZERO, 0.); ROUTES.len() + 2];
            obstacles[0] = (self.position, if self.riding() { 1.68 } else { 0.87 });
            obstacles[1] = (self.rowan.at, 1.56);
            for (j, p) in self.market.0.iter().enumerate() {
                if j != i {
                    obstacles[2 + j] = (p.at, 0.68);
                }
            }
            for (p, r) in obstacles {
                let d = p - w.at;
                if r == 0. || d.length_squared() > (r + 1.4) * (r + 1.4) {
                    continue;
                }
                let across = d.dot(right);
                let along = d.dot(lane);
                if along > -0.12 && across.abs() < r + 0.14 {
                    let side = if across > 0.15 { -1. } else { 1. };
                    wish += right
                        * side
                        * (r + 0.14 - across.abs())
                        * ease((r + 1.4 - along) / 1.15)
                        * 2.8;
                }
            }
            let mut step = wish.normalize_or_zero()
                * (w.speed + 0.077).min(pace(i)).min((7. * remaining).sqrt())
                / 60.;
            for (p, r) in obstacles {
                let away = w.at - p;
                if r == 0. || away.length_squared() > (r + 0.04) * (r + 0.04) {
                    continue;
                }
                let n = away.normalize_or_zero();
                let limit = (r - away.length()).clamp(-0.04, 0.024);
                step += n * (limit - step.dot(n)).max(0.);
            }
            let clear = |next: Vec3| {
                obstacles.iter().all(|&(p, r)| {
                    r == 0. || (next - p).length() + 0.00001 >= r.min((w.at - p).length())
                })
            };
            let next = crate::quest::walkable(w.at, w.at + step);
            let travel = next - w.at;
            let length = travel.length();
            w.speed = 0.;
            // A collision can push the whole step sideways or backwards.
            // Yield instead of playing a stride for that correction.
            if length > 0.00005
                && length <= 0.038
                && travel.dot(lane) >= 0.35 * length
                && clear(next)
            {
                w.waiting = 0;
                w.at = next;
                w.speed = length * 60.;
                w.face = turn(w.face, angle(travel), 0.092);
                w.stride = (w.stride
                    + length * 1.09 / (1.54 * place(i + NEIGHBOURS.len(), next, w.face).scale.y))
                    % 1.;
            } else {
                // In a narrow doorway a pair can run out of room on both
                // sides. Let one walker turn back just as at a stall.
                w.waiting += 1;
                if w.waiting >= 36 + 9 * (i % 5) as u32 {
                    w.waiting = 0;
                    w.back = !w.back;
                    w.pause = 80;
                }
            }
            self.market.0[i] = w;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn market_conversations_alternate_with_listening_and_pauses() {
        for group in [0..2, 2..5, 5..7] {
            let mut turns = [false; 7];
            let mut pauses = 0;
            for t in (0..2200).step_by(9) {
                let mut speakers = 0;
                for id in group.clone() {
                    let (_, m) = exchange(t, id);
                    if m.clip != "listen" && m.weight > 0. {
                        turns[id] = true;
                        speakers += 1;
                    }
                }
                assert!(speakers <= 1);
                if speakers == 0 {
                    pauses += 1
                }
            }
            assert!(pauses > 20 && group.into_iter().all(|i| turns[i]));
        }
    }
}
