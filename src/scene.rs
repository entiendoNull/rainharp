use crate::{quest::*, ward, Walk};
use exact_game_3d::*;
use exact_game_core::math::{cos, sin, Pose, Quat, Vec3};
use exact_game_core::{components, Data, GlobalOut, ViewId, ViewTick};
use exact_game_post::{
    AmbientOcclusion, Bloom, ContactShadows, Effect, LookPreset, ParameterKind, Parameters, Post,
    SnippetField, ViewPost,
};
use exact_game_render_core::{Place, Renderer};

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct River {
    time: [f32; 4],
    levels: [f32; 4],
    hart: [f32; 4],
    warning: [f32; 4],
    palm: [f32; 4],
    aim: [f32; 4],
    flash: [f32; 4],
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Edge {
    amount: [f32; 4],
}
// Four spell uniforms leave four independent death plumes in the same depth pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Magic {
    ward: [f32; 4],
    source: [f32; 4],
    heart: [f32; 4],
    hand: [f32; 4],
    one: [f32; 4],
    two: [f32; 4],
    three: [f32; 4],
    four: [f32; 4],
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Pool {
    bank: [f32; 4],
    level: [f32; 4],
    one: [f32; 4],
    two: [f32; 4],
    three: [f32; 4],
    four: [f32; 4],
    five: [f32; 4],
    six: [f32; 4],
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Wake {
    origin: [f32; 4],
    tip: [f32; 4],
    one: [f32; 4],
    two: [f32; 4],
    three: [f32; 4],
    four: [f32; 4],
    five: [f32; 4],
    six: [f32; 4],
}
components! {looks:[River,Magic,Edge,Pool,Wake]}
impl Effect for Wake {
    const NAME: &'static str = "rainharp.wind";
    const GLOBALS: bool = true;
    const DEPTH: bool = true;
    const WGSL: &'static str = include_str!("wake.wgsl");
    const FIELDS: &'static [SnippetField] = &[
        SnippetField {
            name: "origin",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "tip",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "one",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "two",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "three",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "four",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "five",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "six",
            blend: ParameterKind::Blend,
        },
    ];
    fn parameters(&self, p: &mut Parameters) {
        p.vec4(self.origin);
        for xyz in [
            self.tip, self.one, self.two, self.three, self.four, self.five, self.six,
        ] {
            p.vec4(xyz);
        }
    }
}
fn wake(s: &Walk) -> Option<Wake> {
    let q = s.quest;
    if !q.finishing() {
        return None;
    }
    let age = q.pose_frame() - q.contact_frame() as f32;
    let spin = q.action == Action::Spin;
    let start = if spin { -12. } else { -8. };
    if age < start || age >= 22. {
        return None;
    }
    let strength = ward::ease((age - start) / 5.)
        * if spin {
            1.48 * ward::ease((14. - age) / 8.)
        } else {
            ward::ease((10. - age) / 6.)
        };
    let [tip, one, two, three, four, five, six] = std::array::from_fn(|i| {
        let f = q.frame - i as u32;
        let mut tip = ward::tip_at(s, f);
        if q.quarter != 0 {
            tip += (ward::tip_at(s, f + 1) - tip) * (0.25 * q.quarter as f32);
        }
        [tip.x, tip.y, tip.z, strength * (1. - i as f32 / 6.)]
    });
    let pos = s.position;
    Some(Wake {
        origin: [pos.x, pos.y, pos.z, age],
        tip,
        one,
        two,
        three,
        four,
        five,
        six,
    })
}
impl Effect for Pool {
    const NAME: &'static str = "rainharp.pool";
    const GLOBALS: bool = true;
    const DEPTH: bool = true;
    const WGSL: &'static str = concat!(include_str!("water.wgsl"), include_str!("pool.wgsl"));
    const FIELDS: &'static [SnippetField] = &[
        SnippetField {
            name: "bank",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "level",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "one",
            blend: ParameterKind::Step,
        },
        SnippetField {
            name: "two",
            blend: ParameterKind::Step,
        },
        SnippetField {
            name: "three",
            blend: ParameterKind::Step,
        },
        SnippetField {
            name: "four",
            blend: ParameterKind::Step,
        },
        SnippetField {
            name: "five",
            blend: ParameterKind::Step,
        },
        SnippetField {
            name: "six",
            blend: ParameterKind::Step,
        },
    ];
    fn parameters(&self, p: &mut Parameters) {
        for v in [
            self.bank, self.level, self.one, self.two, self.three, self.four, self.five, self.six,
        ] {
            p.vec4(v);
        }
    }
}
impl Effect for Magic {
    const NAME: &'static str = "rainharp.magic";
    const GLOBALS: bool = true;
    const DEPTH: bool = true;
    const WGSL: &'static str = include_str!("magic.wgsl");
    const FIELDS: &'static [SnippetField] = &[
        SnippetField {
            name: "ward",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "source",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "heart",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "hand",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "one",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "two",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "three",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "four",
            blend: ParameterKind::Blend,
        },
    ];
    fn parameters(&self, p: &mut Parameters) {
        p.vec4(self.ward);
        p.vec4(self.source);
        p.vec4(self.heart);
        p.vec4(self.hand);
        for plume in [self.one, self.two, self.three, self.four] {
            p.vec4(plume);
        }
    }
}

