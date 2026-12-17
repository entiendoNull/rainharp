//! Surface shared with art/realm.py. The slopes, wind patches and sight rays use
//! the very same two triangles per cell as the renderer.
use crate::{ward::ease, Walk};
use exact_game_core::{
    math::{cos, sin, Pose, Quat, Vec3},
    Data,
};

const GRID: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ground.bin"));
#[allow(
    clippy::excessive_precision,
    clippy::approx_constant,
    reason = "The generated colliders use the terrain exporter's fixed decimal precision."
)]
pub const COVER: &[[f32; 4]] = include!(concat!(env!("OUT_DIR"), "/rocks.rs"));
pub const POOLS: &[[f32; 5]] = include!(concat!(env!("OUT_DIR"), "/pools.rs"));
pub fn waterline(p: Vec3) -> Option<f32> {
    for &[x, z, rx, rz, y] in POOLS {
        let u = (p.x - x) / rx;
        let v = (p.z - z) / rz;
        if u * u + v * v < 1.48 && ground(p.x, p.z) < y {
            return Some(y);
        }
    }
    None
}
pub fn width(x: f32) -> f32 {
    2.08 + 0.38 * sin(x * 0.13) + 0.22 * sin(x * 0.47) + 0.13 * cos(x * 0.87)
}
pub const PASS: f32 = 193.;
pub const FOOTHILLS: f32 = 434.;
pub const MOUTH: f32 = 773.;
pub const BELLS: [(f32, f32); 3] = [(904., -44.), (866., 38.), (913., 0.)];
pub const END: f32 = 1004.;
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Realm {
    pub region: u32,
    pub from: u32,
    pub banner: u32,
    pub tension: f32,
    pub hold: u32,
    pub rings: [[f32; 4]; 6],
    pub next: u32,
    pub flight: u32,
    pub bells: u32,
    pub chime: u32,
    pub alarm: u32,
}
impl Realm {
    pub fn listen(&mut self, p: Vec3, cues: &mut crate::quest::Cues) {
        self.chime = self.chime.saturating_sub(1);
        self.alarm = self.alarm.saturating_sub(1);
        if p.x < 800. {
            return;
        }
        for (i, (x, z)) in BELLS.into_iter().enumerate() {
            if self.bells & (1 << i) == 0 && (point(x, z) - p).length() < 2.4 {
                self.bells |= 1 << i;
                self.chime = 224;
                cues.push("resolve");
            }
        }
    }
    pub fn flush_herons(&mut self, p: Vec3, velocity: Vec3, cues: &mut crate::quest::Cues) {
        let to_ford = crate::quest::COURT - p;
        let d = to_ford.length();
        // Let the flock hear a galloping approach before the first hoof enters the pool.
        let closing = velocity.dot(to_ford.normalize_or_zero()).clamp(0., 11.6);
        if d > 104. {
            self.flight = 0;
        } else if d < 8.6 + 0.39 * closing || self.flight > 0 {
            self.flight = (self.flight + 1).min(540);
            if matches!(self.flight, 13 | 26 | 52 | 81) {
                cues.push("wings");
            }
        }
    }

