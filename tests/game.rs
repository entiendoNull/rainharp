use exact_game_core::{Player, Sim};
use exact_game_scenario::{Expect, Pin, PlayerStart, Scenario, Start, Step, ViewStart};
use rainharp::{Args, TheGame, IDENTITY, SEED};
pub fn drive() -> Scenario {
    let start = Start::new(&Args::default(), SEED, IDENTITY)
        .player(PlayerStart::new(
            Player(0),
            &[
                "forward", "back", "left", "right", "east", "west", "up", "down", "sprint", "walk",
                "portrait",
            ],
        ))
        .view(ViewStart::new(0, 960., 540., 1.));
    Scenario::new(
        "Follow the bronze inlay, look at the harp and stop at the rail",
        start,
    )
    .step(Step::hold(Player(0), "forward", 60))
    .expect(Expect::pin(Pin {
        world: Some(0xe90898fd672b2573),
        emitted: Some(0x66fe275ca6a51b3b),
        state: None,
    }))
    .step(Step::hold(Player(0), "east", 12))
    .step(Step::hold(Player(0), "forward", 95))
    .step(Step::advance(30))
    .step(Step::hold(Player(0), "portrait", 36))
    .expect(Expect::pin(Pin {
        world: Some(0x8693c6f622f1b7d7),
        emitted: Some(0x524adbc498d1f377),
        state: None,
    }))
}
#[test]
fn the_walk_matches_its_pins() {
    drive().run::<TheGame>().assert();
}
#[test]
fn a_save_loads_back_to_an_equal_hash() {
    let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
    sim.step(30);
    let loaded = Sim::load::<TheGame>(&sim.save()).unwrap();
    assert_eq!(loaded.hash(), sim.hash());
}
