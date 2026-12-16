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
    reason = "The generated colliders use the terrain exporter's fixed decimal precision."
)]
pub const COVER: &[[f32; 4]] = include!(concat!(env!("OUT_DIR"), "/rocks.rs"));
pub const PASS: f32 = 193.;
pub const FOOTHILLS: f32 = 434.;
pub const END: f32 = 744.;
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Realm {
    pub region: u32,
    pub from: u32,
    pub banner: u32,
    pub tension: f32,
}
impl Realm {
    pub fn update(&mut self, x: f32, danger: bool) {
        let after = match self.region {
            0 if x > PASS + 3. => 1,
            1 if x < PASS - 3. => 0,
            1 if x > FOOTHILLS + 3. => 2,
            2 if x < FOOTHILLS - 3. => 1,
            n => n,
        };
        if self.region != after {
            self.from = self.region;
            self.region = after;
            self.banner = 246;
        } else {
            self.banner = self.banner.saturating_sub(1);
        }
        self.tension = (self.tension + if danger { 0.018 } else { -0.006 }).clamp(0., 1.);
    }
}
pub fn ground(x: f32, z: f32) -> f32 {
    if x <= 184. {
        return 0.;
    }
    let u = ((x - 184.) * 0.5).clamp(0., 319.999);
    let v = ((192. - z) * 0.5).clamp(0., 191.999);
    let cell = (u as usize * 193 + v as usize) * 4;
    let read = |n: usize| {
        let a = cell + 4 * n;
        f32::from_le_bytes(GRID[a..a + 4].try_into().unwrap())
    };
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
pub fn land(mut p: Vec3, r: f32) -> Vec3 {
    p.x = p.x.clamp(184., END);
    let width = 4.5 + 126. * ease((p.x - 191.) / 44.);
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
pub fn grass(s: &Walk, mut add: impl FnMut(&'static str, usize, Pose)) {
    if s.position.x < 154. {
        return;
    }
    let cx = (s.position.x / 4.).round() as i32;
    let cz = (s.position.z / 4.).round() as i32;
    for i in cx - 10..=cx + 10 {
        let x = i as f32 * 4.;
        if x < 196. || x > 778. {
            continue;
        }
        let path =
            ease((x - 199.) / 70.) * (7. * sin((x - 209.) / 34.) + 5. * sin((x - 215.) / 22.));
        for j in cz - 10..=cz + 10 {
            let id = (i * 257 + j + 100) as usize;
            let z = j as f32 * 4.;
            let h = ground(x, z);
            let d = Vec3::new(x, h, z) - s.position;
            if d.length_squared() >= 1600. || h > 68. {
                continue;
            }
            let life = ease((40. - d.length()) / 13.) * (1. - ease((h - 41.) / 27.));
            let amount = life * (0.06 + 0.94 * ease(((z + path).abs() - 0.65) / 3.2));
            if amount < 0.015 {
                continue;
            }
            let up = Vec3::new(
                ground(x - 1., z) - ground(x + 1., z),
                2.,
                ground(x, z - 1.) - ground(x, z + 1.),
            )
            .normalize_or_zero();
            let right = up.cross(Vec3::Z).normalize_or_zero();
            let phase = id as f32 * 1.14;
            let kind = if x > 464. {
                "@wheat2"
            } else if cos(phase) > 0. {
                "@wheat0"
            } else {
                "@wheat1"
            };
            add(
                kind,
                id,
                Pose {
                    translation: Vec3::new(x, h - 0.026, z),
                    rotation: Quat::from_columns(right, up, right.cross(up)),
                    scale: Vec3::new(1., amount * (0.91 + 0.21 * sin(phase)), 1.),
                },
            );
        }
    }
}