fn magic(s: &Walk) -> Option<Magic> {
    let q = s.quest;
    let drawing = q.action == Action::Draw && q.frame < 18;
    let mut smoke = [[0.; 4]; 4];
    // Corpses keep their own clocks even when combat focus changes.
    let mut count = 0;
    for h in &s.pack.hunters {
        if h.alive()
            || h.clock >= crate::hunt::SMOKE
            || (h.at - s.position).length_squared() > 65. * 65.
        {
            continue;
        }
        smoke[count] = [
            h.at.x,
            h.at.y,
            h.at.z,
            (h.clock + 1) as f32 / crate::hunt::SMOKE as f32,
        ];
        count += 1;
        if count == smoke.len() {
            break;
        }
    }
    if !drawing && q.shield == 0 && q.resonance == 0 && count == 0 {
        return None;
    }
    let center = if drawing {
        q.cast_point(s.position)
    } else {
        q.spring
    };
    let (a, charge) = if drawing {
        (ward::stream(s)?.0, (q.frame + 1) as f32 / 18.)
    } else {
        (Vec3::ZERO, 0.)
    };
    Some(Magic {
        ward: [s.position.x, s.position.z, q.veil_radius(), q.surge()],
        source: [
            s.position.y,
            center.y,
            if drawing {
                0.
            } else {
                q.resonance as f32 / 64.
            },
            s.ticks as f32 / 60.,
        ],
        heart: [center.x, center.z, charge, q.spell as f32],
        hand: [a.x, a.y, a.z, s.heading],
        one: smoke[0],
        two: smoke[1],
        three: smoke[2],
        four: smoke[3],
    })
}
impl Effect for Edge {
    const NAME: &'static str = "rainharp.edges";
    const GLOBALS: bool = true;
    const WGSL: &'static str = include_str!("edge.wgsl");
    const FIELDS: &'static [SnippetField] = &[SnippetField {
        name: "amount",
        blend: ParameterKind::Blend,
    }];
    fn parameters(&self, p: &mut Parameters) {
        p.vec4(self.amount);
    }
}
fn enabled(layer: &str) -> bool {
    option_env!("RAINHARP_SKIP") != Some(layer)
}

impl Effect for River {
    const NAME: &'static str = "rainharp.river";
    const GLOBALS: bool = true;
    const DEPTH: bool = true;
    const WGSL: &'static str = concat!(include_str!("water.wgsl"), include_str!("river.wgsl"));
    const FIELDS: &'static [SnippetField] = &[
        SnippetField {
            name: "time",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "levels",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "hart",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "warning",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "palm",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "aim",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "flash",
            blend: ParameterKind::Blend,
        },
    ];
    fn parameters(&self, p: &mut Parameters) {
        p.vec4(self.time);
        p.vec4(self.levels);
        p.vec4(self.hart);
        p.vec4(self.warning);
        p.vec4(self.palm);
        p.vec4(self.aim);
        p.vec4(self.flash);
    }
}
const LOW: bool =
    matches!(option_env!("EXACT_3D_QUALITY"),Some(v) if matches!(v.as_bytes(),b"low"));
