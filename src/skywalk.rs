//! Cross sections exported with the mesh. X, Z, floor, outward normal and half-width.
use exact_game_core::math::Vec3;
const ROWS: &[[f32; 6]] = include!(concat!(env!("OUT_DIR"), "/skywalk.rs"));

fn center(r: &[f32; 6]) -> Vec3 {
    Vec3::new(r[0], 0., r[1])
}
fn side(r: &[f32; 6]) -> Vec3 {
    Vec3::new(r[3], 0., r[4])
}
fn along(r: &[f32; 6]) -> Vec3 {
    Vec3::new(r[4], 0., -r[3])
}

fn project(p: Vec3, a: Vec3, b: Vec3) -> (Vec3, f32) {
    let v = b - a;
    let u = ((p - a).dot(v) / v.length_squared()).clamp(0., 1.);
    (a + v * u, u)
}

pub fn floor(p: Vec3) -> Option<Vec3> {
    if p.z > -1.9 || p.x > 27.5 || p.x < -17. {
        return None;
    }
    let flat = Vec3::new(p.x, 0., p.z);
    let mut best = None;
    let mut gap = 2.25;
    let garden = flat - Vec3::new(7., 0., -47.4);
    if garden.length_squared() < 81. {
        let c = Vec3::new(7., 12., -47.4);
        let mut at = c + garden.normalize_or_zero() * garden.length().min(7.21);
        let delta = at - SPRING;
        if delta.length() < 2.49 {
            at = SPRING + delta.normalize_or_zero() * 2.49;
        }
        for npc in crate::market::GARDEN_PAIR {
            let away = at - npc;
            if away.length() < 0.63 {
                at = npc + away.normalize_or_zero() * 0.63;
            }
        }
        gap = (flat + Vec3::Y * 12. - at).length_squared();
        if gap < 0.000001 {
            return Some(flat + Vec3::Y * 12.);
        }
        best = Some(at);
    }
    for pair in ROWS.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let (l, r) = (center(a), center(b));
        let delta = flat - l;
        if delta.length_squared() > 49. {
            continue;
        }
        let d0 = delta.dot(along(a));
        let d1 = (r - flat).dot(along(b));
        let s = if delta.dot(side(a)) > 0. { 1. } else { -1. };
        let left = l + side(a) * (s * (a[5] - 0.39));
        let right = r + side(b) * (s * (b[5] - 0.39));
        // The signed distances to the two cross sections interpolate elevation
        // across the entire course, including the inside of a turn.
        if d0 >= 0. && d1 >= 0. {
            let edge = right - left;
            if (flat - left).dot(Vec3::new(-edge.z, 0., edge.x)) * s <= 0. {
                let t = d0 / (d0 + d1);
                return Some(Vec3::new(p.x, a[2] + (b[2] - a[2]) * t, p.z));
            }
        }
        let (q, t) = project(flat, left, right);
        let d = (flat - q).length_squared();
        if d < gap {
            gap = d;
            best = Some(Vec3::new(q.x, a[2] + (b[2] - a[2]) * t, q.z));
        }
    }
    best
}

// Let the lens follow a rise in either direction. A sideways look remains level.
pub fn incline(p: Vec3, dir: Vec3) -> f32 {
    if p.y <= 0. {
        return 0.;
    }
    let mut slope = 0.;
    let mut weight = 0.;
    let flat = Vec3::new(p.x, 0., p.z);
    for pair in ROWS.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let d = flat - center(a);
        let w = (1. - d.length_squared() / 18.).max(0.);
        if w > 0. {
            let v = center(b) - center(a);
            slope += w * w * (b[2] - a[2]) * dir.dot(v) / v.length_squared();
            weight += w * w;
        }
    }
    slope / weight.max(0.01) * (p.y * 2.).min(1.)
}

pub const SPRING: Vec3 = Vec3::new(7., 12., -48.35);

pub fn bloom(p: Vec3) -> f32 {
    crate::ward::ease((8.5 - (p - SPRING).length()) / 5.6)
}

// The timing run feeds ordinary movement down the centre of the grade.
// Only its starting point is placed directly.
pub fn tour(w: &mut crate::Walk) -> Vec3 {
    let last = ROWS.len() - 1;
    let returning = (w.ticks - 1) % 3000 >= 1500;
    let t = (w.ticks - 1) % 1500;
    let f = ((t as f32 + 15.) / 1230.).min(1.);
    let course = last as f32 * if returning { 1. - f } else { f };
    let index = course as usize;
    let forward = returning == (t > 1360);
    let at = |i| center(&ROWS[i]);
    if w.ticks == 1 {
        w.position = at(0);
        w.yaw = crate::quest::angle(at(4) - at(0));
        w.heading = w.yaw;
        w.pitch = -0.08;
    }
    let toward = if forward {
        index.saturating_add(5).min(last)
    } else {
        index.saturating_sub(5)
    };
    let tangent = at(toward) - at(index);
    if tangent.length_squared() > 0. {
        w.yaw = crate::quest::turn(w.yaw, crate::quest::angle(tangent), 0.032);
    }
    let ahead = at(index) + (at((index + 1).min(last)) - at(index)) * (course - index as f32);
    let aim = ahead - Vec3::new(w.position.x, 0., w.position.z);
    if aim.length_squared() < 0.014 {
        Vec3::ZERO
    } else {
        aim
    }
}
