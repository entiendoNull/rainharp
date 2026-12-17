//! The game in a window: `cargo run`. `cargo run -- --held --ticks 60 --hash` runs
//! it with no window and prints the hash it ran to; add `--screenshot frame.png` to
//! inspect a deterministic render.
#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use exact_game_native::{run, Options, Start};
    use exact_game_web::WebGame;
    use rainharp::{bindings, Args, TheGame, IDENTITY, SEED};

    let start = Start::new(
        IDENTITY,
        Args {
            ride_test: std::env::var_os("RAINHARP_RIDE").is_some(),
            market_test: std::env::var_os("RAINHARP_MARKET").is_some(),
            hall_test: std::env::var_os("RAINHARP_HALL").is_some(),
            vhar: std::env::var_os("RAINHARP_VHAR").is_some(),
            walk_test: std::env::var_os("RAINHARP_WALK").is_some(),
            fight_test: std::env::var_os("RAINHARP_FIGHT").is_some(),
            ..Args::default()
        },
    )
    .seed(SEED)
    .consumer(rainharp::sound::output)
    .producers(<TheGame as WebGame>::producers);
    run::<TheGame>(Options {
        title: "Rainharp",
        start,
        bindings: Some(bindings()),
        size: [960.0, 540.0],
    })
}

#[cfg(target_arch = "wasm32")]
fn main() {}