fn batches(mut f: impl FnMut(u32, &str, &str, &[u8], &[u8])) {
    let mut data = &include_bytes!(concat!(env!("OUT_DIR"), "/terrace.mesh"))[..];
    let mut i = 0;
    while !data.is_empty() {
        let (hdr, rest) = data.split_at(48);
        let name = std::str::from_utf8(&hdr[..24])
            .unwrap()
            .trim_end_matches('\0');
        let kind = std::str::from_utf8(&hdr[24..40])
            .unwrap()
            .trim_end_matches('\0');
        let (v, rest) = rest.split_at(word(&hdr[40..]) * 28);
        let (ix, rest) = rest.split_at(word(&hdr[44..]) * 4);
        f(i, name, kind, v, ix);
        data = rest;
        i += 1;
    }
}
fn word(bytes: &[u8]) -> usize {
    u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize
}
fn vec(bytes: &[u8]) -> Vec3 {
    let at = |i| f32::from_bits(word(&bytes[i..]) as u32);
    Vec3::new(at(0), at(4), at(8))
}
fn material(name: &str, kind: &str) -> Material {
    let m = Material::new([1.; 3]).double_sided(true);
    let surface = match kind {
        "basalt" => m.pattern(SurfacePattern::Stone, 2.45, 0.49).roughness(0.82),
        "rush" => m.translucency(0.52).sway(0.42).roughness(0.85).casts(false),
        "radiance" => m.alpha(AlphaMode::Blended).casts(false).receives(false),
        "hide" => m
            .roughness(0.55)
            .pattern(SurfacePattern::Stone, 2.1, 0.21)
            .rim(0.19),
        "bud" => m.casts(false).emissive([10200., 110000., 21000.]),
        "vein" => m.casts(false).emissive([102000., 27800., 5400.]),
        "plume" => m
            .roughness(0.82)
            .rim(0.48)
            .translucency(0.47)
            .emissive([1400., 1800., 2180.]),
        "droplet" => m
            .casts(false)
            .roughness(0.13)
            .rim(0.5)
            .emissive([8900., 15800., 18300.]),
        "spray" => m.casts(false).emissive([20600., 86400., 115000.]),
        "silk" => m
            .translucency(0.48)
            .roughness(0.26)
            .rim(0.41)
            .emissive([250., 3100., 4800.]),
        "cloth" => m.roughness(0.86).rim(0.21),
        "banner" => m.roughness(0.78).translucency(0.16).rim(0.23).sway(0.86),
        "trim" => m.metallic(0.36).roughness(0.39),
        "stone" => m.roughness(0.64).pattern(SurfacePattern::Stone, 1.63, 0.14),
        "reed" => m.roughness(0.92).sway(7.7).translucency(0.63).casts(false),
        "canopy" => m.roughness(0.89).sway(0.024).translucency(0.42).pattern(
            SurfacePattern::Grass,
            1.84,
            0.68,
        ),
        "needles" => m.roughness(0.84).sway(0.04).translucency(0.34),
        "fir" => m.roughness(0.81).translucency(0.31),
        "heath" => m.roughness(0.97).pattern(SurfacePattern::Grass, 1.9, 0.62),
        "rock" => m.roughness(0.94).pattern(SurfacePattern::Stucco, 2.1, 0.61),
        "moss" => m.pattern(SurfacePattern::Grass, 1.4, 0.76),
        "bark" => m
            .roughness(0.93)
            .pattern(SurfacePattern::TimberY, 1.7, 0.66),
        "roof" => m
            .roughness(0.45)
            .metallic(0.22)
            .pattern(SurfacePattern::Shingles, 1.8, 0.35),
        "fronds" => m.translucency(0.46).sway(0.07).roughness(0.78).casts(false),
        "leaves" => m.translucency(0.46).sway(0.033).roughness(0.78),
        "gold" => m.metallic(0.62).roughness(0.32),
        "window" => m.emissive([32000., 15500., 3600.]).casts(false),
        "spark" => m.casts(false).emissive([110000., 35800., 6900.]),
        "rill" => m
            .roughness(0.13)
            .emissive([1700., 11000., 16000.])
            .casts(false),
        "water" => m.roughness(0.18).casts(false),
        "vista" => m.casts(false).receives(false),
        _ => m,
    };
    // These meshes are baked in world space. Wind uses height above the mesh origin.
    if name.starts_with("Vhar") && kind != "rush" {
        surface.sway(0.)
    } else {
        surface
    }
}
pub fn register(r: &mut Renderer) -> AnimationState {
    let mut solids = Solids::new();
    solids.cull();
    solids.lamps();
    if !LOW && enabled("kiln-shadow") {
        solids.local_shadows(LocalShadows::new().max_tiles(6));
    }
    solids.effects();
    solids.translucency();
    solids.dither_discard(false);
    solids.shadows(
        Shadows::new()
            .distance(52.)
            .size(if LOW { 768 } else { 1536 })
            .cascades(if LOW { 2 } else { 3 })
            .quality(if LOW {
                ShadowQuality::Standard
            } else {
                ShadowQuality::High
            })
            .filter_radius(1.7),
    );
    batches(|i, name, kind, v, ix| {
        let vertices = v
            .chunks_exact(28)
            .map(|p| {
                let (mut point, mut normal) = (vec(p), vec(&p[12..]));
                if kind == "rush" {
                    point = point - vec(v);
                } else if kind == "banner" {
                    // Exact weights wind by positive local height. Invert about the rail
                    // so the entire top row has zero weight, even high in the mountains.
                    let flip = |v: Vec3| Vec3::new(v.x, -v.y, -v.z);
                    point = flip(point - vec(v));
                    normal = flip(normal);
                }
                Vertex::new(point, normal).colour(p[24..28].try_into().unwrap())
            })
            .collect();
        let indices = ix.chunks_exact(4).map(|k| word(k) as u32).collect();
        assert_eq!(solids.shape(Shape { vertices, indices }), ShapeId(i));
        assert_eq!(solids.material(material(name, kind)), MaterialId(i));
    });
    let animation = crate::traveller::register(r, solids);
    r.add(
        Post::builtins()
            .lit()
            .effect::<AmbientOcclusion>()
            .effect::<ContactShadows>()
            .effect::<River>()
            .effect::<Pool>()
            .effect::<Wake>()
            .effect::<Magic>()
            .effect::<Bloom>()
            .effect::<Edge>(),
    );
    r.light(ViewId(0));
    r.add(exact_game_2d::Sprites::screen_hud().atlas(crate::hud::atlas()));
    animation
}
fn sun(x: f32) -> Vec3 {
    Vec3::new(-0.68, -0.82 + 0.52 * ward::ease((x - 749.) / 45.), 0.56).normalize_or_zero()
}
fn banner_pose(rail: Vec3, ticks: u32) -> Pose {
    let phase = ticks as f32 * (2.4 / 60.) + rail.x * 0.47 + rail.z * 0.63;
    let lift = 0.058
        + 0.063 * crate::realm::gust(rail, ticks)
        + 0.067 * sin(phase + 1.41)
        + 0.024 * sin(phase * 2.31 + 2.6);
    Pose {
        translation: rail,
        rotation: Quat::from_axis_angle(Vec3::Z, lift)
            * Quat::from_axis_angle(Vec3::X, std::f32::consts::PI),
        ..Pose::IDENTITY
    }
}
pub fn place(out: &mut GlobalOut, s: &Walk) {
    let wood = ward::ease((s.position.x - 55.) / 45.);
    let alpine = ward::ease((s.position.x - 397.) / 120.);
    let ash = ward::ease((s.position.x - 125.) / 43.)
        * (1. - ward::ease((s.position.x - 179.) / 28.))
        + alpine * 0.52;
    let mut l = Lighting::day();
    l.sun = Sun::new(sun(s.position.x), 121000. - 23000. * wood - 35000. * ash)
        .colour([1., 0.804, 0.554])
        .shadows(true);
    l.fill = Fill::new(Vec3::new(0.46, -0.73, -0.58), 8900.).colour([0.49, 0.77, 1.]);
    l.environment.zenith = [550., 4100., 9700.];
    l.environment.ground = [2450., 2300., 1650.];
    l.environment.ambient = 0.43 - 0.084 * ash;
    l.environment.horizon = [
        13300. - 4900. * ash,
        17600. - 11600. * ash,
        19600. - 14000. * ash,
    ];
    l.environment.fog = Fog {
        base: 3.,
        falloff: 0.012,
        density: 0.0017 + 0.0014 * wood + 0.0007 * ash,
    };
    if s.position.x > 175. {
        let w = ward::ease((s.position.x - 175.) / 61.);
        l.environment.fog.density *= 1. - 0.78 * w;
        l.environment.fog.base += s.position.y * 0.6;
        l.environment.ambient += w * (0.048 - 0.05 * alpine);
        l.environment.zenith = [550. + 1180. * w, 4100. + 1630. * w, 9700. + 4350. * w];
    }
    let hot = ward::ease((s.position.x - 749.) / 45.);
    let dusk = hot * ward::ease((s.position.x - 811.) / 64.);
    if hot > 0. {
        l.sun = Sun::new(sun(s.position.x), 79800. - 44000. * dusk)
            .colour([1., 0.804 - 0.18 * hot, 0.554 - 0.24 * hot])
            .shadows(true);
        l.environment.fog.base += 14. * hot;
        l.environment.fog.density *= 1. - 0.22 * hot;
        l.environment.horizon = [
            10752. - 2850. * hot,
            11568. - 2600. * dusk,
            12320. - 5200. * dusk,
        ];
        l.environment.zenith = [
            1730. - 1080. * hot,
            5730. - 3320. * hot,
            14050. - 6950. * hot,
        ];
        l.fill = Fill::new(Vec3::new(0.81, -0.55, 0.18), 19700.).colour([0.75, 0.93, 0.82]);
        l.environment.ambient += 0.045 * hot;
    }
    l.atmosphere.wind = [0.6, 0.56, 0.052, 2.4];
    l.present_with_atmosphere(out);
    batches(|i, name, kind, v, _| {
        if name.starts_with("@") || matches!(name, "Seed" | "Kiln sparks") {
            return;
        }
        if name.starts_with("Vhar") && s.position.x < 565. {
            return;
        }
        let wild = name.starts_with("Vhar")
            || name.starts_with("Field")
            || name.starts_with("Grove")
            || matches!(name, "Star vault" | "Veyrath skyline" | "Gates of the wind");
        if s.position.x > 336. && !wild && crate::forward(s.yaw).x > 0.68 {
            return;
        }
        if s.position.x < 91. && wild && crate::forward(s.yaw).x < 0.44 {
            return;
        }
        let pose = if kind == "rush" {
            Pose {
                translation: vec(v),
                ..Pose::IDENTITY
            }
        } else if kind == "banner" {
            banner_pose(vec(v), s.ticks)
        } else {
            Pose::IDENTITY
        };
        out.instance(&format!("{name}{i}"))
            .look(Place(pose))
            .look(Solid::new(ShapeId(i), MaterialId(i)));
    });
}
fn windup(out: &mut GlobalOut, s: &Walk, light: &ward::Charge, mesh: u32, coil: bool) {
    // Match the twin rotating veils in exact-rpg-demo, scaled to daylight.
    let ward::Charge {
        tip,
        bloom,
        gather,
        progress: t,
        colour,
    } = *light;
    let base = s.position + Vec3::Y * 0.035;
    let mut draw = |key: usize, pose, opacity: f32, brightness: f32, white: f32| {
        let tint = colour.map(|v| v + (1. - v) * white);
        let mut solid = Solid::new(ShapeId(mesh), MaterialId(mesh)).base([
            tint[0],
            tint[1],
            tint[2],
            opacity * bloom,
        ]);
        solid.over.emissive = Some(tint.map(|v| v * brightness));
        out.instance(&format!("charge/{mesh}/{key}"))
            .look(Place(pose))
            .look(solid);
    };
    if coil {
        for (i, (phase, size, alpha)) in [(0., 1.20, 0.95), (2.59, 0.83, 0.72)]
            .into_iter()
            .enumerate()
        {
            let scale = size * (0.78 + 0.30 * t - 0.48 * gather);
            let at = base + (tip - Vec3::Y * 0.46 - base) * (0.86 * gather);
            draw(
                i,
                Pose {
                    translation: at,
                    rotation: Quat::from_axis_angle(
                        Vec3::Y,
                        std::f32::consts::PI - s.heading + phase + t * (4.4 + phase * 0.25),
                    ),
                    scale: Vec3::new(scale, scale * (0.80 + t * 0.43), scale),
                },
                alpha * (1. - 0.48 * gather),
                111000. + 145000. * gather,
                0.068 * i as f32,
            );
        }
    } else {
        for i in 0..10 {
            let n = i as f32;
            let a = n * 2.39996 + t * (4. + n * 0.09);
            let v = n * 0.61 % 1.;
            let r = (0.68 + v * 0.56) * (0.78 + 0.40 * bloom);
            let orbit = base + Vec3::new(cos(a) * r, 0.27 + 0.68 * v + t * 0.35, sin(a) * r);
            let at = orbit + (tip - orbit) * (gather * (0.75 + 0.20 * (n * 0.34 % 1.)));
            let size = (0.040 + (n * 0.31 % 1.) * 0.053) * (1. - gather * 0.60) * bloom;
            draw(
                i,
                Pose {
                    translation: at,
                    rotation: Quat::from_axis_angle(Vec3::Y, -a)
                        * Quat::from_axis_angle(Vec3::X, -0.33),
                    scale: Vec3::new(0.34, 0.34, 1.86) * size,
                },
                0.93,
                161000.,
                0.08,
            );
        }
    }
}

