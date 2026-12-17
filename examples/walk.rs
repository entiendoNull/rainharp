//! Render a continuous take using the same poses as the Mac game.
//! stdout is raw RGBA. The companion TSV drives the Blender rig.
use exact_game_native::{held, Command, Options, Shown, Start};
use exact_game_native_sound::{Heard, Recorder, HELD};
use exact_game_web::WebGame;
use rainharp::{traveller, Args, TheGame, Walk, IDENTITY, SEED};
use std::io::Write;
use std::sync::OnceLock;
static OUTPUT: OnceLock<Recorder> = OnceLock::new();

fn recording(
    _: exact_game_native::Run,
    reader: exact_game_native::Reader,
) -> exact_game_native::Consumer {
    let device = Recorder::new(Some(HELD));
    device.tape().keep = true;
    assert!(OUTPUT.set(device.clone()).is_ok());
    Box::new(Heard::held(&rainharp::sound::bank(), reader, device))
}

fn main() -> Result<(), String> {
    let args = std::env::args()
        .skip(1)
        .map(|a| a.parse::<u32>().unwrap())
        .collect::<Vec<_>>();
    let [width, height, frames] = args[..] else {
        return Err("fix: pass width height frames".to_string());
    };
    let input = std::env::var("RAINHARP_INPUT").ok();
    let script = if let Some(path) = &input {
        held::script(
            &std::fs::read_to_string(path)
                .map_err(|e| format!("{e}. fix: supply a held script"))?,
        )?
    } else {
        vec![]
    };
    let mut lines = script.into_iter().peekable();
    let mut options = Options::<TheGame> {
        title: "Rainharp",
        start: Start::new(
            IDENTITY,
            Args {
                vhar: std::env::var_os("RAINHARP_VHAR").is_some(),
                walk_test: input.is_none(),
                ..Args::default()
            },
        )
        .seed(SEED)
        .producers(<TheGame as WebGame>::producers),
        bindings: Some(rainharp::bindings()),
        size: [width as f32, height as f32],
    };
    let command = Command {
        held: true,
        screenshot: Some("take".into()),
        ..Command::default()
    };
    let (mut world, _) = held::run(&options, &command)?;
    let mut poses = std::io::BufWriter::new(std::fs::File::create("target/walk.tsv").unwrap());
    let mut pipe = std::io::stdout().lock();
    let survey = std::env::var_os("RAINHARP_SURVEY").is_some();
    let audio_only = std::env::var_os("RAINHARP_AUDIO_ONLY").is_some();
    // A Blender key covers two ticks. The quest film shows both of them.
    let every_tick = std::env::var("RAINHARP_RATE").as_deref() == Ok("60");
    let mut previous = None;
    let mut joints = std::io::BufWriter::new(std::fs::File::create("target/ward.tsv").unwrap());
    for frame in 1..=frames {
        for subframe in 0..2 {
            while let Some((_, line)) = lines.next_if(|(at, _)| *at == world.sim().tick().0) {
                let held::Line::Event(event) = line else {
                    return Err("fix: supply only input events".into());
                };
                world.apply(event)?;
                world.follow()?;
            }
            world.session.advance(1)?;
            if !survey && !audio_only && (every_tick || subframe == 1) {
                let Shown::Done(Some(pixels)) = world.draw(1., true, &mut |_| {})? else {
                    return Err("fix: restore the offscreen Metal display".into());
                };
                pipe.write_all(&pixels).map_err(|e| e.to_string())?;
            }
        }
        let s = *world.sim().world().resource::<Walk>();
        let event = (
            s.quest.stage,
            s.quest.beat,
            s.quest.life,
            s.quest.action,
            s.realm.region,
            s.quest.selected,
            s.pack
                .hunters
                .iter()
                .filter(|h| h.alert > 0 && h.alive())
                .count(),
        );
        if survey && (previous != Some(event) || frame % 120 == 0) {
            let h = s.quest.hart;
            eprintln!(
                "{:4} {:.1},{:.1} yaw {:.3}   {:?}    target {:.1},{:.1}  gap {:.1}  music {:.2?}",
                s.ticks,
                s.position.x,
                s.position.z,
                s.yaw,
                event,
                h.x,
                h.z,
                (s.position - h).length(),
                rainharp::sound::music(&s)
            );
            previous = Some(event);
        }
        let mut joint = |name: &str, k: usize, p: exact_game_core::math::Pose| {
            if name == "@rain" {
                return;
            }

            let v = p.translation;
            let q = p.rotation;
            writeln!(
                joints,
                "{frame} {name} {k} {} {} {} {} {} {} {} {} {} {}",
                v.x, -v.z, v.y, q.w, q.x, -q.z, q.y, p.scale.x, p.scale.z, p.scale.y
            )
            .unwrap();
        };
        rainharp::ward::parts(&s, &mut joint);
        rainharp::ward::water(&s, &mut joint);
        joint("@messenger", 0, traveller::placement(&s));
        let mut people = Vec::new();
        rainharp::market::residents(&s, |id, kind, pose, motion| {
            joint("@resident", id, pose);
            if frame % 4 == 1 {
                people.push((id, kind, motion));
            }
        });
        let mut enemies = Vec::new();
        for (id, h) in s.pack.hunters.iter().enumerate() {
            if h.visible(s.position) {
                let (pose, action) = traveller::enemy(&s, h, id);
                joint("@ashbound", id, pose);
                enemies.push((id, action));
            }
        }
        for (id, action) in enemies {
            let (a, t, _) = action.first;
            let (b, u, _) = action.second;
            writeln!(
                joints,
                "{frame} clips {id} {a} {t} {b} {u} {}",
                action.weight
            )
            .unwrap();
        }
        for (id, kind, motion) in people {
            let idle = s.ticks.wrapping_add(id as u32 * 37) % 240;
            writeln!(
                joints,
                "{frame} resident {id} {kind} {idle} {} {} {}",
                motion.clip, motion.frame, motion.weight
            )
            .unwrap();
        }
        if (s.rowan.at - s.position).length() < 68. {
            let motion = s.horse_motion();
            let at = |(name, tick, _)| {
                (
                    name,
                    if matches!(name, "courser-rest" | "courser-graze") {
                        tick * 0.5
                    } else {
                        tick
                    },
                )
            };
            let (a, t) = at(motion.first);
            let (b, phase) = at(motion.second);
            writeln!(
                joints,
                "{frame} rowan 0 {a} {t} {b} {phase} {}",
                motion.weight
            )
            .unwrap();
        }
        let pose = s.camera().pose;
        let v = pose.translation;
        let q = pose.rotation;
        let pos = s.position;
        let (a, b, weight, phase) = traveller::motion(&s);
        writeln!(
            poses,
            "{frame} {} {} {} {} {} {} {} {} {} {} {} {} {} {a} {b} {weight} {} {} {}",
            v.x,
            -v.z,
            v.y,
            q.w,
            q.x,
            -q.z,
            q.y,
            pos.x,
            -pos.z,
            pos.y,
            s.heading,
            s.ticks % 240,
            if a == "seat-rest" {
                (s.ticks % 240) as f32 * 0.25
            } else {
                phase
            },
            s.portrait,
            s.field_of_view(),
            if b == "seat-rest" {
                (s.ticks % 240) as f32 * 0.25
            } else if b == "hem-wind" {
                traveller::wind_phase(&s)
            } else if traveller::follows_stride(b) {
                s.stride * 60.
            } else {
                phase
            }
        )
        .unwrap();
    }
    if survey {
        return Ok(());
    }
    // Play the same inputs through Exact's held audio consumer.
    options.start = options.start.consumer(recording);
    let (_, audio) = held::run(
        &options,
        &Command {
            held: true,
            ticks: u64::from(frames) * 2,
            input: input.map(Into::into),
            ..Command::default()
        },
    )?;
    assert_eq!(audio.hash, world.session.hash().map_err(|e| e.to_string())?);
    let tape = OUTPUT.get().unwrap().tape();
    let bytes: Vec<_> = tape.kept.iter().flat_map(|x| x.to_le_bytes()).collect();
    assert!(!bytes.is_empty());
    std::fs::write("target/walk.f32", bytes).map_err(|e| e.to_string())?;
    Ok(())
}