    pub fn ripple(&mut self, p: Vec3, hoof: bool) {
        self.rings[self.next as usize] = [p.x, p.z, 0., if hoof { 1. } else { 0.76 }];
        self.next = (self.next + 1) % self.rings.len() as u32;
    }
    pub fn update(&mut self, x: f32, danger: bool) {
        for ring in &mut self.rings {
            ring[2] = (ring[2] + 1. / 60.).min(2.);
        }
        let after = match self.region {
            0 if x > PASS + 3. => 1,
            1 if x < PASS - 3. => 0,
            1 if x > FOOTHILLS + 3. => 2,
            2 if x < FOOTHILLS - 3. => 1,
            2 if x > MOUTH + 3. => 3,
            3 if x < MOUTH - 3. => 2,
            n => n,
        };
        if self.region != after {
            self.from = self.region;
            self.region = after;
            self.banner = 246;
        } else {
            self.banner = self.banner.saturating_sub(1);
        }
        if danger {
            self.hold = 5 * 60;
        }
        // Finish the crossfade even when the first impact ends the encounter.
        if self.hold > 0 {
            self.tension = (self.tension + 1. / 36.).min(1.);
            if !danger {
                self.hold -= 1;
            }
        } else {
            self.tension = (self.tension - 1. / 120.).max(0.);
        }
    }
}
fn on_bridge(x: f32, z: f32) -> bool {
    (836. ..896.).contains(&x) && (z + 44.).abs() <= 1.71
}
pub fn ground(x: f32, z: f32) -> f32 {
    if x <= 184. {
        // Match the three sloping courses of basalt cut into Ash Hollow.
        let [cx, cz, radius, _, _] = POOLS[0];
        let r = Vec3::new(x - cx, 0., z - cz).length();
        return -0.06 * (5. - 4. * r / radius).clamp(0., 3.);
    }
    if on_bridge(x, z) {
        const DECK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bridge.bin"));
        let u = (x - 836.) * 0.5;
        let i = u as usize;
        let height = |n: usize| f32::from_le_bytes(DECK[4 * n..4 * n + 4].try_into().unwrap());
        return height(i) + (height(i + 1) - height(i)) * (u - i as f32);
    }
    sample(x, z, |n| {
        let a = 4 * n;
        f32::from_le_bytes(GRID[a..a + 4].try_into().unwrap())
    })
}
fn coating(x: f32, z: f32, layer: usize) -> f32 {
    const MAP: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/cover.bin"));
    sample(x, z, |n| MAP[2 * n + layer] as f32) / 255.
}
fn sample(x: f32, z: f32, value: impl Fn(usize) -> f32) -> f32 {
    let u = ((x - 184.) * 0.5).clamp(0., 447.999);
    let v = ((192. - z) * 0.5).clamp(0., 191.999);
    let cell = u as usize * 193 + v as usize;
    let read = |n: usize| value(cell + n);
    let (a, b) = (u - u as usize as f32, v - v as usize as f32);
    if a + b <= 1. {
        read(0) * (1. - a - b) + read(193) * a + read(1) * b
    } else {
        read(194) * (a + b - 1.) + read(193) * (1. - b) + read(1) * (1. - a)
    }
}
pub fn point(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, ground(x, z), z)
}
pub(crate) fn under_roof(p: Vec3) -> bool {
    const ROOFS: &[[f32; 6]] = include!(concat!(env!("OUT_DIR"), "/roofs.rs"));
    ROOFS.iter().any(|&[x, z, y, w, d, h]| {
        (p.x - x).abs() < w + 0.24
            && (p.z - z).abs() < d + 0.24
            && p.y > y - 0.31
            && p.y < y + h + 0.32
    })
}
pub fn land(mut p: Vec3, r: f32) -> Vec3 {
    p.x = p.x.clamp(184., END);
    let plain = 4.5 + 126. * ease((p.x - 191.) / 44.);
    let neck = ease((p.x - 723.) / 35.) * (1. - ease((p.x - 782.) / 51.));
    let width = plain + (3.8 - plain) * neck;
    p.z = (p.z + 1.).clamp(-width, width) - 1.;
    for &[x, z, size, _] in COVER {
        if (x - p.x).abs() > size + r || (z - p.z).abs() > size + r {
            continue;
        }
        let d = Vec3::new(p.x - x, 0., p.z - z);
        if d.length_squared() < (size + r) * (size + r) {
            p = Vec3::new(x, 0., z)
                + if d.length_squared() < 0.00001 {
                    Vec3::Z
                } else {
                    d.normalize_or_zero()
                } * (size + r);
        }
    }
    // A continuous rail keeps a mount moving along the deck without catching on each post.
    if (836. ..896.).contains(&p.x) && (p.z + 44.).abs() < 4. {
        let rail = Vec3::new(
            p.x.clamp(838., 894.),
            0.,
            -44. + 1.71 * (p.z + 44.).signum(),
        );
        let delta = Vec3::new(p.x, 0., p.z) - rail;
        if delta.length_squared() < (r + 0.075) * (r + 0.075) {
            p = rail + delta.normalize_or_zero() * (r + 0.075);
        }
    }
    point(p.x.clamp(184., END), (p.z + 1.).clamp(-width, width) - 1.)
}
// Keep both movement and targeting on the near side of a crag.
pub fn visible(a: Vec3, b: Vec3) -> bool {
    let d = b - a;
    let flat = Vec3::new(d.x, 0., d.z);
    let n = flat.length_squared().max(0.0001);
    for &[x, z, r, h] in COVER {
        if x < a.x.min(b.x) - r
            || x > a.x.max(b.x) + r
            || z < a.z.min(b.z) - r
            || z > a.z.max(b.z) + r
        {
            continue;
        }
        let delta = Vec3::new(x - a.x, 0., z - a.z);
        let t = (flat.dot(delta) / n).clamp(0., 1.);
        if (delta - flat * t).length_squared() < r * r && a.y + d.y * t < ground(x, z) + h {
            return false;
        }
    }
    let count = (n.sqrt() * 1.25) as u32 + 1;
    for i in 1..count {
        let q = a + d * (i as f32 / count as f32);
        if q.y < ground(q.x, q.z) + 0.02 {
            return false;
        }
    }
    true
}
#[allow(
    clippy::excessive_precision,
    reason = "The generated poses use the same precision as the terrain export."
)]
const TREES: &[(&str, &str, [f32; 4])] = include!(concat!(env!("OUT_DIR"), "/trees.rs"));
pub fn grove(s: &Walk, mut add: impl FnMut(&'static str, usize, Pose)) {
    if s.position.x < 35. {
        return;
    }
    for (id, &(name, extra, [x, z, scale, angle])) in TREES.iter().enumerate() {
        let at = point(x, z);
        let distance = (at - s.position).length();
        let size = scale * ease((distance - 296.) / -70.);
        if size < 0.003 {
            continue;
        }
        let pose = Pose {
            translation: at,
            rotation: Quat::from_axis_angle(Vec3::Y, angle),
            scale: Vec3::ONE * size,
        };
        if name.starts_with("@oak") {
            add(name, id, pose);
            if distance < 38. + 16. * scale {
                add(extra, id, pose);
            }
        } else {
            add(
                if distance > 32. + 13. * scale {
                    extra
                } else {
                    name
                },
                id,
                pose,
            );
        }
    }
}
pub fn strike_surface(origin: Vec3, tip: Vec3) -> Option<&'static str> {
    for &[x, z, r, h] in COVER {
        if (tip.x - x) * (tip.x - x) + (tip.z - z) * (tip.z - z) < (r + 0.28) * (r + 0.28)
            && tip.y < ground(x, z) + h
        {
            return Some(
                if TREES
                    .iter()
                    .any(|&(_, _, [a, b, _, _])| (a - x).abs() + (b - z).abs() < 0.001)
                {
                    "wood"
                } else {
                    "rock"
                },
            );
        }
    }
    if origin.x > 184. && tip.y <= ground(tip.x, tip.z) + 0.06 {
        Some("rock")
    } else {
        None
    }
}
fn trail(x: f32) -> f32 {
    ease((x - 199.) / 70.) * (7. * sin((x - 209.) / 34.) + 5. * sin((x - 215.) / 22.))
}
pub fn surface(p: Vec3) -> &'static str {
    if waterline(p).is_some() {
        "water"
    } else if p.x > 760. {
        // The pass is higher than the temple. Use the built surfaces, then
        // the mud path and green banks from vhar.tint, independent of elevation.
        if on_bridge(p.x, p.z) {
            "wood"
        } else if (p.x - 920.).abs() <= 30. && p.z.abs() <= 30.
            || (p.x - 866.).abs() <= 4.3 && (p.z - 38.).abs() <= 4.3
            || (p.x - 904.).abs() <= 8. && (p.z + 44.).abs() <= 5.
            || (867. ..887.).contains(&p.x) && (p.z.abs() - 11.).abs() < 1.05
        {
            "stone"
        } else if p.x < 840. && p.z.abs() < 4. {
            "dirt"
        } else {
            "grass"
        }
    } else if p.x < 56. || (168.0..=185.).contains(&p.x) {
        "stone"
    } else if p.x < 197. || coating(p.x, p.z, 1) > 0.42 {
        "dirt"
    } else if coating(p.x, p.z, 0) >= 0.49 {
        "ice"
    } else {
        "grass"
    }
}
pub fn pasture(p: Vec3) -> bool {
    surface(p) == "grass"
}
pub(crate) fn gust(at: Vec3, tick: u32) -> f32 {
    let wave = 0.34 * at.x + 0.26 * at.z - 2.8 * (tick % 60000) as f32 / 60.;
    ease((sin(wave + 0.47 * cos(wave * 0.53)) + 0.32) * 0.77)
}

