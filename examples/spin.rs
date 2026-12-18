//! Live frame server for the Mac spin inspector. Only the input script is
//! stored. The review camera and pose edits never enter the player's save.
use exact_game_core::math::{cos, sin, Pose, Quat, Vec3};
use exact_game_core::*;
use exact_game_native::{held, Command, Options, Shown, Start};
use exact_game_web::WebGame;
use rainharp::{quest::Action, Args, TheGame, Walk, IDENTITY, SEED};
use std::io::{BufRead, Write};

#[derive(Clone, Copy, Default, PartialEq, Debug, Data)]
struct Orbit {
    yaw: f32,
    elevation: f32,
    distance: f32,
    target: Vec3,
    trail: bool,
}
components! { resources: [Orbit] }

struct Review;
impl Game for Review {
    type Args = Args;
    fn registration() -> Registration {
        TheGame::registration().list(list())
    }
    fn setup(w: &mut World, args: &Args) {
        TheGame::setup(w, args);
        w.insert_resource(Orbit::default());
    }
    fn tick(w: &mut World, input: &Input, args: &Args) {
        TheGame::tick(w, input, args);
    }
    fn present(r: &Read, p: &mut Present, settings: &Settings) {
        TheGame::present(r, p, settings);
    }
    fn view(r: &Read, view: &mut ViewTick) {
        let orbit = *r.resource::<Orbit>();
        let state = r.resource::<Walk>();
        rainharp::grade(view, &state, orbit.trail);
        view.camera(state.camera());
        if orbit.distance > 0. {
            let (a, b) = (orbit.yaw, orbit.elevation);
            let line = Vec3::new(sin(a) * cos(b), -sin(b), -cos(a) * cos(b));
            let right = Vec3::new(cos(a), 0., sin(a));
            view.camera(Camera::new(
                Pose {
                    translation: orbit.target - line * orbit.distance,
                    rotation: Quat::from_columns(right, right.cross(line), -line),
                    ..Pose::IDENTITY
                },
                Lens::perspective(0.82, 0.07),
            ));
        }
    }
}

fn main() -> Result<(), String> {
    let options = Options::<Review> {
        title: "Rainharp Spin",
        start: Start::new(IDENTITY, Args::default())
            .seed(SEED)
            .producers(<TheGame as WebGame>::producers),
        bindings: Some(rainharp::bindings()),
        size: [1152., 648.],
    };
    let (mut host, _) = held::run(
        &options,
        &Command {
            held: true,
            // Select a real offscreen display. held::run leaves pixels in memory.
            report: Some("review".into()),
            ..Command::default()
        },
    )?;
    let mut events = held::script(include_str!("../mac/spin.input"))?
        .into_iter()
        .peekable();
    let mut poses = Vec::new();
    for _ in 0..2900 {
        while let Some((_, line)) = events.next_if(|(at, _)| *at == host.sim().tick().0) {
            let held::Line::Event(event) = line else {
                return Err("fix: use only input events".into());
            };
            host.apply(event)?;
            host.follow()?;
        }
        host.session.advance(1)?;
        let s = *host.sim().world().resource::<Walk>();
        if s.quest.action == Action::Spin {
            poses.push(s);
        } else if !poses.is_empty() {
            break;
        }
    }
    let Some(hit) = poses
        .iter()
        .position(|s| s.quest.pose_frame() == rainharp::quest::SPIN as f32)
    else {
        return Err("fix: update mac/spin.input to land the spinning strike".into());
    };
    let s = poses[hit];
    let victim = s
        .pack
        .hunters
        .iter()
        .zip(poses[hit - 1].pack.hunters)
        .position(|(now, before)| now.hp == 0 && before.hp > 0)
        .ok_or("fix: aim the spin at the wounded hunter")?;
    let delta = s.pack.hunters[victim].at - s.position;
    let centre = s.position + delta * 0.5 + Vec3::Y * 0.97;
    let mut sim =
        Sim::new::<Review>(Args::default(), SEED, IDENTITY).map_err(|e| format!("{e:?}"))?;
    let mut out = std::io::stdout().lock();
    // Header: first tick, contact key, then the actual animation times in quarter keys.
    write!(out, "{} {}", poses[0].ticks, rainharp::quest::SPIN).unwrap();
    for state in &poses {
        write!(out, " {}", state.quest.frame * 4 + state.quest.quarter).unwrap();
    }
    writeln!(out).unwrap();
    out.flush().unwrap();

    for request in std::io::stdin().lock().lines().map_while(Result::ok) {
        let fields = request
            .split_whitespace()
            .map(str::parse::<i32>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| "fix: send integer controls")?;
        let &[key, yaw, tilt, zoom, spacing, delay, trail] = fields.as_slice() else {
            return Err(
                "fix: supply pose, azimuth, tilt, distance, spacing, reaction offset and trail"
                    .into(),
            );
        };
        // At an omitted key hold the preceding world state until damage lands.
        let i = poses
            .partition_point(|p| (p.quest.frame * 4 + p.quest.quarter) as i32 <= key)
            .saturating_sub(1);
        let mut frame = poses[i];
        let key = key.clamp(0, poses.last().unwrap().quest.frame as i32 * 4) as u32;
        frame.quest.frame = key / 4;
        frame.quest.quarter = key % 4;
        let j = (i as i32 - delay.clamp(-8, 8)).clamp(0, poses.len() as i32 - 1) as usize;
        let mut opponent = poses[j].pack.hunters[victim];
        opponent.at += delta.normalize_or_zero() * (spacing as f32 * 0.01);
        frame.pack.hunters[victim] = opponent;
        let orbit = Orbit {
            yaw: rainharp::quest::angle(delta) + (yaw as f32).to_radians(),
            elevation: (tilt as f32).to_radians(),
            distance: zoom as f32 * 0.01,
            target: centre,
            trail: trail != 0,
        };
        sim.edit(|w| {
            *w.resource_mut::<Walk>() = frame;
            *w.resource_mut::<Orbit>() = orbit;
        });
        host.session
            .load(&sim.save_uncompressed())
            .map_err(|e| e.to_string())?;
        let Shown::Done(Some(rgba)) = host.draw(1., true, &mut |_| {})? else {
            return Err("fix: restore the offscreen Metal display".into());
        };
        if let Err(e) = out.write_all(&rgba).and_then(|_| out.flush()) {
            if e.kind() == std::io::ErrorKind::BrokenPipe {
                break; // The window closed during the draw.
            }
            return Err(e.to_string());
        }
    }
    Ok(())
}