pub fn moving(out: &mut GlobalOut, s: &Walk) {
    let t = s.ticks as f32 / 60.;
    let mut parts = Vec::new();
    if s.position.x > 35. {
        let camera = s.camera().pose;
        let facing = camera.rotation.rotate(-Vec3::Z);
        let ahead = |at: Vec3, r: f32| (at - camera.translation).dot(facing) > -r;
        crate::realm::grove(s, |n, k, p| {
            if ahead(p.translation, 34.) {
                parts.push((n, k, p))
            }
        });
        crate::realm::grass(s, |n, k, p| {
            if ahead(p.translation, 9.) {
                parts.push((n, k, p))
            }
        });
    }
    ward::parts(s, |n, k, p| parts.push((n, k, p)));
    ward::water(s, |n, k, p| parts.push((n, k, p)));
    let q = s.quest;
    let mut lamp = |name: &str, pos, colour, power| {
        out.instance(name)
            .look(Place(Pose {
                translation: pos,
                ..Pose::IDENTITY
            }))
            .look(Lamp::new(colour, power, 5.1));
    };
    if s.position.x < 55. && s.position.z < -30. {
        let open = crate::skywalk::bloom(s.position);
        lamp(
            "Spring",
            crate::skywalk::SPRING + Vec3::Y * (0.85 + 1.16 * open),
            [0.18, 0.84, 1.],
            12000. + open * (71000. + 9000. * sin(2.1 * t)),
        );
        lamp(
            "Crown",
            Vec3::new(7., 14.4, -33.5),
            [1., 0.56, 0.16],
            43000.,
        );
    }
    if (139. ..210.).contains(&s.position.x) {
        for (i, (x, z)) in [(183.7, -6.8), (183.7, 4.8), (171.8, -8.6), (171.8, 6.6)]
            .into_iter()
            .enumerate()
        {
            let flicker = 0.81 + 0.12 * sin(t * 16. + i as f32) + 0.07 * cos(t * 31.);
            lamp(
                &format!("Watchfire {i}"),
                Vec3::new(x, 1.73, z),
                [1., 0.19, 0.026],
                188000. * flicker,
            );
        }
    }
    if s.position.x > 750. {
        for (i, (x, z)) in crate::realm::BELLS.into_iter().enumerate() {
            let rung = s.realm.bells & (1 << i) != 0;
            let pos = crate::realm::point(x, z) + Vec3::Y * 3.78;
            let color = if rung {
                [1., 0.45, 0.09]
            } else {
                [0.05, 1., 0.61]
            };
            lamp(
                &format!("Jade {i}"),
                pos,
                color,
                124000. + 26000. * sin(2.1 * t),
            );
            parts.push((
                "@bell",
                i,
                Pose {
                    translation: pos,
                    ..Pose::IDENTITY
                },
            ));
        }
        if s.realm.alarm > 300 {
            lamp(
                "Beacon",
                Vec3::new(866., 65., 38.),
                [1., 0.17, 0.02],
                440000.,
            );
        }
        for (i, (x, z)) in [
            (832., -5.),
            (865., 6.),
            (878., -6.),
            (888., 6.),
            (891., -4.),
            (891., 4.),
            (792., 3.),
            (792., -3.),
        ]
        .into_iter()
        .enumerate()
        {
            lamp(
                &format!("Reed lamp {i}"),
                crate::realm::point(x, z) + Vec3::Y * 1.9,
                [1., 0.36, 0.084],
                49000. + 3600. * sin(t * 19. + i as f32),
            );
        }
    }
    let charge = ward::charge(s);
    if let Some(c) = &charge {
        let at = s.position + (c.tip - s.position) * (c.progress * c.progress) + Vec3::Y * 0.46;
        lamp(
            "Gather",
            at,
            c.colour,
            (87000. * c.progress + 187000. * c.gather) * c.bloom,
        );
    }
    let aqua = if q.spell == 3 && (q.resonance > 0 || q.action == Action::Draw) {
        [1., 0.267, 0.039]
    } else {
        [0.11, 0.85, 1.]
    };
    if q.heal > 0 {
        lamp(
            "Renewal",
            s.position + Vec3::Y * 1.4,
            [0.09, 1., 0.36],
            201000. * ward::ease(q.heal as f32 / 85.),
        );
    }
    if let Some((a, b, v)) = ward::stream(s) {
        let gathering = q.action == Action::Draw && q.frame < 18;
        let strength = if gathering { 245000. } else { 107000. };
        let arc = (b - a).normalize_or_zero();
        lamp(
            "Wrist",
            a + arc * 0.28 + Vec3::Y * 0.17,
            aqua,
            v * strength * 0.75,
        );
        if gathering && !LOW {
            lamp("Travelling light", b + Vec3::Y * 0.26, aqua, v * 295000.);
        }
    }
    if q.shield > 0 {
        lamp(
            "Veil",
            s.position + Vec3::Y * 1.22 + (q.hart - s.position).normalize_or_zero() * 0.83,
            [0.07, 0.64, 1.],
            q.ward() * (105000. + q.parry as f32 * 8100.),
        );
    }
    if q.resonance > 0 {
        let age = 1. - q.resonance as f32 / 64.;
        let storm = q.spell == 1;
        let flash = if storm {
            ward::ease(1. - age * 8.) + 0.47 * ward::ease(1. - (age * 64. - 9.).abs() / 4.)
        } else {
            0.
        };
        lamp(
            "Cast light",
            q.spring + Vec3::Y * (0.62 + age * 2.35),
            aqua,
            168000. * (1. - ward::ease(age)) + 1250000. * flash,
        );
        if storm {
            let at = q.spring + Vec3::Y * 2.5;
            lamp(
                "Storm light",
                at + (s.position - q.spring).normalize_or_zero() * 1.24,
                [0.27, 0.49, 1.],
                (500000. * (1. - age) + flash * 880000.)
                    * (1. - 0.45 * ward::ease((s.position.x - 749.) / 45.)),
            );
        } else {
            // Light the inward faces along the same moving crest as wildfire.
            let fraction = 1. - age;
            let crest = 0.38 + 5.29 * (1. - fraction * fraction * fraction * fraction);
            let heat = ward::ease(age / 0.055) * ward::ease((0.93 - age) / 0.67);
            let radial = crate::forward(s.heading);
            let tangent = crate::right(s.heading);
            for (name, axis) in [
                ("Firelight near", -radial),
                ("Firelight far", radial),
                ("Firelight left", -tangent),
                ("Firelight right", tangent),
            ] {
                if LOW && axis.dot(tangent).abs() > 0.5 {
                    continue;
                }
                let at = q.spring + axis * crest;
                let lip = crate::realm::point(at.x, at.z);
                lamp(
                    name,
                    lip + Vec3::Y * (0.78 + 0.21 * sin(32. * age + axis.x * 4.)),
                    [1., 0.27, 0.036],
                    heat * (1. - 0.49 * ward::ease((s.position.x - 749.) / 45.))
                        * (298000. + 61000. * sin(18. * age + axis.z * 6.)),
                );
            }
        }
    }
    if q.fighting() && q.beat == Beat::Open {
        lamp(
            "Upwell light",
            q.hart + Vec3::Y * 1.35,
            [0.11, 0.85, 1.],
            103000. + 18000. * cos(t * 6.),
        );
    }
    if s.position.x < 60. {
        lamp(
            "Singing",
            HARP + Vec3::new(0., 1.24, 0.36),
            aqua,
            64000. + 20400. * cos(t * 4.8),
        );
    }
    batches(|i, name, _, _, _| {
        if matches!(name, "@coil" | "@glint") {
            if let Some(c) = &charge {
                windup(out, s, c, i, name == "@coil");
            }
            return;
        }
        if name.starts_with('@') {
            for &(n, k, pose) in &parts {
                if n == name {
                    out.instance(&format!("ward{i}/{k}"))
                        .look(Place(pose))
                        .look(Solid::new(ShapeId(i), MaterialId(i)));
                }
            }
        }
        if s.position.x < 210. && matches!(name, "Seed" | "Kiln sparks") {
            let ember = name == "Kiln sparks";
            let hollow = s.position.x > 139.;
            for j in 0..if ember { 24 } else { 56 } {
                let k = j as f32;
                let age = (t * (if ember { 0.52 } else { 0.107 }) + k * 0.3721) % 1.;
                let pos = if hollow {
                    let a = k * 2.399 + 0.11 * t;
                    let radius = if ember {
                        8. + sin(13. * k + t * 1.57)
                    } else {
                        6.5 + 5. * sin(4.61 * k)
                    };
                    COURT
                        + Vec3::new(
                            radius * cos(a) + age * 1.57,
                            if ember { age * 3.4 } else { 6.8 * (1. - age) },
                            radius * sin(a),
                        )
                } else if ember {
                    Vec3::new(
                        -2.55 + 0.38 * cos(k * 4.25 + t * 2.) + 0.39 * age,
                        1.2 + 1.93 * age,
                        -3.35 + 0.32 * sin(k * 2.7 + t * 3.) + age * 0.28,
                    )
                } else {
                    Vec3::new(
                        8.7 * sin(k * 6.817) + age * 3.1,
                        7.6 * (1. - age) + 0.29 * sin(4. * t + k),
                        -4. + 8.9 * cos(k * 2.3) + 1.2 * sin(1.7 * t + k),
                    )
                };
                let factor = (5. * age).min(1.).min(5. * (1. - age));
                let pose = Pose {
                    translation: pos,
                    rotation: Quat::from_axis_angle(Vec3::Y, k + t * 2.)
                        * Quat::from_axis_angle(Vec3::X, k + 2.7 * t),
                    scale: Vec3::ONE * (factor + 0.001),
                };
                out.instance(&format!("{name}{j}"))
                    .look(Place(pose))
                    .look(Solid::new(ShapeId(i), MaterialId(i)));
            }
        }
    });
    crate::traveller::show(out, s);
    out.instance("kiln")
        .look(LampShadow)
        .look(Place(Pose {
            translation: Vec3::new(-2.55, 1.4, -3.35),
            ..Pose::IDENTITY
        }))
        .look(Lamp::new(
            [1., 0.29, 0.042],
            78000. + 10500. * sin(12. * t) + 4200. * sin(27. * t),
            4.8,
        ));
}
pub fn grade(view: &mut ViewTick, s: &Walk) {
    let look = LookPreset::daylight(-14.36);
    let d = sun(s.position.x);
    if !LOW {
        if let Some(ao) = look.ao {
            view.post(ao);
        }
        view.post(
            ContactShadows::sun([d.x, d.y, d.z])
                .strength(0.61)
                .max_distance(0.66),
        );
    }
    view.post(look.grade);
    let q = s.quest;
    let (a, b, v) = ward::stream(s).unwrap_or_default();
    let dir = crate::forward(q.facing);

    let clock = q.clock as f32;
    let warning = if q.fighting() && q.parry == 0 {
        match q.beat {
            Beat::Paw => (clock + 1.) / (WINDUP + 1) as f32,
            Beat::Rush => 1.,
            Beat::Coil => -(clock + 1.) / (SWEEP + 1) as f32,
            Beat::Sweep => -ward::ease((14. - clock) / 5.),
            _ => 0.,
        }
    } else {
        0.
    };
    let glow = if q.fighting() && q.beat == Beat::Open {
        1.
    } else {
        0.
    };
    view.post(River {
        hart: [q.hart.x, q.hart.z, dir.x, dir.z],
        warning: [warning, q.run, glow, 0.],
        palm: [a.x, a.y, a.z, v],
        aim: [b.x, b.y, b.z, q.aimed as u8 as f32],
        flash: [
            s.position.x,
            s.position.z,
            q.heal as f32 / 85.,
            if q.action == Action::Step {
                q.frame as f32
            } else {
                30.
            },
        ],
        time: [
            s.ticks as f32 / 60.,
            enabled("water") as u8 as f32,
            enabled("fire") as u8 as f32,
            enabled("falls") as u8 as f32,
        ],
        levels: [s.position.y, q.hurt as f32, 0., q.hart.y],
    });
    if enabled("water") {
        let cam = s.camera().pose;
        for &[x, z, rx, rz, y] in crate::realm::POOLS {
            let v = Vec3::new(x, y, z) - cam.translation;
            if x < 800.
                && (v.length_squared() > 80. * 80.
                    || v.dot(cam.rotation.rotate(-Vec3::Z)) < 0.44 * v.length() - 15.)
                || x > 800. && s.position.x < 675.
            {
                continue;
            }
            let [one, two, three, four, five, six] = s.realm.rings;
            view.post(Pool {
                bank: [x, z, rx, rz],
                level: [y, s.ticks as f32 / 60., 0., 0.],
                one,
                two,
                three,
                four,
                five,
                six,
            });
        }
    }
    if let Some(air) = wake(s) {
        view.post(air);
    }
    if let Some(spell) = magic(s) {
        view.post(spell);
    } else if s.ticks < 6 {
        // Exact compiles a post pipeline on first use. Warm both source
        // textures at startup, before a pool or a blade can change the order.
        view.post(Magic::default());
        view.post(Magic::default());
    }
    if !LOW && option_env!("RAINHARP_BLOOM") == Some("1") {
        view.post(Bloom {
            threshold: 1.04,
            radius: 2.4,
            intensity: 0.16,
        });
    }
    view.post(look.tone_map);
    view.post(look.vignette);
    if enabled("edges") {
        view.post(Edge {
            amount: [0.96, 0., 0., 0.],
        });
    }
}