fn pressure(s: &Walk, at: Vec3) -> Vec3 {
    let q = s.quest;
    let mut lean = Vec3::new(0.21, 0., 0.17) * gust(at, s.ticks);
    let offset = at - s.position;
    let radial = Vec3::new(offset.x, 0., offset.z);
    let radius = radial.length();
    let axis = radial.normalize_or_zero();
    if q.resonance > 0 {
        let v = at - q.spring;
        let v = Vec3::new(v.x, 0., v.z);
        let life = q.resonance as f32 / 64.;
        let crest = 0.38 + 5.29 * (1. - life * life * life * life);
        let wave = crest - v.length();
        let fold = ease((wave + 0.58) / 0.8) * ease((2.35 - wave) / 2.12);
        lean += v.normalize_or_zero() * (1.28 * fold * ease(life * 2.7));
    }
    if q.finishing() {
        let age = q.pose_frame() - q.contact_frame() as f32;
        let sweep = ease((age + 2.) / 6.) * ease((25. - age) / 19.) * ease((3.5 - radius) / 1.4);
        lean += (axis + Vec3::Y.cross(axis) * 0.46) * sweep;
    }
    if s.gait > 0.1 {
        let dir = s.velocity.normalize_or_zero();
        let trail = -radial.dot(dir);
        let width = radial.dot(Vec3::Y.cross(dir));
        let wake = ease((trail + 1.5) / 1.45)
            * ease((s.gait * 0.46 + 0.9 - trail) / (s.gait * 0.46 + 0.65));
        lean += (axis - dir * 0.46) * (wake * ease(1.48 - width.abs()) * ease(s.gait / 4.));
    }
    lean
}

