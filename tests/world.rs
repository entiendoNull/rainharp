use exact_game_core::{math::Vec3, InputEvent, InputKind, Player, Sim, Tick};
use rainharp::{quest, Args, TheGame, Walk, IDENTITY, SEED};

fn begin() -> Sim {
    Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap()
}
fn read(s: &Sim) -> Walk {
    *s.world().resource::<Walk>()
}
fn key(s: &mut Sim, name: &str, n: u64) {
    for (after, kind) in [
        (1, InputKind::Pressed(name.into())),
        (n + 1, InputKind::Released(name.into())),
    ] {
        s.input(InputEvent {
            at: Tick(s.tick().0 + after),
            player: Player(0),
            kind,
        })
        .unwrap();
    }
    s.step(n + 1);
}
#[test]
fn the_pass_opens_onto_a_plain_and_a_climb() {
    let mut at = Vec3::new(177., 0., -1.);
    for _ in 0..5400 {
        at = quest::walkable(at, at + Vec3::X * 0.1);
    }
    assert!(at.x > 705. && at.y > 42., "{at:?}");
    for _ in 0..735 {
        at = quest::walkable(at, at + Vec3::Z * 0.1);
    }
    assert!(at.z > 67.);
}
#[test]
fn arrival_needs_no_lesson_and_the_target_can_be_cancelled() {
    let mut s = begin();
    key(&mut s, "use", 2);
    key(&mut s, "upwell", 1);
    assert!(read(&s).quest.aimed);
    key(&mut s, "shield", 1);
    assert!(!read(&s).quest.aimed && read(&s).quest.shield == 0);
}
#[test]
fn approaching_rowan_keeps_the_rider_on_foot_until_the_stirrup() {
    let mut s = begin();
    key(&mut s, "right", 522);
    s.step(25);
    key(&mut s, "use", 1);
    s.step(46);
    assert!(read(&s).seated() < 0.8);
    s.step(154);
    assert!(read(&s).seated() > 0.99);
    key(&mut s, "use", 1);
    s.step(120);
    assert!(!read(&s).riding());
}

use rainharp::{
    quest::{Action, Beat, Quest, Stage, MAX_LIFE},
    realm::{point, visible, Realm},
    sound,
};
fn field(x: f32, z: f32) -> Walk {
    Walk {
        position: point(x, z),
        quest: Quest {
            life: MAX_LIFE,
            mana: 100.,
            ..Quest::default()
        },
        ..Walk::default()
    }
}

#[test]
fn the_pass_and_foothills_require_a_real_crossing_in_both_directions() {
    let mut r = Realm::default();
    for (from, to, x, edge) in [
        (0, 1, 197., 193.),
        (1, 2, 438., 434.),
        (2, 1, 430., 434.),
        (1, 0, 189., 193.),
    ] {
        r.update(x, false);
        assert_eq!((r.from, r.region, r.banner), (from, to, 246));
        for n in 1..=310u32 {
            r.update(edge + if n % 2 == 0 { 2.9 } else { -2.9 }, false);
            assert_eq!(r.region, to);
            assert_eq!(r.banner, 246u32.saturating_sub(n));
        }
    }
}

#[test]
fn the_rock_hides_a_traveller_and_the_patrol_uses_its_last_sighting() {
    let mut s = field(251., -8.);
    let post = point(263., -8.);
    assert!(!visible(s.position + Vec3::Y * 1.6, post + Vec3::Y * 1.6));
    s.pack.hunters[0].at = post;
    s.resolve(&mut vec![]);
    let h = s.pack.hunters[0];
    assert!(h.facing != -1.57 && h.alert == 0);
    s.position = point(254., 1.);
    s.resolve(&mut vec![]);
    let seen = s.position;
    assert_eq!(s.pack.hunters[0].seen, seen);
    s.position = point(251., -8.);
    s.resolve(&mut vec![]);
    let h = s.pack.hunters[0];
    assert_eq!(h.seen, seen);
    assert_eq!(h.alert, 149);
    for _ in 0..180 {
        s.position = point(203., -1.);
        s.resolve(&mut vec![]);
        assert!(s
            .pack
            .hunters
            .iter()
            .all(|h| h.alert == 0 && h.at.x >= 214.));
    }
}

#[test]
fn a_single_sunburst_can_hit_two_attackers_and_respects_cover() {
    let mut s = field(250., -8.);
    for (i, (x, z)) in [(254., -6.), (254., -10.), (260., -8.)]
        .into_iter()
        .enumerate()
    {
        s.pack.hunters[i].at = point(x, z);
    }
    s.quest.target = point(255., -8.);
    s.quest.action = Action::Draw;
    s.quest.frame = 18;
    s.quest.spell = 3;
    let mut sounds = vec![];
    s.resolve(&mut sounds);
    assert_eq!(sounds.iter().filter(|n| **n == "break").count(), 1);
    let [a, b, c, ..] = s.pack.hunters;
    assert_eq!((a.hp, b.hp, c.hp), (1, 1, 3));
    assert!(a.alert > 0 && b.alert > 0);
}

