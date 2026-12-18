use crate::{
    quest::{Action, Beat, EQUIPPED, HURT, SHIELD},
    Walk,
};
use exact_game_3d::{Animate, ModelAssets, ModelLook, Solids};
use exact_game_asset::{Model, Shelf};
use exact_game_clips::{Clip, ClipId, Fading, FrameClips, Library, Mode, Playback, Playing};
use exact_game_core::{
    math::{Pose, Quat, Vec3},
    GlobalOut,
};
use exact_game_render_core::{Place, Renderer};
use std::f32::consts::PI;

const CATALOGUE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/catalogue"));
const RECORDS: &[(u64, &[u8])] = include!(concat!(env!("OUT_DIR"), "/records.rs"));

pub fn register(renderer: &mut Renderer, solids: Solids) -> exact_game_3d::AnimationState {
    const ROWS: u32 = include!(concat!(env!("OUT_DIR"), "/rows.rs"));
    let assets = ModelAssets::new(Shelf::default(), CATALOGUE).expect("baked Rainharp catalogue");
    let (solids, animation) = solids
        .animated_models(assets, 32, ROWS)
        .expect("skin palette");
    renderer.add(solids);
    let mut arrival = animation
        .assets()
        .group("start", 768 * 1024)
        .expect("opening models");
    loop {
        let waiting: Vec<_> = arrival.wanted().collect();
        if waiting.is_empty() {
            break;
        }
        for digest in waiting {
            let &(_, bytes) = RECORDS
                .iter()
                .find(|(id, _)| *id == digest)
                .expect("catalogue image or model is embedded");
            arrival
                .record(digest, bytes.to_vec())
                .expect("model digest matches the catalogue");
        }
    }
    while !arrival
        .step(renderer)
        .expect("model records fit their mesh and skin tables")
    {}
    animation
}

fn library() -> Library {
    const CLIPS: &[(&str, u32)] = include!(concat!(env!("OUT_DIR"), "/clips.rs"));
    let clips = CLIPS
        .iter()
        .map(|(name, length)| Clip::build(name, *length).finish().unwrap())
        .collect();
    Library::new(clips, vec![]).unwrap()
}

fn cycle(name: &str, tick: f32, speed: f32) -> Playing {
    let mut p = Playing::new(ClipId::of(name), Mode::Loop);
    p.seek((tick * exact_game_clips::ONE as f32) as u32);
    p.set_rate((speed * exact_game_clips::ONE as f32) as i32);
    p
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub fn stride(speed: f32) -> f32 {
    1.54 + 1.46 * ease(1.6, 4.6, speed) + ease(4.6, 7., speed)
}

pub fn blend(s: &Walk) -> (&'static str, &'static str, f32) {
    let g = s.gait;
    if g < 1.6 {
        ("rest", "hero-gait", ease(0., 1.6, g))
    } else if g < 4.6 {
        ("hero-gait", "hero-jog", ease(1.6, 4.6, g))
    } else {
        ("hero-jog", "hero-run", ease(4.6, 7., g))
    }
}

fn unarmed(s: &Walk) -> (&'static str, &'static str, f32, f32) {
    let name = match s.quest.action {
        Action::Draw => "upwell",
        Action::Swing if s.quest.backhand => "backhand",
        Action::Swing => "sweep",
        Action::Finish => "finish",
        Action::Spin => "spin",
        Action::Step => "sidestep",
        Action::Free => {
            let (a, b, w) = blend(s);
            return (a, b, w, s.stride * 60.);
        }
    };
    (name, name, 1., s.quest.pose_frame())
}

pub const CAST_KEYS: u32 = 39;
const STRIDE: [&str; 3] = ["stride-gait", "stride-jog", "stride-run"];

fn pace(gait: f32) -> usize {
    if gait < 3. {
        0
    } else if gait < 5.8 {
        1
    } else {
        2
    }
}

pub fn follows_stride(clip: &str) -> bool {
    clip.starts_with("legs-") || clip.starts_with("stride-")
}

pub fn cast_pace(s: &Walk) -> Option<usize> {
    (s.gait >= 0.4).then(|| pace(s.gait))
}

pub fn wind_phase(s: &Walk) -> f32 {
    (s.ticks % 480) as f32
}

pub fn motion(s: &Walk) -> (&'static str, &'static str, f32, f32) {
    let greeting = s.rowan.greeting;
    if greeting.frame > 0 {
        let clip = if s.rowan.left {
            "stroke-left"
        } else {
            "stroke-right"
        };
        let t = greeting.frame as f32;
        return (
            "rest",
            clip,
            greeting.weight() * ease(0., 14., t) * (1. - ease(142., 156., t)),
            t,
        );
    }
    if (s.rowan.approach || greeting.stepping) && s.rowan.pivot > 0 {
        let delta = s.rowan.turn;
        let name = if delta > 0. {
            "turn-right"
        } else {
            "turn-left"
        };
        let length = if delta.abs() < 0.5 { 12. } else { 16. };
        return (
            "rest",
            name,
            delta.abs() / 70_f32.to_radians(),
            s.rowan.pivot as f32 * 16. / length,
        );
    }
    if s.riding() {
        let (moving, fast) = s.horse_gait();
        if s.rowan.seat < crate::ride::SWING {
            let clip = if s.rowan.left {
                "mount-left"
            } else {
                "mount-right"
            };
            return (clip, clip, 0., s.rowan.frame());
        }
        if moving < 1. {
            return ("seat-rest", "seat-trot", moving, s.stride * 60.);
        }
        // The hem follows the stride through gait changes. Blend in
        // independent gusts as Rowan reaches a full gallop.
        if fast == 1. {
            let gust = ease(9.6, 11.6, s.gait);
            return (
                "seat-fast",
                "hem-wind",
                (0.84 + 0.15 * crate::realm::gust(s.position, s.ticks)) * gust,
                s.stride * 60.,
            );
        }
        return ("seat-trot", "seat-fast", fast, s.stride * 60.);
    }
    let q = s.quest;
    if q.shoving() {
        let clip = if q.equip >= 22 { "dawn-shove" } else { "shove" };
        return (clip, clip, 0., (SHIELD - q.shield) as f32);
    }
    // Disjoint channels let the spell and draw keep their own clocks
    // while both boots follow distance travelled.
    if q.action == Action::Draw {
        if let Some(i) = cast_pace(s) {
            let frame = (q.equip * CAST_KEYS) as f32 + q.pose_frame();
            return ("cast-moving", STRIDE[i], 0.5, frame);
        }
    }
    if (1..EQUIPPED).contains(&q.equip) && q.action == Action::Free {
        let tick = q.equip as f32;
        if s.gait < 0.9 {
            return ("unsling", "unsling", 0., tick);
        }
        let i = pace(s.gait);
        let upper = ["unsling-gait", "unsling-jog", "unsling-run"][i];
        let legs = ["legs-gait", "legs-jog", "legs-run"][i];
        return (upper, legs, 0.5, tick);
    }
    if q.action == Action::Free && q.shield > 0 && s.gait < 0.25 && q.equip == EQUIPPED {
        return ("brace", "brace", 0., 11. * q.ward());
    }
    if s.position.x > crate::realm::MOUTH
        && q.hurt >= HURT - 24
        && q.action == Action::Free
        && q.equip == EQUIPPED
        && s.gait < 0.9
    {
        let age = (HURT - q.hurt) as f32;
        return (
            "dawn-rest",
            "flinch",
            ease(0., 2., age) * ease(24., 20., age) * ease(0.9, 0.2, s.gait),
            age,
        );
    }
    let (a, b, w, phase) = unarmed(s);
    let armed = |clip: &'static str| {
        if q.equip >= 22 {
            match clip {
                "rest" => "dawn-rest",
                "hero-gait" => "dawn-hero-gait",
                "hero-jog" => "dawn-hero-jog",
                "hero-run" => "dawn-hero-run",
                "upwell" => "dawn-upwell",
                "sidestep" => "dawn-sidestep",
                _ => clip,
            }
        } else {
            clip
        }
    };
    (armed(a), armed(b), w, phase)
}

