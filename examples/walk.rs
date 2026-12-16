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
    for frame in 1..=frames {
        for _ in 0..2 {
            while let Some((_, line)) = lines.next_if(|(at, _)| *at == world.sim().tick().0) {
                let held::Line::Event(event) = line else {
                    return Err("fix: supply only input events".into());
                };
                world.apply(event)?;
                world.follow()?;
            }
            world.session.advance(1)?;
        }
        let s = *world.sim().world().resource::<Walk>();
        let pose = s.camera().pose;
        let v = pose.translation;
        let q = pose.rotation;
        let pos = s.position;
        let (a, b, weight) = traveller::blend(&s);
        writeln!(
            poses,
            "{frame} {} {} {} {} {} {} {} {} {} {} {} {} {} {a} {b} {weight} {}",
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
            s.stride * 60.,
            s.portrait
        )
        .unwrap();
        let Shown::Done(Some(pixels)) = world.draw(1., true, &mut |_| {})? else {
            return Err("fix: restore the offscreen Metal display".into());
        };
        pipe.write_all(&pixels).map_err(|e| e.to_string())?;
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
