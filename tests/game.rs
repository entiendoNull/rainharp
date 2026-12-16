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
                "portrait", "use", "cast", "dodge", "aim", "steady", "hide", "look", "help",
                "shield", "primary",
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
        world: Some(0x90b4bd22346290cc),
        emitted: Some(0x32cec19a3df48f21),
        state: None,
    }))
    .step(Step::hold(Player(0), "right", 1936))
    .step(Step::advance(235))
    .step(Step::hold(Player(0), "primary", 2))
    .step(Step::advance(36))
    .step(Step::hold(Player(0), "primary", 2))
    .step(Step::advance(60))
    .expect(Expect::pin(Pin {
        world: Some(0x19263cfca0984ac7),
        emitted: Some(0x2822178f93b5fc2e),
        state: None,
    }))
    .step(Step::advance(87))
    .step(Step::hold(Player(0), "shield", 2))
    .step(Step::advance(73))
    .step(Step::hold(Player(0), "primary", 2))
    .step(Step::advance(36))
    .step(Step::hold(Player(0), "primary", 2))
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
        world: Some(0x10784a1e790d492f),
        emitted: Some(0xb3ad1e6172a3b608),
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
        world: Some(0x4f5169e7fe173f1c),
        emitted: Some(0xed5fe83d1734e571),
        state: None,
    }))
    .step(Step::axis(Player(0), "look", [std::f32::consts::PI, 0.]))
    .step(Step::axis(Player(0), "look", [0., 0.]))
    .step(Step::hold(Player(0), "forward", 2334))
    .step(Step::advance(120))
    .expect(Expect::world(Condition::new("home", |read| {
        let w = read.resource::<Walk>();
        ConditionValue::new(
            w.quest.stage == Stage::Home && w.quest.playing(),
            format!("{:?} {:?}", w.quest.stage, w.position),
        )
    })))
    .expect(Expect::pin(Pin {
        world: Some(0xf4d221d8292fb450),
        emitted: Some(0x94a122c2dacc809c),
        state: None,
    }))
    .step(Step::axis(Player(0), "look", [std::f32::consts::PI, 0.]))
    .step(Step::axis(Player(0), "look", [0., 0.]))
    .step(Step::hold(Player(0), "forward", 446))
    .step(Step::hold(Player(0), "right", 35))
    .step(Step::press(Player(0), "use"))
    .step(Step::advance(50))
    .step(Step::hold(Player(0), "forward", 414))
    .expect(Expect::world(Condition::new(
        "ride through the east gate",
        |read| {
            let w = read.resource::<Walk>();
            ConditionValue::new(
                w.rowan.mounted && w.position.x > 74. && w.gait > 5.,
                format!("{:?} {:?} {}", w.position, w.rowan, w.gait),
            )
        },
    )))
    .expect(Expect::pin(Pin {
        world: Some(0x3d73aa0d6c2738eb),
        emitted: Some(0x71bea1e32ec8521f),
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