#[test]
fn the_veil_holds_a_sweep_and_a_charge_on_opposite_sides() {
    let mut w = field(260., -1.);
    let mut cues = vec![];
    for (i, x) in [258.6, 264.].into_iter().enumerate() {
        let h = &mut w.pack.hunters[i];
        h.at = point(x, -1.);
        h.alert = 120;
        h.beat = if i == 0 { Beat::Sweep } else { Beat::Rush };
        h.facing = if i == 0 { 1.57 } else { -1.57 };
        h.clock = 4;
        h.run = 6.;
    }
    for i in 0..20 {
        w.quest.shield = quest::SHIELD - i;
        w.resolve(&mut cues);
        for (j, h) in w.pack.hunters[..2].iter().enumerate() {
            let d = h.at - w.position;
            assert_eq!(d.x < 0., j == 0);
            assert!(d.length() + 0.01 >= 1.22 + w.quest.veil_radius());
        }
    }
    assert_eq!(w.quest.life, MAX_LIFE);
    assert_eq!(cues.iter().filter(|n| **n == "deflect").count(), 2);
}

#[test]
fn climbing_into_an_ambush_and_retreating_returns_the_local_score() {
    let mut s = field(469., -1.);
    s.realm.region = 2;
    let mountain = sound::music(&s);
    assert!(mountain[3] > 0.2 && mountain[4] == 0.);
    let mut alert = 0;
    for _ in 0..380 {
        s.resolve(&mut vec![]);
        alert = alert.max(s.pack.hunters.iter().filter(|h| h.alert > 0).count());
        s.realm.update(s.position.x, s.quest.fighting());
    }
    assert!(alert >= 2);
    assert!(s.quest.life < MAX_LIFE);
    assert!(sound::music(&s)[4] > 0.32);
    s.position = point(578., 0.);
    for _ in 0..190 {
        s.resolve(&mut vec![]);
        s.realm.update(s.position.x, s.quest.fighting());
    }
    assert_eq!(sound::music(&s), mountain);
    assert_eq!(s.quest.stage, Stage::Explore);
}
#[test]
fn defeat_keeps_felled_patrols_down_and_returns_rowan() {
    let mut s = field(490., 0.);
    s.pack.hunters[0].hp = 0;
    s.quest.life = 0;
    s.resolve(&mut vec![]);
    assert_eq!(s.quest.life, MAX_LIFE);
    assert!(s.position.x < 440. && s.can_mount());
    assert_eq!(s.pack.hunters[0].hp, 0);
    assert!(s.quest.playing());
}

#[test]
fn the_mount_and_step_down_use_the_near_stirrup_on_either_side() {
    use rainharp::{ride::SWING, traveller};
    for side in [-1., 1.] {
        for along in [-2.4, 0., 2.55] {
            let mut s = field(
                40. + along,
                1.62 + side * if along == 0. { 1.33 } else { 0.25 },
            );
            for i in 0..265 {
                let old = traveller::placement(&s).translation;
                assert!(s.ride(i == 0, Vec3::ZERO, false, false));
                assert!((old - traveller::placement(&s).translation).length() < 0.075);
                if s.rowan.approach {
                    let rel = s.position - s.rowan.at;
                    assert!(rel.z * side > 0. && (rel.x.abs() > 1.1 || rel.z.abs() > 0.65));
                }
            }
            assert_eq!(s.rowan.seat, SWING);
            assert_eq!(s.rowan.left, side < 0.);
            let mut lifted = false;
            for i in 0..140 {
                if i < 36 {
                    s.ride(false, Vec3::X, true, false);
                    continue;
                }
                s.ride(i == 36, Vec3::ZERO, false, false);
                if s.rowan.seat < SWING {
                    lifted = true;
                    assert_eq!(s.velocity, Vec3::ZERO);
                }
            }
            for _ in 0..60 {
                s.ride(false, Vec3::ZERO, false, false);
            }
            assert!(lifted && !s.riding());
            assert!(((s.position - s.rowan.at).z - 0.72 * side).abs() < 0.01);
        }
    }
}

