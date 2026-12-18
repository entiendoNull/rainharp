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
        .expect(check!(
            "the eastern crossing opens onto a flooded patrol",
            |w| {
                w.pack
                    .hunters
                    .iter()
                    .any(|h| h.at.x > 800. && rainharp::realm::waterline(h.at).is_some())
            }
        ))
        .expect(check!("dry city paving", |w| {
            let mut dry = true;
            rainharp::ward::water(&w, |name, _, _| dry &= name != "@rain");
            dry
        }))
        .expect(check!(
            "the meadow beyond the gate is clear of both plains patrols",
            |w| w.pack.hunters.iter().all(|h| h.at.x >= 280.)
        ))
        .expect(check!(
            "two plains hunters in the clearing off the road",
            |w| w
                .pack
                .hunters
                .iter()
                .filter(|h| (280.0..300.0).contains(&h.at.x)
                    && (-45.0..-25.0).contains(&h.at.z)
                    && h.hp == 48)
                .count()
                == 2
        ))
        .expect(check!(
            "the high watercourse leaves the ford open between stone piers",
            |_w| {
                let open = |z| {
                    let p = rainharp::realm::point(305.8, z);
                    (rainharp::realm::land(p, 0.78) - p).length() < 0.05
                };
                open(-3.) && !open(-24.) && !open(18.)
            }
        ))
        .expect(check!("water stays inside the Ash Hollow spring", |_w| {
            let wet = |x| {
                rainharp::realm::waterline(exact_game_core::math::Vec3::new(x, 0., -1.)).is_some()
            };
            !wet(41.) && !wet(171.) && wet(177.) && !wet(183.)
        }))
        .step(key("right", 522))
        .expect(check!("the market stays inside the walks", |w| {
            let mut count = 0;
            rainharp::market::residents(&w, |_, _, p, _| {
                if p.translation.x > 23. && p.translation.x < 54. {
                    count += 1;
                }
            });
            count == 24
        }))
        .expect(check!(
            "the first walker has turned back at the crossing",
            |w| {
                let mut returning = false;
                rainharp::market::residents(&w, |id, _, pose, motion| {
                    if id == rainharp::market::NEIGHBOURS.len() {
                        returning = pose.translation.x < 31. && motion.weight > 0.9;
                    }
                });
                returning
            }
        ))
        .step(Step::advance(30))
        .step(key("use", 2))
        .step(Step::advance(70))
        .expect(check!("a boot in the stirrup", |w| w.rowan.mounted
            && w.rowan.seat > 0
            && w.rowan.seat < 90))
        .step(Step::advance(94))
        .expect(check!("in the saddle", |w| w.seated() == 1. && w.rowan.mounted))
        .expect(check!(
            "charge and sweep keep a visible warning before committing",
            |_w| (26..=32).contains(&rainharp::quest::WINDUP)
                && (18..=22).contains(&rainharp::quest::SWEEP)
        ))
        .expect(check!("the charge lengthens the stride at speed", |w| {
            let mut h = w.pack.hunters[0];
            h.beat = rainharp::quest::Beat::Rush;
            let (_, motion) = rainharp::traveller::performance(&w, &h);
            let (clip, _, rate) = motion.second;
            clip == "ash-charge" && (4.0..5.0).contains(&(rate * 120. / 36.))
        }))
        .expect(check!("mountain hunters have more endurance", |w| w
            .pack
            .hunters[0]
            .hp
            == 48
            && w.pack.hunters[5].hp == 84))
        .expect(pin(0x04058cf9f345f29d, 0x787b3fd59f6e462b))
        .step(key("right", 1810))
        .expect(check!("past the city", |w| w.realm.region == 1 && w.rowan.mounted))
        .expect(check!("the flock has cleared the ford", |w| w.realm.flight > 120))
        .expect(check!("meadow extends to the middle distance", |w| {
            let mut furthest = 0.0_f32;
            rainharp::realm::grass(&w, |_, _, p| {
                furthest = furthest.max((p.translation - w.position).length())
            });
            furthest > 70.
        }))
        .expect(pin(0xb5249c2323a4d88a, 0x1b30f1b7dfc10bb1))
        .step(key("right", 2630))
        .expect(check!("ride into Veyrath", |w| w.position.y > 3.
            && w.realm.region == 2
            && w.rowan.mounted))
        .expect(pin(0x5169e813a1cfae65, 0x52a770051ec866db))
        .step(key("use", 2))
        .step(Step::advance(145))
        .step(key("sunburst", 2))
        .expect(check!("aim on foot", |w| !w.riding()
            && w.quest.selected == 3
            && w.quest.aimed))
        .step(key("cancel", 1))
        .step(key("veil", 1))
        .expect(check!("Veil raises only the shield", |w| w.quest.shield
            > 0
            && w.quest.reuse[0] == 0
            && !w.quest.aimed
            && rainharp::ward::stream(&w).is_none()))
        .step(Step::advance(10))
        .expect(check!("plant the lead boot as the Veil expands", |w| w
            .quest
            .shoving()
            && w.quest.veil_radius() > 1.4
            && w.velocity.dot(w.quest.push) > 0.))
        .step(key("upwell", 1))
        .step(key("primary", 1))
        .step(Step::advance(23))
        .expect(check!("upwell stays within reach", |w| (w.quest.target
            - w.position)
            .length()
            <= 20.01))
        .expect(check!("two spells used", |w| !w.quest.aimed
            && w.quest.reuse[0] > 0
            && w.quest.shield > 0
            && w.quest.reuse[2] == 0))
        .expect(pin(0xe506cbfc582dd143, 0x3a5e53c3c74b8d5d))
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
