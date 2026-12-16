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
    boots: [f32; 4],
    hart: [f32; 4],
    warning: [f32; 4],
    palm: [f32; 4],
    aim: [f32; 4],
    tide: [f32; 4],
    flash: [f32; 4],
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Edge {
    amount: [f32; 4],
}
// Exact gives a post effect eight vec4 slots. Only schedule this second
// depth pass while a spell or the wake of a cut is visible.
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Magic {
    ward: [f32; 4],
    source: [f32; 4],
    heart: [f32; 4],
    trace: [f32; 4],
    one: [f32; 4],
    two: [f32; 4],
    three: [f32; 4],
    four: [f32; 4],
}
components! {looks:[River,Magic,Edge]}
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
            name: "trace",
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
        p.vec4(self.trace);
        p.vec4(self.one);
        p.vec4(self.two);
        p.vec4(self.three);
        p.vec4(self.four);
    }
}

fn magic(s: &Walk) -> Option<Magic> {
    let q = s.quest;
    let contact = ward::contact(s);
    let offset = q.frame as i32 - q.contact_frame() as i32;
    let cutting = q.cutting() && (-10..=15).contains(&offset);
    let drawing = q.action == Action::Draw && q.frame < 18;
    let lift = q.action == Action::Finish && q.frame < FINISH;
    if !cutting && !drawing && !lift && q.shield == 0 && q.resonance == 0 && contact >= 53. {
        return None;
    }
    // Position samples use xyz. The fourth components carry the envelopes
    // so the hand, blade and storm all fit in Exact's eight effect uniforms.
    let trace = |ago, value| {
        let v = if cutting {
            ward::tip_at(s, q.frame.saturating_sub(ago))
        } else {
            Vec3::ZERO
        };
        [v.x, v.y, v.z, value]
    };
    let power = ward::ease((offset + 10) as f32 / 7.) * ward::ease((15 - offset) as f32 / 11.);
    let charge = if drawing {
        (q.frame + 1) as f32 / 18.
    } else {
        0.
    };
    let pulse = q.resonance as f32 / 64.;
    let storm = if !cutting && !drawing { pulse } else { 0. };
    let center = if drawing {
        q.target
    } else if storm > 0. {
        q.spring
    } else if q.fighting() || q.released() {
        q.hart
    } else {
        s.position + crate::forward(s.heading) * 2.
    };
    let gather = if lift {
        ward::ease(q.frame as f32 / FINISH as f32)
    } else {
        0.
    };
    let tip = if drawing {
        let (hand, _, _) = ward::stream(s)?;
        [hand.x, hand.y, hand.z, 0.]
    } else {
        trace(0, if cutting { power } else { 0. })
    };
    Some(Magic {
        ward: [s.position.x, s.position.z, q.veil_radius(), q.surge()],
        source: [
            s.position.y,
            center.y,
            q.resonance as f32 / 64.,
            q.water_time(),
        ],
        heart: [
            center.x,
            center.z,
            (1. - contact / 53.).max(0.),
            q.released() as u8 as f32,
        ],
        trace: tip,
        one: trace(2, charge),
        two: trace(4, storm),
        three: trace(6, gather),
        four: trace(8, q.spell as f32),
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
            name: "tide",
            blend: ParameterKind::Blend,
        },
        SnippetField {
            name: "flash",
            blend: ParameterKind::Blend,
        },
    ];
    fn parameters(&self, p: &mut Parameters) {
        p.vec4(self.time);
        p.vec4(self.boots);
        p.vec4(self.hart);
        p.vec4(self.warning);
        p.vec4(self.palm);
        p.vec4(self.aim);
        p.vec4(self.tide);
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
fn material(kind: &str) -> Material {
    let m = Material::new([1.; 3]).double_sided(true);
    match kind {
        "hide" => m
            .roughness(0.55)
            .pattern(SurfacePattern::Stone, 2.1, 0.21)
            .rim(0.19),
        "bud" => m.casts(false).emissive([10200., 110000., 21000.]),
        "vein" => m.casts(false).emissive([102000., 27800., 5400.]),
        "spray" => m.casts(false).emissive([20600., 86400., 115000.]),
        "silk" => m
            .translucency(0.48)
            .roughness(0.26)
            .rim(0.41)
            .emissive([250., 3100., 4800.]),
        "cloth" => m.roughness(0.86).rim(0.21),
        "trim" => m.metallic(0.36).roughness(0.39),
        "stone" => m.roughness(0.64).pattern(SurfacePattern::Stone, 1.63, 0.14),
        "reed" => m.roughness(0.92).sway(7.7).translucency(0.63).casts(false),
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
    batches(|i, _, kind, v, ix| {
        let vertices = v
            .chunks_exact(28)
            .map(|p| Vertex::new(vec(p), vec(&p[12..])).colour(p[24..28].try_into().unwrap()))
            .collect();
        let indices = ix.chunks_exact(4).map(|k| word(k) as u32).collect();
        assert_eq!(solids.shape(Shape { vertices, indices }), ShapeId(i));
        assert_eq!(solids.material(material(kind)), MaterialId(i));
    });
    let animation = crate::traveller::register(r, solids);
    r.add(
        Post::builtins()
            .lit()
            .effect::<AmbientOcclusion>()
            .effect::<ContactShadows>()
            .effect::<River>()
            .effect::<Magic>()
            .effect::<Bloom>()
            .effect::<Edge>(),
    );
    r.light(ViewId(0));
    r.add(exact_game_2d::Sprites::screen_hud().atlas(crate::hud::atlas()));
    animation
}
fn sun() -> Vec3 {
    Vec3::new(-0.68, -0.82, 0.56).normalize_or_zero()
}
pub fn place(out: &mut GlobalOut, s: &Walk) {
    let wood = ward::ease((s.position.x - 55.) / 45.);
    let alpine = ward::ease((s.position.x - 397.) / 120.);
    let ash = ward::ease((s.position.x - 125.) / 43.)
        * (1. - ward::ease((s.position.x - 179.) / 28.))
        + alpine * 0.52;
    let mut l = Lighting::day();
    l.sun = Sun::new(sun(), 121000. - 23000. * wood - 35000. * ash)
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
    l.atmosphere.wind = [0.6, 0.56, 0.052, 2.4];
    l.present_with_atmosphere(out);
    batches(|i, name, _, _, _| {
        if name.starts_with("@") || matches!(name, "Seed" | "Kiln sparks") {
            return;
        }
        let wild = name.starts_with("Field")
            || name.starts_with("Grove")
            || matches!(name, "Star vault" | "Veyrath skyline" | "Gates of the wind");
        if s.position.x > 336. && !wild && crate::forward(s.yaw).x > 0.68 {
            return;
        }
        if s.position.x < 91. && wild && crate::forward(s.yaw).x < 0.44 {
            return;
        }
        out.instance(&format!("{name}{i}"))
            .look(Place(Pose::IDENTITY))
            .look(Solid::new(ShapeId(i), MaterialId(i)));
    });
}
pub fn moving(out: &mut GlobalOut, s: &Walk) {
    let t = s.ticks as f32 / 60.;
    let mut parts = Vec::new();
    crate::realm::grass(s, |n, k, p| parts.push((n, k, p)));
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
        lamp("Wrist", a + (b - a) * 0.31, aqua, v * strength);
    }
    if q.shield > 0 {
        lamp(
            "Veil",
            s.position + Vec3::Y * 1.22 + (q.hart - s.position).normalize_or_zero() * 0.83,
            [0.07, 0.64, 1.],
            q.ward() * (105000. + q.parry as f32 * 8100.),
        );
    }
    if q.resonance > 0 && !q.released() {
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
                500000. * (1. - age) + flash * 880000.,
            );
        }
    }
    if q.fighting() || q.released() {
        let contact = ward::contact(s);
        let power = if contact < 40. {
            205000. * (1. - ward::ease(contact / 40.)) + 1150000. * ward::ease(1. - contact / 7.)
        } else if q.beat == Beat::Open {
            133000. + 18000. * cos(t * 6.)
        } else {
            38500.
        };
        let hue = if contact < 12. || q.released() {
            [1., 0.54, 0.18]
        } else if matches!(q.beat, Beat::Paw | Beat::Rush | Beat::Sweep | Beat::Coil) {
            [1., 0.212, 0.049]
        } else {
            aqua
        };
        lamp(
            "Jewel",
            q.hart + Vec3::Y * 1.35 + crate::forward(q.facing) * 1.31,
            hue,
            power,
        );
    }
    if q.flow > 0 {
        lamp(
            "Return",
            Vec3::new(q.water().max(4.37), 0.68, -1.),
            aqua,
            89000.,
        );
    }
    if q.playing() && s.position.x < 60. {
        lamp(
            "Singing",
            HARP + Vec3::new(0., 1.24, 0.36),
            aqua,
            64000. + 20400. * cos(t * 4.8),
        );
    }
    batches(|i, name, _, _, _| {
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
    let q = s.quest;
    let (a, b, v) = ward::stream(s)
        .filter(|_| !q.released())
        .unwrap_or_default();
    let dir = crate::forward(q.facing);
    let impact = ward::contact(s);
    let clock = q.clock as f32;
    let warning = if q.fighting() && q.parry == 0 {
        match q.beat {
            Beat::Paw => (clock + 1.) / (WINDUP + 1) as f32,
            Beat::Rush => 1.,
            Beat::Coil => -(clock + 1.) / (SWEEP + 1) as f32,
            Beat::Sweep => -ward::ease((17. - clock) / 5.),
            _ => 0.,
        }
    } else {
        0.
    };
    let glow = if q.fighting() && q.beat == Beat::Open {
        1.
    } else if q.fighting() && q.beat == Beat::Tired {
        0.35
    } else {
        0.
    };
    view.post(River {
        hart: [q.hart.x, q.hart.z, dir.x, dir.z],
        warning: [warning, q.run, glow, ward::ease(1. - impact / 39.)],
        palm: [a.x, a.y, a.z, v],
        aim: [b.x, b.y, b.z, q.aimed as u8 as f32],
        tide: [q.water(), q.flow as f32, s.position.y, q.hurt as f32],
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
        boots: [s.ripple.x, s.ripple.z, s.ripple_age as f32 / 60., q.hart.y],
    });
    if let Some(spell) = magic(s) {
        view.post(spell);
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