#[test]
fn the_east_ramp_has_headroom_between_both_rails() {
    batches(|_, name, kind, vertices, _| {
        if !matches!(name, "High City" | "Harp Hall") {
            return;
        }
        for v in vertices.as_chunks::<28>().0 {
            let at = vec(v);
            if !(14.0..28.).contains(&at.x) || !(-40.0..-4.).contains(&at.z) || at.y > 15. {
                continue;
            }
            if let Some(deck) = crate::skywalk::floor(at) {
                let d = at - deck;
                assert!(
                    d.x * d.x + d.z * d.z > 0.12 || !(0.04..3.0).contains(&d.y),
                    "{name} {kind} intersects the ramp at {at:?}"
                );
            }
        }
    });
}

#[test]
fn gate_banners_pivot_at_the_rail_and_lift_at_the_hem() {
    let mut count = 0;
    batches(|_, name, kind, v, _| {
        if kind != "banner" {
            return;
        }
        count += 1;
        let rail = vec(v);
        let mut pinned = 0;
        let mut drop = 0.0_f32;
        for vertex in v.chunks_exact(28) {
            let at = vec(vertex);
            assert!(at.y <= rail.y);
            drop = drop.max(rail.y - at.y);
            if at.y == rail.y {
                assert_eq!(at.x, rail.x, "{name}");
                pinned += 1;
            }
        }
        assert!(pinned >= 2 && drop > 5., "{name}");
        let mut travel = 0.0_f32;
        for tick in (0..180).step_by(5) {
            let pose = banner_pose(rail, tick);
            let edge = pose.rotation.rotate(Vec3::Z);
            assert!((edge + Vec3::Z).length() < 0.00001);
            assert_eq!(pose.translation, rail);
            travel = travel.max(pose.rotation.rotate(Vec3::Y * drop).x);
        }
        assert!(travel > 0.43, "{name} {travel}");
    });
    assert_eq!(count, 8);
}

