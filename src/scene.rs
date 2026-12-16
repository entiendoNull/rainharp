use crate::Walk;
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
    boots: [f32; 4],
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Edge {
    amount: [f32; 4],
}
components! {looks:[River,Edge]}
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
    const WGSL: &'static str = include_str!("river.wgsl");
    const FIELDS: &'static [SnippetField] = &[
        SnippetField {
            name: "time",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "boots",
            blend: ParameterKind::Blend,
        },
    ];
    fn parameters(&self, p: &mut Parameters) {
        p.vec4(self.time);
        p.vec4(self.boots);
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
fn material(kind: &str) -> Material {
    let m = Material::new([1.; 3]).double_sided(true);
    match kind {
        "cloth" => m.roughness(0.86).rim(0.21),
        "trim" => m.metallic(0.36).roughness(0.39),
        "stone" => m.roughness(0.64).pattern(SurfacePattern::Stone, 1.63, 0.14),
        "rock" => m.roughness(0.94).pattern(SurfacePattern::Stucco, 2.1, 0.61),
        "moss" => m.pattern(SurfacePattern::Grass, 1.4, 0.76),
        "bark" => m
            .roughness(0.93)
            .pattern(SurfacePattern::TimberY, 1.7, 0.66),
        "roof" => m
            .roughness(0.45)
            .metallic(0.22)
            .pattern(SurfacePattern::Shingles, 1.8, 0.35),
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
    }
}
pub fn register(r: &mut Renderer) {
    let mut solids = Solids::new();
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
    batches(|i, _, kind, v, ix| {
        let vertices = v
            .chunks_exact(28)
            .map(|p| Vertex::new(vec(p), vec(&p[12..])).colour(p[24..28].try_into().unwrap()))
            .collect();
        let indices = ix.chunks_exact(4).map(|k| word(k) as u32).collect();
        assert_eq!(solids.shape(Shape { vertices, indices }), ShapeId(i));
        assert_eq!(solids.material(material(kind)), MaterialId(i));
    });
    r.add(solids);
    r.add(
        Post::builtins()
            .lit()
            .effect::<AmbientOcclusion>()
            .effect::<ContactShadows>()
            .effect::<River>()
            .effect::<Bloom>()
            .effect::<Edge>(),
    );
    r.light(ViewId(0));
}
fn sun() -> Vec3 {
    Vec3::new(-0.68, -0.82, 0.56).normalize_or_zero()
}
pub fn place(out: &mut GlobalOut) {
    let mut l = Lighting::day();
    l.sun = Sun::new(sun(), 121000.)
        .colour([1., 0.804, 0.554])
        .shadows(true);
    l.fill = Fill::new(Vec3::new(0.46, -0.73, -0.58), 8900.).colour([0.49, 0.77, 1.]);
    l.environment.zenith = [550., 4100., 9700.];
    l.environment.horizon = [13300., 17600., 19600.];
    l.environment.ground = [2450., 2300., 1650.];
    l.environment.ambient = 0.43;
    l.environment.fog = Fog {
        base: 3.,
        falloff: 0.012,
        density: 0.0017,
    };
    l.atmosphere.wind = [0.6, 0.56, 0.052, 2.4];
    l.present_with_atmosphere(out);
    batches(|i, name, _, _, _| {
        if name.starts_with("Elf.") || matches!(name, "Seed" | "Kiln sparks") {
            return;
        }
        out.instance(&format!("{name}{i}"))
            .look(Place(Pose::IDENTITY))
            .look(Solid::new(ShapeId(i), MaterialId(i)));
    });
}
pub fn moving(out: &mut GlobalOut, s: &Walk) {
    let t = s.ticks as f32 / 60.;
    batches(|i, name, _, _, _| {
        if matches!(name, "Seed" | "Kiln sparks") {
            let ember = name == "Kiln sparks";
            for j in 0..if ember { 24 } else { 56 } {
                let k = j as f32;
                let age = (t * (if ember { 0.52 } else { 0.107 }) + k * 0.3721) % 1.;
                let pos = if ember {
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
        if let Some(bone) = name.strip_prefix("Elf.") {
            let pose = crate::traveller::pose(s, bone);
            out.instance(&format!("{name}{i}"))
                .look(Place(pose))
                .look(Solid::new(ShapeId(i), MaterialId(i)));
        }
    });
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
    let d = sun();
    if !LOW {
        if let Some(ao) = look.ao {
            view.post(ao);
        }
        view.post(
            ContactShadows::sun([d.x, d.y, d.z])
                .strength(0.48)
                .max_distance(0.55),
        );
    }
    view.post(look.grade);
    view.post(River {
        time: [
            s.ticks as f32 / 60.,
            enabled("water") as u8 as f32,
            enabled("fire") as u8 as f32,
            enabled("falls") as u8 as f32,
        ],
        boots: [s.ripple.x, s.ripple.z, s.ripple_age as f32 / 60., 0.],
    });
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