#[test]
fn a_rider_can_turn_around_above_the_pass_and_go_home() {
    let mut s = field(40., 0.);
    let mut visits = Vec::new();
    let mut alerts = 0;
    for i in 0..5100 {
        let dir = if i < 190 {
            Vec3::ZERO
        } else if i < 2620 {
            Vec3::X
        } else {
            -Vec3::X
        };
        s.ride(i == 0, dir, true, false);
        s.resolve(&mut vec![]);
        s.realm
            .update(s.position.x, s.pack.focus != rainharp::hunt::NONE);
        if s.realm.banner == 246 {
            visits.push(s.realm.region);
        }
        if s.realm.region == 2 {
            alerts = alerts.max(s.pack.hunters.iter().filter(|h| h.alert > 0).count());
        }
    }
    assert_eq!(visits, [1, 2, 1, 0], "{:?}", s.position);
    assert!(alerts >= 3 && s.position.x < 120.);
    assert_eq!(sound::music(&s), sound::music(&field(0., 0.)));
}

#[test]
fn neither_cut_conjures_a_spell_or_a_spirit() {
    for attack in [Action::Swing, Action::Finish] {
        let mut w = field(257., -1.);
        w.quest.stage = Stage::Fight;
        w.quest.action = attack;
        w.quest.frame = w.quest.contact_frame();
        w.quest.hart = point(259., -1.);
        w.pack.hunters[0].at = w.quest.hart;
        w.pack.hunters[0].hp = 1;
        w.pack.focus = 0;
        assert!(rainharp::ward::stream(&w).is_none());
        let mut cues = vec![];
        w.resolve(&mut cues);
        assert!(cues.contains(&"steel"));
        assert!(!w.pack.hunters[0].alive());
        for _ in 0..105 {
            let fallen = w.pack.hunters[0];
            assert_eq!(
                fallen.visible(w.position),
                fallen.clock < rainharp::hunt::VANISH
            );
            assert_eq!(w.pack.separate(w.position, fallen.at, &w.quest), fallen.at);
            w.resolve(&mut vec![]);
            rainharp::ward::parts(&w, |name, _, _| {
                assert!(!matches!(
                    name,
                    "@hart" | "@neck" | "@fore" | "@hind" | "@brow"
                ))
            });
            rainharp::ward::water(&w, |name, _, _| panic!("melee effect {name}"));
        }
        assert!(!w.pack.hunters[0].visible(w.position));
    }
}

#[test]
fn a_close_hunter_gives_warning_then_chains_another_attack() {
    let mut s = field(257., -1.);
    for h in &mut s.pack.hunters[1..] {
        h.hp = 0;
    }
    let mut strikes = vec![];
    for t in 0..200 {
        s.resolve(&mut vec![]);
        if s.quest.beat == Beat::Sweep && s.quest.clock == 5 {
            strikes.push(t);
        }
    }
    assert!(
        strikes[0] >= 40 && strikes[0] < 61 && strikes[1] - strikes[0] <= 110,
        "{strikes:?}"
    );
}

#[test]
fn idle_rowan_looks_for_grass_but_responds_to_the_first_step() {
    let mut s = begin();
    key(&mut s, "right", 522);
    key(&mut s, "use", 2);
    s.step(157);
    key(&mut s, "right", 3090);
    s.step(74);
    let at = read(&s);
    assert!(at.riding());
    for _ in 0..950 {
        s.step(1);
        let mut bit = 3.;
        read(&s).tack(|name, id, p| {
            if name == "@rein" && id == 1 {
                bit = p.translation.y - at.position.y;
            }
        });
        if bit < 0.7 {
            key(&mut s, "right", 5);
            assert!(read(&s).velocity.length() > 0.5);
            return;
        }
    }
    panic!(
        "Rowan never lowered his head at {:?} with {:?} {:?}",
        at.position,
        read(&s).rowan,
        read(&s).pack.focus
    )
}

#[test]
fn the_view_clears_the_saddle_when_rowan_crosses_behind_the_traveller() {
    let mut s = field(330., -3.);
    s.arm_length = 1.;
    s.rowan.at = point(330., -0.4);
    let above = s.camera().pose.translation.y;
    s.rowan.at = point(336., -0.4);
    assert!(above > s.camera().pose.translation.y + 0.65);
}

#[test]
fn the_wind_tiles_grow_in_without_a_visible_edge_at_gallop() {
    use std::collections::BTreeMap;
    let mut last = BTreeMap::new();
    for tick in 0..440 {
        let s = field(265. + tick as f32 * 0.194, -1.);
        let mut tiles = BTreeMap::new();
        rainharp::realm::grass(&s, |name, key, pose| {
            tiles.insert((name, key), pose.scale.y);
        });
        if tick > 0 {
            for id in tiles.keys().chain(last.keys()) {
                let old = last.get(id).copied().unwrap_or(0.);
                let new = tiles.get(id).copied().unwrap_or(0.);
                assert!((old - new).abs() < 0.025, "{id:?} height {old} to {new}");
            }
        }
        last = tiles;
    }
}