#[test]
fn basin_wind_is_weighted_from_the_plant_base() {
    batches(|_, name, kind, v, _| {
        if name.starts_with("Vhar") && material(name, kind).sway > 0. {
            assert_eq!(kind, "rush", "world-space batch {name} has wind");
            assert!(v.chunks_exact(28).all(|p| (vec(p).y - vec(v).y).abs() < 2.));
        }
    });
}

#[test]
fn replacing_a_ripple_does_not_drag_it_between_fighters() {
    for slot in &Pool::FIELDS[2..] {
        assert!(matches!(slot.blend, ParameterKind::Step));
    }
}

#[test]
fn the_bell_houses_keep_the_canopy_outside() {
    batches(|_, name, kind, v, _| {
        if !name.starts_with("Vhar")
            || !matches!(kind, "canopy" | "leaves" | "fronds" | "bark")
            || matches!(name, "Vhar hall fittings" | "Vhar watch" | "Vhar galleries")
        {
            return;
        }
        for vertex in v.chunks_exact(28) {
            let at = vec(vertex);
            for (x, z, w, d, base, roof) in [
                (866., 38., 4.4, 4.4, 56., 62.),
                (904., -44., 8.7, 5.4, 52., 58.7),
            ] {
                assert!(
                    (at.x - x).abs() >= w || (at.z - z).abs() >= d || at.y < base || at.y > roof,
                    "{name} {kind} enters the bell house at {at:?}"
                );
            }
        }
    });
}