pub fn placement(s: &Walk) -> Pose {
    if s.riding() {
        return s.rider_pose();
    }
    Pose {
        translation: s.position,
        rotation: Quat::from_axis_angle(Vec3::Y, PI - s.heading),
        scale: Vec3::ONE * 1.09,
    }
}

// Use the heel at the start of support. Both clips share the same phase.
// Remove the distance already travelled since this tick crossed contact.
pub fn footfall(s: &Walk) -> Vec3 {
    let f = |w: f32, j: f32, r: f32| {
        w + (j - w) * ease(1.6, 4.6, s.gait) + (r - j) * ease(4.6, 7., s.gait)
    };
    let side = if s.stride < 0.5 { -1. } else { 1. };
    let lead = f(1.54 * 0.195, 3. * 0.078, 4. * 0.052) - stride(s.gait) * (s.stride % 0.5);
    placement(s).transform(Vec3::new(
        side * f(0.064, 0.050, 0.045),
        0.,
        lead / 1.09 - 0.078,
    ))
}

pub fn show(out: &mut GlobalOut, s: &Walk) {
    thread_local! { static LIB: Library=library(); }
    let speed = s.velocity.length()
        / if s.riding() {
            s.horse_stride()
        } else {
            stride(s.gait)
        };
    let (a, b, weight, tick) = motion(s);
    let clip = |name| {
        if name == "mount-left" || name == "mount-right" {
            let mut action = Playing::new(ClipId::of(name), Mode::Once);
            action.seek((tick * exact_game_clips::ONE as f32) as u32);
            action.set_rate(if s.rowan.mounted {
                exact_game_clips::ONE
            } else {
                -exact_game_clips::ONE
            });
            action
        } else if name == "flinch" || name.starts_with("turn-") || name.starts_with("stroke-") {
            cycle(name, tick, 1.)
        } else if name == "hem-wind" {
            cycle(name, wind_phase(s), 1.)
        } else if name == "seat-rest" {
            cycle(name, (s.ticks % 240) as f32 * 0.25, 0.25)
        } else if matches!(name, "rest" | "dawn-rest") {
            cycle(name, (s.ticks % 240) as f32, 1.)
        } else if follows_stride(name) {
            cycle(name, s.stride * 60., speed)
        } else {
            cycle(
                name,
                tick,
                if name.starts_with("unsling") {
                    if s.keep_drawn() {
                        1.
                    } else {
                        -1.
                    }
                } else if s.quest.cutting() {
                    s.quest.pose_step() as f32 * 0.25
                } else if s.quest.action == Action::Free && !s.quest.shoving() {
                    speed
                } else {
                    1.
                },
            )
        }
    };

    let animation = LIB.with(|lib| blend_runs(lib, clip(a), clip(b), weight));
    out.instance("Traveller")
        .look(Place(placement(s)))
        .look(ModelLook::of(Model::named("traveller.glb")))
        .look(Animate(animation));
    if (s.rowan.at - s.position).length() < 68. {
        let m = s.horse_motion();
        let sample = |(clip, tick, speed)| cycle(clip, tick, speed);
        let anim = LIB.with(|lib| blend_runs(lib, sample(m.first), sample(m.second), m.weight));
        out.instance("Rowan")
            .look(Place(s.horse_pose()))
            .look(ModelLook::of(Model::named("rowan.glb")))
            .look(Animate(anim));
    }
    crate::market::residents(s, |id, kind, pose, motion| {
        let idle = cycle(
            &format!("{kind}-rest"),
            ((s.ticks.wrapping_add(id as u32 * 37)) % 240) as f32,
            1.,
        );
        let action = cycle(
            &format!("{kind}-{}", motion.clip),
            motion.frame,
            motion.rate,
        );
        let anim = LIB.with(|lib| blend_runs(lib, idle, action, motion.weight));
        out.instance(&format!("Citizen {id}"))
            .look(Place(pose))
            .look(ModelLook::of(Model::named(&format!("folk{kind}.glb"))))
            .look(Animate(anim));
    });
    for (id, h) in s.pack.hunters.iter().enumerate() {
        if !h.visible(s.position) {
            continue;
        }
        let (pose, action) = enemy(s, h, id);
        let model = if crate::hunt::lizard(id) {
            ["fen0.glb", "fen1.glb", "fen2.glb"][crate::hunt::style(id)]
        } else {
            "ashbound.glb"
        };
        let run = |(name, frame, speed)| cycle(name, frame, speed);
        let animation =
            LIB.with(|lib| blend_runs(lib, run(action.first), run(action.second), action.weight));
        out.instance(&format!("Ashbound {id}"))
            .look(Place(pose))
            .look(ModelLook::of(Model::named(model)))
            .look(Animate(animation));
    }
}

