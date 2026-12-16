use crate::{quest::Action, Walk};
use exact_game_3d::{Animate, ModelAssets, ModelLook, Solids};
use exact_game_asset::{Model, Shelf};
use exact_game_clips::{Clip, ClipId, Fading, FrameClips, Library, Mode, Playback, Playing};
use exact_game_core::{
    math::{Pose, Quat, Vec3},
    GlobalOut,
};
use exact_game_render_core::{Place, Renderer};
use std::f32::consts::PI;

pub fn register(renderer: &mut Renderer, solids: Solids) -> exact_game_3d::AnimationState {
    const ROWS: u32 = include!(concat!(env!("OUT_DIR"), "/rows.rs"));
    const CATALOGUE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/catalogue"));
    const RECORDS: &[(u64, &[u8])] = include!(concat!(env!("OUT_DIR"), "/records.rs"));
    let assets = ModelAssets::new(Shelf::default(), CATALOGUE).expect("baked Rainharp catalogue");
    let (solids, animation) = solids
        .animated_models(assets, 1, ROWS)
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

pub fn motion(s: &Walk) -> (&'static str, &'static str, f32, f32) {
    let name = match s.quest.action {
        Action::Draw => "upwell",
        Action::Swing => "sweep",
        Action::Step => "sidestep",
        Action::Free => {
            let (a, b, w) = blend(s);
            return (a, b, w, s.stride * 60.);
        }
    };
    (name, name, 1., s.quest.frame as f32)
}
pub fn placement(s: &Walk) -> Pose {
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
    let speed = s.velocity.length() / stride(s.gait);
    let (a, b, weight, tick) = motion(s);
    let clip = |name| {
        if name == "rest" {
            cycle(name, (s.ticks % 240) as f32, 1.)
        } else {
            cycle(
                name,
                tick,
                if s.quest.action == Action::Free {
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

    #[test]
    fn exact_interpolates_the_boot_across_contact_and_keeps_height_between_paces() {
        const RECORDS: &[(u64, &[u8])] = include!(concat!(env!("OUT_DIR"), "/records.rs"));
        let model = exact_game_asset::animation::AnimatedModel::read(RECORDS[0].1).unwrap();
        let node = |name| {
            (0..model.node_count())
                .find(|&n| model.node(n).unwrap().name == name)
                .unwrap()
        };
        let head = node("Head");
        let boot = node("Boot.R");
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
        let owner = sim.looks().instances::<Animate>().next().unwrap().0.clone();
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
