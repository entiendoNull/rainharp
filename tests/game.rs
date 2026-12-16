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
        world: Some(0xe28234d029a20513),
        emitted: Some(0x673369b761b1a063),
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
        world: Some(0x1a26178feda76ddc),
        emitted: Some(0x21d935bd0d2950c9),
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
        world: Some(0x633a375c2610d2ba),
        emitted: Some(0xdc166e8d7dd0527e),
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
        world: Some(0xd8b0d444398c8e0c),
        emitted: Some(0xd428fbd12bbd7cf0),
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
