use exact_game_core::{Player, Sim};
use exact_game_scenario::{Condition, ConditionValue};
use exact_game_scenario::{Expect, Pin, PlayerStart, Scenario, Start, Step, ViewStart};
use rainharp::{quest::Stage, Walk};
use rainharp::{Args, TheGame, IDENTITY, SEED};
pub fn drive() -> Scenario {
    let start = Start::new(&Args::default(), SEED, IDENTITY)
        .player(PlayerStart::new(
            Player(0),
            &[
                "forward", "back", "left", "right", "east", "west", "up", "down", "sprint", "walk",
                "portrait", "use", "cast", "dodge", "strike", "aim", "steady", "hide", "look",
                "help", "shield",
            ],
        ))
        .view(ViewStart::new(0, 960., 540., 1.));
    Scenario::new(
        "Visit the sealed cistern, learn Upwell, free the hart and bring the water home",
        start,
    )
    .step(Step::hold(Player(0), "cast", 1))
    .step(Step::hold(Player(0), "right", 510))
    .step(Step::hold(Player(0), "left", 510))
    .step(Step::advance(20))
    .step(Step::hold(Player(0), "forward", 24))
    .step(Step::hold(Player(0), "use", 1))
    .step(Step::hold(Player(0), "cast", 1))
    .step(Step::hold(Player(0), "right", 46))
    .step(Step::hold(Player(0), "cast", 1))
    .step(Step::hold(Player(0), "right", 280))
    .step(Step::advance(10))
    .expect(Expect::pin(Pin {
        world: Some(0x4bf2096bc2eb47d5),
        emitted: Some(0x32cec19a3df48f21),
        state: None,
    }))
    .step(Step::hold(Player(0), "right", 136))
    .step(Step::advance(235))
    .step(Step::hold(Player(0), "cast", 2))
    .step(Step::advance(36))
    .step(Step::hold(Player(0), "strike", 2))
    .step(Step::advance(60))
    .expect(Expect::pin(Pin {
        world: Some(0x31fac9c1a2b0e078),
        emitted: Some(0x6922a5ee6a570acc),
        state: None,
    }))
    .step(Step::advance(87))
    .step(Step::hold(Player(0), "shield", 2))
    .step(Step::advance(73))
    .step(Step::hold(Player(0), "cast", 2))
    .step(Step::advance(36))
    .step(Step::hold(Player(0), "strike", 2))
    .step(Step::advance(158))
    .expect(Expect::world(Condition::new("freed", |read| {
        let w = read.resource::<Walk>();
        ConditionValue::new(
            w.quest.stage == Stage::Freed,
            format!(
                "{:?} {:?} {} {}",
                (w.quest.stage, w.quest.beat, w.quest.seams),
                w.position,
                w.yaw,
                w.quest.clock
            ),
        )
    })))
    .expect(Expect::pin(Pin {
        world: Some(0x158c1e6350c31d01),
        emitted: Some(0x837a16c2502b4fbf),
        state: None,
    }))
    .step(Step::axis(Player(0), "look", [0.507945, 0.]))
    .step(Step::axis(Player(0), "look", [0., 0.]))
    .step(Step::hold(Player(0), "forward", 165))
    .step(Step::press(Player(0), "use"))
    .step(Step::advance(76))
    .expect(Expect::world(Condition::new("sluice opens", |read| {
        let w = read.resource::<Walk>();
        ConditionValue::new(
            w.quest.stage == Stage::Return && !w.quest.playing(),
            format!("{:?} {:?}", w.quest.stage, w.position),
        )
    })))
    .expect(Expect::pin(Pin {
        world: Some(0xeabe4d6127216853),
        emitted: Some(0x25c05ba356f36fc1),
        state: None,
    }))
    .step(Step::axis(Player(0), "look", [std::f32::consts::PI, 0.]))
    .step(Step::axis(Player(0), "look", [0., 0.]))
    .step(Step::hold(Player(0), "forward", 534))
    .step(Step::advance(120))
    .expect(Expect::world(Condition::new("home", |read| {
        let w = read.resource::<Walk>();
        ConditionValue::new(
            w.quest.stage == Stage::Home && w.quest.playing(),
            format!("{:?} {:?}", w.quest.stage, w.position),
        )
    })))
    .expect(Expect::pin(Pin {
        world: Some(0xe7b5c7af5107f2c2),
        emitted: Some(0x3401c74e340bb5fa),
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
