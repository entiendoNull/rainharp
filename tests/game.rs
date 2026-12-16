use exact_game_core::{Player, Sim};
use exact_game_scenario::{Condition, ConditionValue};
use exact_game_scenario::{Expect, Pin, PlayerStart, Scenario, Start, Step, ViewStart};
use rainharp::Walk;
use rainharp::{Args, TheGame, IDENTITY, SEED};
pub fn drive() -> Scenario {
    let start = Start::new(&Args::default(), SEED, IDENTITY)
        .player(PlayerStart::new(
            Player(0),
            &[
                "forward", "back", "left", "right", "east", "west", "up", "down", "sprint", "walk",
                "portrait", "use", "cast", "dodge", "aim", "steady", "hide", "look", "help",
                "shield", "primary", "veil", "upwell", "sunburst", "renewal", "cancel",
            ],
        ))
        .view(ViewStart::new(0, 960., 540., 1.));
    macro_rules! check {
        ($name:literal, |$w:ident|$test:expr) => {
            Expect::world(Condition::new($name, |read| {
                let $w = read.resource::<Walk>();
                let w = &$w;
                ConditionValue::new(
                    $test,
                    format!(
                        "{:?} region {} seat {} selected {} fight {:?} {:?}",
                        w.position,
                        w.realm.region,
                        w.rowan.seat,
                        w.quest.selected,
                        w.quest.stage,
                        w.quest.reuse
                    ),
                )
            }))
        };
    }
    let pin = |world, emitted| {
        Expect::pin(Pin {
            world: Some(world),
            emitted: Some(emitted),
            state: None,
        })
    };
    let key = |a: &'static str, n| Step::hold(Player(0), a, n);
    Scenario::new("From the terrace to the mountain patrols", start)
        .step(key("right", 522))
        .step(Step::advance(30))
        .step(key("use", 2))
        .step(Step::advance(164))
        .expect(check!("in the saddle", |w| w.seated() == 1. && w.rowan.mounted))
        .expect(pin(0x585a9f584bf20b31, 0xf249f3a8e73dfa0e))
        .step(key("right", 1810))
        .expect(check!("past the city", |w| w.realm.region == 1 && w.rowan.mounted))
        .expect(check!("meadow extends to the middle distance", |w| {
            let mut furthest = 0.0_f32;
            rainharp::realm::grass(&w, |_, _, p| {
                furthest = furthest.max((p.translation - w.position).length())
            });
            furthest > 70.
        }))
        .expect(pin(0x1631a4e8b1a9edb9, 0xf28419a4671cfd7f))
        .step(key("right", 2630))
        .expect(check!("ride into Veyrath", |w| w.position.y > 3.
            && w.realm.region == 2
            && w.rowan.mounted))
        .expect(pin(0x05e6c3c6080c648c, 0x7a42aaa71a8ba208))
        .step(key("use", 2))
        .step(Step::advance(145))
        .step(key("sunburst", 2))
        .expect(check!("aim on foot", |w| !w.riding()
            && w.quest.selected == 3
            && w.quest.aimed))
        .step(key("cancel", 1))
        .step(key("veil", 1))
        .step(key("upwell", 1))
        .step(key("primary", 1))
        .step(Step::advance(23))
        .expect(check!("two spells used", |w| !w.quest.aimed
            && w.quest.reuse[0] > 0
            && w.quest.shield > 0
            && w.quest.reuse[2] == 0))
        .expect(pin(0x934d35bcd3440a5f, 0x5bf60628a136bd9a))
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