fn stalks(s: &Walk, mut add: impl FnMut(&'static str, usize, Pose)) {
    const STEP: f32 = 0.79;
    const RADIUS: f32 = 11.6;
    let x = (s.position.x / STEP).round() as i32;
    let z = (s.position.z / STEP).round() as i32;
    for i in x - 15..=x + 15 {
        for j in z - 15..=z + 15 {
            let phase = i as f32 * 23.61 + j as f32 * 11.037;
            let at = point(
                i as f32 * STEP + 0.29 * sin(phase),
                j as f32 * STEP + 0.27 * cos(phase * 1.1),
            );
            // A galloping stride crosses nearly 20 cm per tick. Bound the
            // growth over that distance even halfway through the fade.
            let amount = ((RADIUS - (at - s.position).length()) / 9.9).clamp(0., 1.)
                * ease((36. - at.y) / 6.);
            if amount <= 0. || at.x < 197. || !pasture(at) {
                continue;
            }
            let lean = pressure(s, at);
            let bend = if lean.length_squared() > 0.00001 {
                Quat::from_axis_angle(
                    Vec3::Y.cross(lean).normalize_or_zero(),
                    lean.length().min(1.32),
                )
            } else {
                Quat::IDENTITY
            };
            add(
                "@tuft",
                (i * 1024 + j + 512) as usize,
                Pose {
                    translation: at - Vec3::Y * 0.023,
                    rotation: bend * Quat::from_axis_angle(Vec3::Y, phase),
                    scale: Vec3::ONE * (amount * (0.91 + 0.23 * sin(phase * 0.76))),
                },
            );
        }
    }
}

pub fn grass(s: &Walk, mut add: impl FnMut(&'static str, usize, Pose)) {
    if s.position.x < 84. {
        return;
    }
    if s.position.x > 185. && s.position.y < 48. {
        stalks(s, &mut add);
    }
    let centre = (s.position.x / 1.49).round() as i32;
    for i in centre - 46..=centre + 46 {
        let x = i as f32 * 1.49;
        if !(197.0..=764.).contains(&x) {
            continue;
        }
        for k in 0..4 {
            let id = (i * 4 + k) as usize;
            let phase = id as f32 * 13.384;
            let x = x + 0.261 * cos(phase * 0.49);
            let edge = if k < 2 { 0.411 } else { 1.86 };
            let z = -trail(x)
                + (width(x) + edge + 0.46 * sin(phase)) * if k % 2 == 0 { 1. } else { -1. };
            let at = point(x, z);
            let d = (at - s.position).length();
            if d > 66. || at.y > 61. || waterline(at).is_some() {
                continue;
            }
            let amount = ease((66. - d) / 21.)
                * (if k < 2 { 0.51 } else { 0.91 })
                * (0.78 + 0.32 * cos(phase));
            if amount < 0.005 {
                continue;
            }
            add(
                if x < 465. { "@verge0" } else { "@verge1" },
                id,
                Pose {
                    translation: at - Vec3::Y * 0.025,
                    rotation: Quat::from_axis_angle(Vec3::Y, phase),
                    scale: Vec3::new(1., amount, 1.),
                },
            );
        }
    }
    // Overlap two continuous height envelopes. Keep origins and instance
    // identities in world space so the wind never restarts with a cell change.
    for (spacing, radius, ring) in [(4., 50., 13), (8., 112., 14)] {
        let coarse = spacing > 4.;
        let cx = (s.position.x / spacing).round() as i32;
        let cz = (s.position.z / spacing).round() as i32;
        for i in cx - ring..=cx + ring {
            let x = i as f32 * spacing;
            if !(196.0..=748.0).contains(&x) {
                continue;
            }
            let path = trail(x);
            for j in cz - ring..=cz + ring {
                let id = (i * 257 + j + 100) as usize;
                let z = j as f32 * spacing;
                if z.abs() > 187. {
                    continue;
                }
                let at = point(x, z);
                let d = (at - s.position).length();
                if d >= radius || at.y > 68. {
                    continue;
                }
                let fade = if coarse {
                    ease((d - 17.) / 20.) * ease((radius - d) / 52.)
                } else {
                    ease((radius - d) / 25.)
                };
                let exposed = if at.y < 34. {
                    1.
                } else {
                    ease((0.49 - coating(x, z, 0)) / 0.24)
                };
                let life = fade * exposed * (1. - ease((at.y - 47.) / 21.));
                let mut bank = 1.0_f32;
                for &[a, b, rx, rz, _] in POOLS {
                    if (a - x).abs() > rx + 12. || (b - z).abs() > rz + 12. {
                        continue;
                    }
                    let u = (x - a) / rx;
                    let v = (z - b) / rz;
                    bank = bank.min(ease(
                        ((u * u + v * v).sqrt() - 0.94 - 0.037 * spacing) / 0.42,
                    ));
                }
                let pressure = if !coarse && d < 26. {
                    pressure(s, at).length().min(1.) * ease((26. - d) / 8.)
                } else {
                    0.
                };
                let amount = life
                    * (1. - 0.41 * pressure)
                    * bank
                    * ease(((z + path).abs() - width(x) + 0.4) / 2.9);
                if amount < 0.008 {
                    continue;
                }
                let r = spacing * 0.25;
                let up = Vec3::new(
                    ground(x - r, z) - ground(x + r, z),
                    2. * r,
                    ground(x, z - r) - ground(x, z + r),
                )
                .normalize_or_zero();
                let right = up.cross(Vec3::Z).normalize_or_zero();
                let phase = id as f32 * 1.14;
                let kind = match (coarse, x > 464.) {
                    (true, true) => "@heath",
                    (true, false) => "@meadow",
                    (false, true) => "@wheat2",
                    _ if cos(phase) > 0. => "@wheat0",
                    _ => "@wheat1",
                };
                // Sink the roots as they fade so uneven ground cannot leave
                // a floating strip at the perimeter.
                let tuck = 0.026 + (1. - life) * (if coarse { 0.17 } else { 0.067 });
                add(
                    kind,
                    id,
                    Pose {
                        translation: at - Vec3::Y * tuck,
                        rotation: Quat::from_columns(right, up, right.cross(up)),
                        scale: Vec3::new(1., amount * (0.91 + 0.21 * sin(phase)), 1.),
                    },
                );
            }
        }
    }
}

#[test]
fn the_root_walk_has_two_rails_and_water_on_both_sides() {
    for x in [851., 867., 884.] {
        assert!(ground(x, -44.) > 52.);
        for side in [-1., 1.] {
            let outside = land(point(x, -44. + side * 2.7), 0.35);
            assert!(waterline(outside).is_some(), "{outside:?}");
            let inside = land(point(x, -44. + side * 1.6), 0.35);
            assert!((inside.z + 44.).abs() < 1.34);
            assert!(inside.y > 51.9);
        }
    }
}