type Sample = (&'static str, f32, f32);

pub struct Performance {
    pub first: Sample,
    pub second: Sample,
    pub weight: f32,
}

pub fn enemy(s: &Walk, h: &crate::hunt::Hunter, id: usize) -> (Pose, Performance) {
    if !crate::hunt::lizard(id) {
        return performance(s, h);
    }
    let names = [
        [
            "fen0-rest",
            "fen0-wade",
            "fen0-bound",
            "fen0-cleave",
            "fen0-rise",
            "fen0-reel",
            "fen0-sink",
        ],
        [
            "fen1-rest",
            "fen1-wade",
            "fen1-bound",
            "fen1-cleave",
            "fen1-rise",
            "fen1-reel",
            "fen1-sink",
        ],
        [
            "fen2-rest",
            "fen2-wade",
            "fen2-bound",
            "fen2-cleave",
            "fen2-rise",
            "fen2-reel",
            "fen2-sink",
        ],
    ][crate::hunt::style(id)];
    let f = h.clock as f32;
    let rest = (names[0], (s.ticks % 120) as f32, 1.);
    let run = (names[2], 60. * h.phase, h.speed / crate::hunt::BOUND);
    let attack = names[3 + usize::from(h.reverse)];
    let blend = |first, second, weight| Performance {
        first,
        second,
        weight,
    };
    let mut size = 1.;
    let action = match h.beat {
        Beat::Roam => blend(
            rest,
            (names[1], 60. * h.phase, h.speed / 1.36),
            ease(0., 1.3, h.speed),
        ),
        Beat::Hunt | Beat::Rush => blend(rest, run, ease(0., 2., h.speed) * ease(0., 5., f)),
        Beat::Coil | Beat::Paw => blend(
            if h.speed > 1. {
                (run.0, run.1, 0.)
            } else {
                rest
            },
            (attack, 18. * f / crate::quest::SWEEP as f32, 0.9),
            ease(0., 7., f),
        ),
        Beat::Sweep => {
            let key = crate::quest::sweep_frame(h.clock);
            let step = crate::quest::sweep_frame(h.clock + 1) - key;
            blend(
                rest,
                (
                    attack,
                    key as f32,
                    if h.pause > 0 { 0. } else { step as f32 },
                ),
                1.,
            )
        }
        Beat::Tired if h.recover => blend((attack, (48. + f).min(56.), 1.), rest, ease(0., 8., f)),
        Beat::Tired => blend(rest, rest, 0.),
        Beat::Open | Beat::Break | Beat::Fallen => {
            // Hold the exact interrupted swing through hit stop, then let
            // the recoil take over before blending back to idle.
            let from = if h.recover {
                (attack, h.phase * 56., 0.)
            } else {
                rest
            };
            let speed = if h.pause > 0 { 0. } else { 1. };
            if h.beat == Beat::Fallen {
                size -= 0.999 * ease(25., 34., f);
                blend(from, (names[6], f, speed), ease(0., 7., f))
            } else {
                let recoil = (names[5], f.min(16.), if f < 16. { speed } else { 0. });
                if f < 9. {
                    blend(from, recoil, ease(0., 9., f))
                } else {
                    blend(
                        recoil,
                        rest,
                        ease(12., if h.beat == Beat::Open { 80. } else { 23. }, f),
                    )
                }
            }
        }
    };
    (
        Pose {
            translation: h.at,
            rotation: Quat::from_axis_angle(Vec3::Y, PI - h.facing),
            scale: Vec3::ONE * size,
        },
        action,
    )
}

// The second pose eases in as the Ashbound pulls back its arm. At the
// seventh tick of Sweep, clip frame 26 coincides with the planted foot.
pub fn performance(s: &Walk, h: &crate::hunt::Hunter) -> (Pose, Performance) {
    let q = crate::quest::Quest {
        beat: h.beat,
        clock: h.clock,
        hart: h.at,
        run: h.run,
        facing: h.facing,
        ..s.quest
    };
    let f = q.clock as f32;
    let p = q.hart;
    let mut scale = crate::hunt::SCALE;
    let idle = ("idle", (s.ticks % 120) as f32, 1.);
    let fade = |first, second, weight| Performance {
        first,
        second,
        weight,
    };
    let one = |sample| fade(sample, sample, 0.);
    let swipe = if h.reverse {
        "ash-low-reverse"
    } else {
        "ash-low"
    };
    let windup = crate::quest::SWEEP as f32;
    let spent = ("stagger", 21., 0.);
    let guard = (
        "ash-ready",
        ((s.ticks % 56) as f32 + h.phase * 56.) % 56.,
        1.,
    );
    let run = ("ash-rush", h.phase * 60., h.speed / crate::hunt::RUN);
    let charge = (
        "ash-charge",
        h.phase * 36.,
        crate::quest::RUSH_STEP * 36. / crate::hunt::CHARGE,
    );
    let plant = if h.speed > 2. {
        (run.0, run.1, 0.)
    } else {
        guard
    };
    // The stagger clip steps back on one heel and rocks the chest away.
    let rise = (SHIELD - q.shield) as f32;
    let press = ease(2., 10., rise)
        * ease(24., 10., rise)
        * ease(3.02, 2.86, (q.hart - s.position).length());
    let rocked = ("stagger", (rise + 1.).min(25.), 1.);
    let action = match q.beat {
        Beat::Roam => fade(
            idle,
            ("walk", h.phase * 60., h.speed / crate::hunt::WALK),
            ease(0., 1.4, h.speed),
        ),
        Beat::Hunt => fade(guard, run, ease(0., 3.2, h.speed)),
        Beat::Paw => {
            let rate = 56. / crate::quest::WINDUP as f32;
            fade(plant, ("ash-launch", f * rate, rate), ease(0., 6., f))
        }
        Beat::Rush => one(charge),
        Beat::Coil if press > 0. && f >= windup * 0.55 => fade(
            (swipe, 18. * ease(0., windup, f), 0.),
            rocked,
            press * ease(0.55, 0.75, f / windup) * ease(1., 0.82, f / windup),
        ),
        Beat::Coil => fade(
            plant,
            (swipe, 18. * ease(0., windup, f), 0.),
            ease(0., 7., f),
        ),
        Beat::Sweep => {
            let frame = crate::quest::sweep_frame(q.clock);
            let step = crate::quest::sweep_frame(q.clock + 1) - frame;
            one((
                swipe,
                frame as f32,
                if h.pause > 0 { 0. } else { step as f32 },
            ))
        }
        Beat::Tired if h.recover => fade((swipe, (48. + f).min(56.), 1.), guard, ease(2., 11., f)),
        Beat::Tired if press > 0. && q.parry == 0 => fade(spent, rocked, press),
        Beat::Tired => fade(
            (charge.0, charge.1, 0.),
            (
                "stagger",
                21. + 1.8 * exact_game_core::math::sin(f * 0.069),
                0.,
            ),
            ease(0., 5., f),
        ),
        Beat::Open => one((
            "stagger",
            21. - 11. * ease(0., 30., f) + 1.3 * exact_game_core::math::sin(q.water_time() * 5.52),
            0.,
        )),
        Beat::Break => fade(
            ("stagger", (10. + f * 0.55).min(33.), 0.55),
            idle,
            ease(12., 24., f),
        ),
        Beat::Fallen => {
            // The first key of fall matches key 16 of stagger.
            scale *= 1. - 0.999 * ease(23., crate::hunt::VANISH as f32, f);
            if f < 13. {
                one(("stagger", 10. + 6. * ease(0., 13., f), 0.))
            } else {
                one(("fall", ((f - 13.) * 0.71).min(33.), 0.))
            }
        }
    };
    (
        Pose {
            translation: p,
            rotation: Quat::from_axis_angle(Vec3::Y, PI - q.facing),
            scale: Vec3::ONE * scale,
        },
        action,
    )
}

fn blend_runs(lib: &Library, a: Playing, b: Playing, weight: f32) -> FrameClips {
    if weight <= 0. {
        return FrameClips::read(lib, Playback::Playing(&a));
    }
    if weight >= 1. {
        return FrameClips::read(lib, Playback::Playing(&b));
    }
    let mix = Fading {
        from: a,
        elapsed: (weight * 65536.) as u32,
        ticks: 65536,
        ease: exact_game_core::Curve::Linear,
    };
    FrameClips::read(lib, Playback::Fading(&b, &mix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Args, TheGame, IDENTITY, SEED};
    use exact_game_core::{InputEvent, InputKind, Player, Settings, Sim, Size, Tick, View, ViewId};

    fn joint(name: &str) -> u32 {
        model_joint("traveller.glb", name)
    }

    fn model_joint(asset: &str, name: &str) -> u32 {
        let skin = exact_game_asset::Catalogue::read(CATALOGUE)
            .unwrap()
            .find(Model::named(asset).0)
            .unwrap();
        let &(_, bytes) = RECORDS
            .iter()
            .find(|(digest, _)| *digest == skin.digest)
            .unwrap();
        let model = exact_game_asset::animation::AnimatedModel::read(bytes).unwrap();
        (0..model.node_count())
            .find(|&n| model.node(n).unwrap().name == name)
            .unwrap_or_else(|| panic!("missing {asset} joint {name}"))
    }

    fn crater_view() -> (Sim, Renderer, View, exact_game_3d::AnimationState) {
        let sim = Sim::new::<TheGame>(
            Args {
                vhar: true,
                ..Args::default()
            },
            SEED,
            IDENTITY,
        )
        .unwrap();
        let mut renderer = Renderer::for_post(Default::default(), 1, 1);
        let view = View::new(
            ViewId(0),
            Size {
                width: 960.,
                height: 540.,
            },
            1.,
        )
        .lit();
        let animation = crate::scene::register(&mut renderer);
        (sim, renderer, view, animation)
    }

    #[test]
    fn both_boot_soles_stay_planted_on_the_crater_overlook() {
        let (mut sim, mut renderer, mut view, animation) = crater_view();
        for (tick, kind) in [
            (2, InputKind::Pressed("forward".into())),
            (3, InputKind::Pressed("sprint".into())),
            (221, InputKind::Released("forward".into())),
            (221, InputKind::Released("sprint".into())),
        ] {
            sim.input(InputEvent {
                at: Tick(tick),
                player: Player(0),
                kind,
            })
            .unwrap();
        }
        let boots = [(joint("Boot.L"), 0.051), (joint("Boot.R"), -0.051)];
        sim.step(250);
        let stop = sim.world().resource::<Walk>().position;
        assert!(
            (788.5..791.8).contains(&stop.x),
            "missed the overlook at {stop:?}"
        );
        for _ in 0..240 {
            renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
            let s = sim.world().resource::<Walk>();
            let (hero, _) = sim
                .looks()
                .instances::<ModelLook>()
                .find(|(_, look)| look.model == Model::named("traveller.glb"))
                .unwrap();
            for (boot, side) in boots {
                let ankle = animation.node(None, hero, (sim.tick(), 1.), boot).unwrap();
                for z in [-0.078, 0.143] {
                    let sole = placement(&s).transform(ankle.point(Vec3::new(side, -0.092, z)));
                    let gap = sole.y - crate::realm::ground(sole.x, sole.z);
                    assert!(gap.abs() < 0.002, "boot {boot} at {sole:?}, gap {gap} m");
                }
            }
            assert_eq!(s.position, stop, "feet slid during idle");
        }
    }

    #[test]
    fn the_blade_reaches_the_damage_sample_in_the_rendered_hand() {
        let (mut sim, mut renderer, mut view, animation) = crater_view();
        for key in ["forward", "sprint"] {
            sim.input(InputEvent {
                at: Tick(1),
                player: Player(0),
                kind: InputKind::Pressed(key.into()),
            })
            .unwrap();
            sim.input(InputEvent {
                at: Tick(595),
                player: Player(0),
                kind: InputKind::Released(key.into()),
            })
            .unwrap();
        }
        let hand = model_joint("fen0.glb", "RightHand");
        let mut checked = 0;
        let joints = [joint("Boot.L"), joint("Boot.R"), joint("Head")];
        let mut contact = None;
        let mut deflection = 0_f32;
        sim.step(480);
        for _ in 0..300 {
            renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
            let s = sim.world().resource::<Walk>();
            if s.quest.hurt >= HURT - 24 {
                let (hero, _) = sim
                    .looks()
                    .instances::<ModelLook>()
                    .find(|(_, look)| look.model == Model::named("traveller.glb"))
                    .unwrap();
                let pose = joints.map(|node| {
                    animation
                        .node(None, hero, (sim.tick(), 1.), node)
                        .unwrap()
                        .point(Vec3::ZERO)
                });
                let start = contact.get_or_insert(pose);
                for i in [0, 1] {
                    assert!((pose[i] - start[i]).length() < 0.005, "boot {i} drifted");
                }
                deflection = deflection.max((pose[2] - start[2]).length());
            }
            let h = s.pack.hunters[14];
            if h.beat != Beat::Sweep || !(4..=13).contains(&h.clock) {
                continue;
            }
            let (owner, _) = sim
                .looks()
                .instances::<Place>()
                .find(|(_, p)| p.0.translation == h.at)
                .unwrap();
            let wrist = animation.node(None, owner, (sim.tick(), 1.), hand).unwrap();
            let grip = Vec3::new(-0.053536, -0.102980, 0.108632);
            let f = crate::quest::sweep_frame(h.clock) + 57 * u32::from(h.reverse);
            for j in 0..2 {
                let contact = crate::ward::sample(include_bytes!("../assets/fen0.bin"), 2 * f + j);
                let blade = Vec3::new(-0.428714, -0.587785, 0.686085);
                let drawn = wrist.point(grip + blade * (j as f32 * 1.36));
                assert!(
                    (contact - drawn).length() < 0.002,
                    "frame {f} at {:?}, {contact:?} vs {drawn:?}",
                    sim.tick()
                );
            }
            checked += 1;
        }
        assert!(deflection > 0.14, "head travelled {deflection} m");
        assert!(checked >= 5, "only {checked} samples");
    }

    // Sample the final blended rig, including the independent spell and
    // stride clocks. These are the braid centres at the collar, lower gold
    // band and tip in Braid.2 bind space (art/traveller.py).
    fn braid_clearance() -> impl Fn(&dyn Fn(u32, Vec3) -> Vec3, &Walk) {
        let braid = joint("Braid.2");
        let chest = joint("Chest");
        let panel = joint("Cape.L.0");
        let blade = joint("Dawn");
        move |at, s| {
            let tick = s.ticks;
            let collar = at(braid, Vec3::new(0.013, 0.004, 0.027));
            let band = at(braid, Vec3::new(0.019, -0.145, -0.021));
            let tip = at(braid, Vec3::new(0.023, -0.224, -0.044));
            let depth = |node, p: Vec3| {
                let origin = at(node, Vec3::ZERO);
                let back = origin - at(node, Vec3::Z);
                (p - origin).dot(back) / back.dot(back)
            };
            // The folded mantle narrows towards the shoulder. During a
            // cut the two cape panels can twist away from one another.
            assert!(depth(chest, collar) > 0.185, "braid in collar at {tick}");
            let turning = s.quest.cutting() || s.quest.shoving();
            let (near, far) = if turning { (0.03, 0.17) } else { (0.06, 0.125) };
            let grip = at(blade, Vec3::ZERO);
            let axis = at(blade, Vec3::Z) - grip;
            for (p, clearance) in [(band, 0.065), (tip, 0.05)] {
                let offset = depth(panel, p);
                assert!(offset > near, "braid in cape at {tick}, depth {offset} m");
                assert!(offset < far, "braid floating at {tick}, depth {offset} m");
                let along = -depth(blade, p);
                let nearest = grip + axis * along.clamp(0.19, 1.14);
                let gap = (p - nearest).length() / axis.length();
                assert!(gap > clearance, "braid to blade {gap} m at {tick}");
            }
        }
    }

    #[test]
    fn the_rider_keeps_contact_while_the_free_hem_catches_the_wind() {
        let check_braid = braid_clearance();
        let fold = joint("Cape.R.3");
        let corner = joint("Corner.R");
        let edge = joint("Tip.R");
        let mut previous = Vec3::ZERO;
        let mut flutter = 0_f32;
        let mut trot_curl = 0_f32;
        let mut curl = 0_f32;
        let wrists = [joint("Wrist.R"), joint("Wrist.L")];
        let shins = [joint("Shin.R"), joint("Shin.L")];
        let boots = [joint("Boot.R"), joint("Boot.L")];
        let poll = model_joint("rowan.glb", "Poll");
        let head = joint("Head");
        let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
        let mut renderer = Renderer::for_post(Default::default(), 1, 1);
        let mut view = View::new(
            ViewId(0),
            Size {
                width: 960.,
                height: 540.,
            },
            1.,
        )
        .lit();
        let animation = crate::scene::register(&mut renderer);
        for (tick, key, down) in [
            (1, "right", true),
            (523, "right", false),
            (553, "use", true),
            (555, "use", false),
            (731, "right", true),
            (837, "sprint", true),
            (939, "right", false),
            (949, "use", true),
            (951, "use", false),
        ] {
            sim.input(InputEvent {
                at: Tick(tick),
                player: Player(0),
                kind: if down {
                    InputKind::Pressed(key.into())
                } else {
                    InputKind::Released(key.into())
                },
            })
            .unwrap();
        }
        let mut last = None;
        let mut held = 0;
        let mut idle = 0;
        let mut planted = 0;
        // Keep both reins separate during the steady part of each gait.
        let mut trot = [Vec::new(), Vec::new()];
        let mut gallop = [Vec::new(), Vec::new()];
        sim.step(520);
        for _ in 0..600 {
            renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
            let s = *sim.world().resource::<Walk>();
            let (owner, _) = sim
                .looks()
                .instances::<ModelLook>()
                .find(|(_, l)| l.model == Model::named("traveller.glb"))
                .unwrap();
            let at = |node, v| {
                placement(&s).transform(
                    animation
                        .node(None, owner, (sim.tick(), 1.), node)
                        .unwrap()
                        .point(v),
                )
            };
            check_braid(&at, &s);
            // Compare the embroidered corner with the same point carried
            // by the parent alone. Subtract the horse and rider motion.
            let shift = at(corner, Vec3::new(-0.051, -0.129, 0.011))
                - at(fold, Vec3::new(-0.194, -0.129, -0.003));
            // Measure the extra bend below the last fold, even at full gallop.
            let bend = (at(edge, Vec3::new(-0.051, -0.064, 0.007))
                - at(corner, Vec3::new(-0.051, -0.129, 0.011)))
            .length();
            assert!((shift - previous).length() < 0.04, "hem at {}", s.ticks);
            if s.gait < 0.1 || !s.riding() {
                assert!(shift.length() < 0.001);
                assert!(bend < 0.001);
            }
            if (s.gait - 5.85).abs() < 0.05 && s.riding() {
                trot_curl = trot_curl.max(bend);
            }
            if s.gait > 10. {
                flutter = flutter.max(shift.length());
                curl = curl.max(bend);
            }
            previous = shift;
            let now = at(head, Vec3::ZERO);
            if let Some(prev) = last {
                let d: Vec3 = now - prev;
                if s.rowan.seat < 90 && s.gait < 1. {
                    assert!(d.length() < 0.13, "head at {} {d:?}", s.ticks);
                }
            }
            last = Some(now);
            let f = s.rowan.frame();
            if s.riding() && f < 90. {
                let horse = s.horse_pose();
                let up = horse.rotation.rotate(Vec3::Y);
                let side = if s.rowan.left { 1. } else { -1. };
                for i in 0..2 {
                    let lead = i == s.rowan.left as usize;
                    let ankle = at(boots[i], Vec3::ZERO);
                    let shin = at(shins[i], Vec3::ZERO) - ankle;
                    let boot_up = at(boots[i], Vec3::Y) - ankle;
                    assert!(
                        shin.normalize_or_zero().dot(boot_up.normalize_or_zero()) > 0.7,
                        "boot {i} folded at {f}"
                    );
                    // In the saddle frame the toe must enter from behind the
                    // iron, between its rails. The heel stays on the near side.
                    let sign = if i == 0 { -1. } else { 1. };
                    let local = |v| {
                        let d = at(boots[i], v) - horse.translation;
                        Vec3::new(
                            sign * d.dot(horse.rotation.rotate(Vec3::X)),
                            d.dot(up),
                            d.dot(horse.rotation.rotate(Vec3::Z)),
                        ) * (1. / 1.08)
                    };
                    let toe = local(Vec3::new(sign * 0.06, -0.07, 0.15));
                    let sole = local(Vec3::new(sign * 0.055, -0.092, 0.09));
                    let seated = if lead { 54. } else { 83. };
                    if toe.z > 0.144 && toe.x < 0.49 && toe.y > 0.80 {
                        assert!(
                            (0.374..0.435).contains(&toe.x) && toe.y > 0.92,
                            "toe crossing iron at {f} {toe:?}"
                        );
                    }
                    if f >= seated {
                        let heel = local(Vec3::new(sign * 0.04, -0.07, -0.07));
                        assert!(heel.z < 0.04 && toe.z > 0.19, "boot depth at {f}");
                        assert!(
                            (sole.z - 0.144).abs() < 0.014 && (sole.y - 0.922).abs() < 0.009,
                            "sole off tread at {f} {sole:?}"
                        );
                    }
                    let grip = if lead && (25.0..=72.).contains(&f) {
                        planted += 1;
                        Vec3::new(side * 0.13, 1.519, 0.214)
                    } else if !lead && (18.0..=43.).contains(&f) {
                        Vec3::new(side * 0.115, 1.569, -0.29)
                    } else {
                        continue;
                    };
                    let palm = at(wrists[i], Vec3::new(0., -0.064, 0.012));
                    let brace = horse.transform(grip * (1.09 / 1.08));
                    assert!((palm - brace).length() < 0.02, "grip {i} at {f}");
                    let back = at(wrists[i], Vec3::X) - at(wrists[i], Vec3::ZERO);
                    let outward = if i == 0 { -back } else { back };
                    assert!(
                        outward.normalize_or_zero().dot(up) > 0.88,
                        "palm up {i} at {f}"
                    );
                }
            }
            if f >= 88. {
                let horse = s.horse_pose();
                let height = |p: Vec3| (p - horse.translation).dot(horse.rotation.rotate(Vec3::Y));
                let (rowan, _) = sim
                    .looks()
                    .instances::<ModelLook>()
                    .find(|(_, l)| l.model == Model::named("rowan.glb"))
                    .unwrap();
                let skull = animation.node(None, rowan, (sim.tick(), 1.), poll).unwrap();
                let mut bit = 0.;
                let mut middle = 0.;
                s.tack(|name, id, pose| {
                    if name != "@rein" {
                        return;
                    }
                    if id % 8 == 1 {
                        let side = if id == 1 { -1. } else { 1. };
                        let ring =
                            horse.transform(skull.point(Vec3::new(side * 0.079, -0.31, 0.19)));
                        let gap = (pose.translation - ring).length();
                        assert!(gap < 0.004, "bit ring at {} gap {gap}", s.ticks);
                        bit = height(pose.translation);
                    } else if id % 8 == 5 {
                        middle = height(pose.translation);
                    } else if id % 8 == 0 {
                        let side = id / 8 - 1;
                        let end = pose.transform(-Vec3::Z);
                        let palm = at(wrists[side], Vec3::new(0., -0.064, 0.012));
                        assert!(
                            (palm - end).length() < 0.004,
                            "rein at {} {:?} {:?}",
                            s.ticks,
                            palm,
                            end
                        );
                        if s.rowan.seat == crate::ride::SWING && s.gait < 0.01 {
                            let hand = height(palm);
                            let sag = (bit + hand) * 0.5 - middle;
                            assert!((1.72..1.79).contains(&hand), "idle hand at {hand} m");
                            assert!((0.16..0.22).contains(&sag), "idle rein sag {sag} m");
                            idle += 1;
                        } else if (s.gait - 5.85).abs() < 0.05 {
                            trot[side].push((bit, height(palm)));
                        } else if s.gait > 11.5 {
                            gallop[side].push((bit, height(palm)));
                        }
                        held += 1;
                    }
                });
            }
        }
        // Measure the grip at the bit's low and high points in the saddle frame.
        for mut cycle in trot.into_iter().chain(gallop) {
            assert!(cycle.len() >= 36);
            cycle.sort_by(|a, b| a.0.total_cmp(&b.0));
            let rise = cycle.last().unwrap().1 - cycle[0].1;
            assert!((0.012..0.05).contains(&rise), "grip rose {rise} m");
        }
        assert!(flutter > 0.045, "free corner only moved {flutter} m");
        assert!((0.025..0.065).contains(&curl), "edge curled {curl} m");
        assert!(
            trot_curl > 0.005 && trot_curl < 0.5 * curl,
            "edge curled {trot_curl} m at trot and {curl} m at gallop"
        );
        assert!(idle > 0);
        assert!(held > 240 && planted > 78 && !sim.world().resource::<Walk>().riding());
    }

    #[test]
    fn dawn_tracks_the_catch_and_each_glove_and_only_casts_emit_water() {
        let check_braid = braid_clearance();
        let mut sim = Sim::new::<TheGame>(
            Args {
                fight_test: true,
                ..Args::default()
            },
            SEED,
            IDENTITY,
        )
        .unwrap();
        let mut renderer = Renderer::for_post(Default::default(), 1, 1);
        let mut view = View::new(
            ViewId(0),
            Size {
                width: 960.,
                height: 540.,
            },
            1.,
        )
        .lit();
        let animation = crate::scene::register(&mut renderer);
        let blade = joint("Dawn");
        let wrist = joint("Wrist.R");
        let other = joint("Wrist.L");
        let lead = joint("Shoulder.L");
        let middle = joint("Middle.L.2");
        let shoulder = joint("Shoulder.R");
        let elbow = joint("Elbow.R");
        let chest = joint("Chest");
        let mut hits = 0;
        let mut cast_ticks = 0;
        let mut turn = 0.;
        let mut last_yaw = 0.;
        let mut shoves = 0;
        for _ in 0..745 {
            renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
            let s = *sim.world().resource::<Walk>();
            let (owner, _) = sim
                .looks()
                .instances::<ModelLook>()
                .find(|(_, look)| look.model == Model::named("traveller.glb"))
                .unwrap();
            let at = |i, p| {
                animation
                    .node(None, owner, (sim.tick(), 1.), i)
                    .unwrap()
                    .point(p)
            };
            if s.quest.action == Action::Spin {
                let front = at(chest, Vec3::Z) - at(chest, Vec3::ZERO);
                let yaw = front.x.atan2(front.z);
                if s.quest.frame <= s.quest.contact_frame() {
                    assert!(front.z > 0.5, "turned away before contact at {}", s.ticks);
                } else {
                    let delta = yaw - last_yaw;
                    turn += delta.sin().atan2(delta.cos());
                }
                last_yaw = yaw;
            }
            check_braid(&at, &s);
            let palm = at(wrist, Vec3::new(0., -0.064, 0.012));
            let grip = at(blade, Vec3::ZERO);
            if s.quest.shoving() && s.quest.shield > SHIELD - 14 {
                let hand = at(other, Vec3::new(0., -0.064, 0.012));
                let light = crate::ward::charge(&s).unwrap();
                assert!((placement(&s).transform(hand) - light.tip).length() < 0.002);
                if s.quest.shield == SHIELD - 10 {
                    let left = at(other, Vec3::ZERO);
                    let reach = (left - at(lead, Vec3::ZERO)).length();
                    assert!((0.485..0.499).contains(&reach), "Veil reach {reach}");
                    assert!(at(middle, Vec3::ZERO).y > left.y + 0.10, "open palm");
                }
                shoves += 1;
            }
            if s.quest.equip < 22 {
                let catch = at(chest, Vec3::new(-0.236, 0.459, -0.187));
                assert!((grip - catch).length() < 0.002, "catch at tick {}", s.ticks);
                continue;
            }
            assert!((palm - grip).length() < 0.001, "palm at tick {}", s.ticks);
            let offhand = at(other, Vec3::new(0., -0.064, 0.012));
            let lower = at(blade, Vec3::new(0., 0., -0.102));
            if s.quest.equip == EQUIPPED && s.quest.action == Action::Free && s.gait < 0.1 {
                let arm = at(elbow, Vec3::ZERO) - at(shoulder, Vec3::ZERO);
                assert!(arm.x.abs() < 0.091 && arm.y < -0.245, "idle arm {arm:?}");
                assert!(palm.x.abs() < 0.325 && palm.y < 0.84, "idle palm {palm:?}");
                let tip = at(blade, Vec3::new(0., 0., 1.14));
                assert!((0.16..0.54).contains(&tip.y), "idle tip {tip:?}");
            }
            if s.quest.action == Action::Finish && (17..=50).contains(&s.quest.frame) {
                assert!(
                    (lower - offhand).length() < 0.002,
                    "two hands at tick {}",
                    s.ticks
                );
            } else if s.quest.action != Action::Finish {
                assert!(
                    (lower - offhand).length() > 0.095,
                    "one hand at tick {}",
                    s.ticks
                );
            }
            if s.quest.action != Action::Draw
                && (!s.quest.cutting() || s.quest.frame != s.quest.contact_frame())
            {
                continue;
            }
            let stream = crate::ward::stream(&s);
            if s.quest.action == Action::Draw {
                let water = stream.unwrap().0;
                assert!(
                    (placement(&s).transform(palm) - water).length() < 0.002,
                    "palm {:?} water {:?} at {}",
                    placement(&s).transform(palm),
                    water,
                    s.quest.frame
                );
                cast_ticks += 1;
                continue;
            }
            let tip = placement(&s).transform(at(blade, Vec3::new(0., 0., 1.14)));
            if s.quest.quarter == 0 {
                assert!((tip - crate::ward::tip_at(&s, s.quest.frame)).length() < 0.002);
            }
            assert!(stream.is_none());
            if s.quest.freeze == 0 && s.quest.quarter == 0 {
                hits += 1;
            }
        }
        // Three cuts before the second cast and four more through the spin.
        // The last cast starts while the drums are still playing.
        // The chest starts slightly open and returns to a side-on guard.
        assert!(
            (300.0..370.0).contains(&turn.to_degrees()),
            "follow-through {turn} rad"
        );
        assert_eq!(hits, 7);
        assert_eq!(cast_ticks, 3 * 38);
        assert_eq!(shoves, 3 * 14);
    }

    #[test]
    fn drawing_and_casting_keep_the_boot_track_and_the_spell_in_the_palm() {
        let check_braid = braid_clearance();
        let boot = joint("Boot.R");
        let wrist = joint("Wrist.R");
        let blade = joint("Dawn");
        let replay = |fight_test, cast| {
            let mut sim = Sim::new::<TheGame>(
                Args {
                    fight_test,
                    ..Args::default()
                },
                SEED,
                IDENTITY,
            )
            .unwrap();
            let mut renderer = Renderer::for_post(Default::default(), 1, 1);
            let mut view = View::new(
                ViewId(0),
                Size {
                    width: 960.,
                    height: 540.,
                },
                1.,
            )
            .lit();
            let animation = crate::scene::register(&mut renderer);
            sim.input(InputEvent {
                at: Tick(1),
                player: Player(0),
                kind: InputKind::Pressed("forward".into()),
            })
            .unwrap();
            let mut points = Vec::new();
            // Interrupt the draw after the catch, while the hand is still high.
            if cast {
                sim.input(InputEvent {
                    at: Tick(39),
                    player: Player(0),
                    kind: InputKind::Pressed("cast".into()),
                })
                .unwrap();
            }
            let mut casts = Vec::new();
            let mut previous = None;
            let end = if cast { 80 } else { 58 };
            for tick in 1..=end {
                renderer.advance(&mut sim, &mut [&mut view], 1, &Settings::default());
                if tick < 35 {
                    continue;
                }
                let s = *sim.world().resource::<Walk>();
                let (owner, _) = sim
                    .looks()
                    .instances::<ModelLook>()
                    .find(|(_, look)| look.model == Model::named("traveller.glb"))
                    .unwrap();
                let at = |joint, p| {
                    animation
                        .node(None, owner, (sim.tick(), 1.), joint)
                        .unwrap()
                        .point(p)
                };
                check_braid(&at, &s);
                if cast {
                    let grip = at(wrist, Vec3::new(0., -0.064, 0.012));
                    let prev = previous.replace(grip).unwrap_or(grip);
                    if s.quest.action == Action::Draw {
                        if casts.is_empty() {
                            assert!((22..EQUIPPED).contains(&s.quest.equip));
                            let jump = (grip - prev).length();
                            assert!(jump < 0.14, "hand jumped {jump} m entering the cast");
                        }
                        let water = crate::ward::stream(&s).unwrap().0;
                        assert!((placement(&s).transform(grip) - water).length() < 0.002);
                        casts.push(at(boot, Vec3::ZERO));
                    } else if casts.len() == 38 {
                        let jump = (grip - prev).length();
                        assert!(jump < 0.14, "hand jumped {jump} m leaving the cast");
                    }
                    continue;
                }
                if fight_test {
                    assert_eq!(motion(&s).1, "legs-jog");
                    if s.quest.equip >= 22 {
                        let palm = at(wrist, Vec3::new(0., -0.064, 0.012));
                        assert!((palm - at(blade, Vec3::ZERO)).length() < 0.002);
                    }
                }
                points.push(at(boot, Vec3::ZERO));
            }
            if cast {
                assert_eq!(casts.len(), 38);
                let travel = casts
                    .iter()
                    .map(|p| (*p - casts[0]).length())
                    .fold(0., f32::max);
                assert!(travel > 0.31, "boot travel during moving cast {travel}");
            }
            points
        };
        let bare = replay(false, false);
        let drawing = replay(true, false);
        replay(true, true);
        assert!(bare.iter().any(|point| (*point - bare[0]).length() > 0.33));
        for (a, b) in bare.iter().zip(drawing) {
            assert!((*a - b).length() < 0.004, "jog {a:?}, drawing {b:?}");
        }
    }

    #[test]
    fn exact_interpolates_the_boot_across_contact_and_keeps_height_between_paces() {
        let head = joint("Head");
        let boot = joint("Boot.R");
        let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
        let mut renderer = Renderer::for_post(Default::default(), 1, 1);
        let mut view = View::new(
            ViewId(0),
            Size {
                width: 960.,
                height: 540.,
            },
            1.,
        )
        .lit();
        let animation = crate::scene::register(&mut renderer);
        for (tick, kind) in [
            (2, InputKind::Pressed("walk".into())),
            (2, InputKind::Pressed("forward".into())),
            (94, InputKind::Released("walk".into())),
            (125, InputKind::Pressed("sprint".into())),
            (149, InputKind::Released("forward".into())),
        ] {
            sim.input(InputEvent {
                at: Tick(tick),
                player: Player(0),
                kind,
            })
            .unwrap();
        }
        let advance = |r: &mut Renderer, s: &mut Sim, v: &mut View| {
            r.advance(s, &mut [v], 1, &Settings::default())
        };
        advance(&mut renderer, &mut sim, &mut view);
        let owner = sim
            .looks()
            .instances::<ModelLook>()
            .find(|(_, look)| look.model == Model::named("traveller.glb"))
            .unwrap()
            .0
            .clone();
        let at = |s: &Sim, joint, fraction| {
            animation
                .node(None, &owner, (s.tick(), fraction), joint)
                .unwrap()
        };
        let height = |s: &Sim| {
            placement(&s.world().resource::<Walk>())
                .transform(at(s, head, 1.).point(Vec3::ZERO))
                .y
        };
        let idle = height(&sim);
        let mut previous = 0.;
        let mut fastest = 0_f32;
        let mut planted = Vec::new();
        let mut crossed = false;
        for _ in 0..195 {
            advance(&mut renderer, &mut sim, &mut view);
            let s = *sim.world().resource::<Walk>();
            fastest = fastest.max(s.gait);
            let drop = idle - height(&sim);
            assert!(
                (-0.02..0.065).contains(&drop),
                "head dropped {drop} at {}",
                s.gait
            );
            if s.ticks < 94 && s.stride < previous {
                let [from, mid, to] = [0., 0.5, 1.].map(|f| at(&sim, boot, f).point(Vec3::ZERO));
                assert!((to - from).length() > 0.008, "{from:?} {to:?}");
                assert!(
                    (mid - (from + to) * 0.5).length() < 0.002,
                    "{from:?} {mid:?} {to:?}"
                );
                crossed = true;
            }
            if crossed && s.ticks < 94 && s.stride < 0.525 {
                let sole = at(&sim, boot, 1.).point(Vec3::new(-0.051, -0.092, 0.143));
                let tip = placement(&s).transform(sole);
                if s.stride > 0.16 {
                    planted.push(tip);
                }
            }
            previous = s.stride;
        }
        assert!(fastest > 6.8 && planted.len() > 12);
        for point in &planted {
            assert!(
                point.y.abs() < 0.001 && (*point - planted[0]).length() < 0.001,
                "toe moved from {:?} to {point:?}",
                planted[0]
            );
        }
        assert!((height(&sim) - idle).abs() < 0.003);
    }
}
