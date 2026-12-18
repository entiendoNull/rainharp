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
fn the_market_crossing_leaves_room_for_people() {
    for delay in [0, 60, 120, 180, 240, 300, 360] {
        let mut s = begin();
        s.step(delay);
        s.input(InputEvent {
            at: Tick(delay + 1),
            player: Player(0),
            kind: InputKind::Pressed("right".into()),
        })
        .unwrap();
        for _ in 0..522 {
            s.step(1);
            let w = read(&s);
            rainharp::market::residents(&w, |id, _, p, _| {
                assert!(
                    (p.translation - w.position).length() >= 0.69,
                    "walker {id} at {}",
                    w.ticks
                );
            });
        }
        assert!(
            read(&s).can_mount(),
            "delay {delay} pos {:?}",
            read(&s).position
        );
    }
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
    assert_eq!((a.hp, b.hp, c.hp), (18, 18, 48));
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
    for _ in 0..460 {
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
    s.realm.update(s.position.x, true);
    s.quest.life = 0;
    s.resolve(&mut vec![]);
    assert_eq!(sound::music(&s)[4], 0.);
    assert_eq!(s.quest.life, MAX_LIFE);
    assert!(s.position.x < 440. && s.can_mount());
    assert_eq!(s.pack.hunters[0].hp, 0);
    assert_eq!(s.quest.stage, Stage::Explore);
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
fn no_cut_conjures_a_spell_or_a_spirit() {
    for attack in [Action::Swing, Action::Finish, Action::Spin] {
        let mut w = field(257., -1.);
        w.quest.stage = Stage::Fight;
        w.quest.action = attack;
        w.quest.frame = w.quest.contact_frame();
        w.heading = std::f32::consts::FRAC_PI_2;
        w.quest.hart = point(259., -1.);
        w.pack.hunters[0].at = w.quest.hart;
        w.pack.hunters[0].hp = 1;
        // Isolate the body from the other hunter approaching the same point.
        w.pack.hunters[1].hp = 0;
        w.pack.focus = 0;
        assert!(rainharp::ward::stream(&w).is_none());
        let mut cues = vec![];
        w.resolve(&mut cues);
        assert!(cues.contains(&if attack == Action::Swing {
            "flesh"
        } else {
            "crush"
        }));
        assert_eq!(w.pack.xp, 25);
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
        assert_eq!(w.pack.xp, 25);
    }
}

#[test]
fn the_patrol_walks_and_the_chase_uses_the_baked_stride() {
    let mut s = field(241., -1.);
    for h in &mut s.pack.hunters[1..] {
        h.hp = 0;
    }
    let h = &mut s.pack.hunters[0];
    h.at = point(260., -1.);
    h.facing = -std::f32::consts::FRAC_PI_2;
    h.alert = 120;
    let start = h.at;
    for _ in 0..26 {
        s.resolve(&mut vec![]);
    }
    let h = s.pack.hunters[0];
    let distance = (h.at - start).length();
    let (_, chase) = rainharp::traveller::performance(&s, &h);
    assert_eq!(h.beat, Beat::Hunt);
    assert_eq!(chase.second.0, "ash-rush");
    assert!(
        (h.phase * 4.9275 - distance).abs() < 0.02,
        "distance {distance}, phase {}",
        h.phase
    );
    assert!((chase.second.2 - 9.6 / 4.9275).abs() < 0.04);
    let mut walker = h;
    walker.beat = Beat::Roam;
    walker.speed = 1.58;
    let (_, patrol) = rainharp::traveller::performance(&s, &walker);
    assert_eq!(patrol.second.0, "walk");
}

#[test]
fn the_ashbound_loads_the_lead_leg_and_launches_on_the_same_foot() {
    let mut s = field(251., -1.);
    for h in &mut s.pack.hunters[1..] {
        h.hp = 0;
    }
    let h = &mut s.pack.hunters[0];
    h.at = point(259., -1.);
    h.alert = 120;
    h.beat = Beat::Paw;
    h.facing = -std::f32::consts::FRAC_PI_2;
    let mut prev = 0.;
    for t in 1..=quest::WINDUP {
        s.resolve(&mut vec![]);
        let h = s.pack.hunters[0];
        let (_, motion) = rainharp::traveller::performance(&s, &h);
        if t < quest::WINDUP {
            assert_eq!(motion.second.0, "ash-launch");
            assert!(motion.second.1 > prev);
            prev = motion.second.1;
        } else {
            assert_eq!(motion.second.0, "ash-charge");
            assert_eq!(motion.second.1, 18.);
        }
    }
    let mut cues = vec![];
    let start = s.pack.hunters[0].at;
    for _ in 0..14 {
        s.resolve(&mut cues);
        let h = s.pack.hunters[0];
        let (_, motion) = rainharp::traveller::performance(&s, &h);
        let distance = (h.at - start).length();
        let phase = (0.5 + distance / 8.1) % 1.;
        assert!((motion.second.1 / 36. - phase).abs() < 0.002);
        assert_eq!(
            cues.iter().filter(|&&c| c == "tread").count(),
            usize::from(distance >= 4.05)
        );
    }
}

#[test]
fn a_charge_commits_to_its_line_and_costs_half_a_life_bar() {
    for sidestep in [false, true] {
        let mut s = field(251., -1.);
        for h in &mut s.pack.hunters[1..] {
            h.hp = 0;
        }
        let h = &mut s.pack.hunters[0];
        h.at = point(259., -1.);
        h.alert = 120;
        h.beat = Beat::Paw;
        h.facing = -std::f32::consts::FRAC_PI_2;
        let mut cues = vec![];
        for t in 0..68 {
            if sidestep && t == 23 {
                s.position = point(251., 2.);
            }
            s.resolve(&mut cues);
            if t == 32 {
                assert_eq!(s.quest.beat, Beat::Rush);
            }
            if t < 43 {
                assert_eq!(s.quest.life, MAX_LIFE);
            }
            if t == 52 && !sidestep {
                assert_eq!(s.quest.life, MAX_LIFE - 3);
            }
        }
        assert_eq!(MAX_LIFE - s.quest.life, if sidestep { 0 } else { 3 });
        assert_eq!(
            cues.iter().filter(|&&c| c == "crush").count(),
            (!sidestep) as usize
        );
    }
}

#[test]
fn a_close_hunter_gives_warning_then_chains_another_attack() {
    let mut s = field(rainharp::hunt::POSTS[0].0 - 2., -1.);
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
        (24..=31).contains(&strikes[0]) && (52..=67).contains(&(strikes[1] - strikes[0])),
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

#[test]
fn blast_edges_cannot_extend_the_reach_of_either_spell() {
    for (spell, limit) in [(1, 20.), (3, 15.)] {
        let mut w = field(257., -1.);
        w.quest.action = Action::Draw;
        w.quest.spell = spell;
        w.quest.frame = 18;
        w.quest.target = point(257. + limit - 0.1, -1.);
        w.pack.hunters[0].at = w.quest.target;
        w.pack.hunters[1].at = point(257. + limit + 0.2, -1.);
        w.resolve(&mut vec![]);
        assert!(w.pack.hunters[0].hp < 48);
        assert_eq!(w.pack.hunters[1].hp, 48);
    }
}
#[test]
fn battle_drums_bridge_a_short_break_in_sight() {
    let mut r = rainharp::realm::Realm::default();
    for _ in 0..90 {
        r.update(300., true);
    }
    for quiet in [299, 300] {
        for _ in 0..quiet {
            r.update(300., false);
            assert_eq!(r.tension, 1.);
        }
        if quiet == 299 {
            r.update(300., true);
        }
    }
    r.update(300., false);
    assert!((0.9..1.).contains(&r.tension));
    for _ in 0..140 {
        r.update(300., false);
    }
    assert_eq!(r.tension, 0.);
}

#[test]
fn the_sweep_can_be_sidestepped_and_a_veil_has_its_own_contact() {
    for (offset, dodge, shield, impact) in [
        (0., false, 0, Some("crush")),
        (1.74, false, 0, None),
        (0., true, 0, None),
        (0., false, 37, Some("block")),
    ] {
        let mut s = field(257., -1. + offset);
        s.quest.shield = shield;
        if dodge {
            s.quest.action = Action::Step;
        }
        for h in &mut s.pack.hunters[1..] {
            h.hp = 0;
        }
        let h = &mut s.pack.hunters[0];
        h.at = point(259., -1.);
        h.alert = 128;
        h.beat = Beat::Sweep;
        h.facing = -std::f32::consts::FRAC_PI_2;
        let mut sounds = vec![];
        for i in 1..=16 {
            s.resolve(&mut sounds);
            if i < 4 {
                assert!(sounds.is_empty());
            }
        }
        let contacts: Vec<_> = sounds
            .iter()
            .copied()
            .filter(|n| matches!(*n, "crush" | "block"))
            .collect();
        assert_eq!(contacts, impact.into_iter().collect::<Vec<_>>());
        assert_eq!(
            MAX_LIFE - s.quest.life,
            if impact == Some("crush") { 2 } else { 0 }
        );
    }
}
#[test]
fn moving_back_during_the_windup_does_not_lengthen_the_bolt() {
    let mut s = field(245., -1.);
    s.quest.action = Action::Draw;
    s.quest.spell = 1;
    s.quest.target = point(266., -1.);
    for frame in 15..=26 {
        s.quest.frame = frame;
        let (_, b, _) = rainharp::ward::stream(&s).unwrap();
        assert!((b - s.position).length() <= 20.01);
    }
}
#[test]
fn grass_and_dirt_are_quieter_than_the_paved_city() {
    let mut s = field(244., 0.);
    let mut steps = Vec::new();
    for p in [
        point(21., 0.),
        point(99., 0.),
        point(245., 21.),
        point(300., -2.),
    ] {
        steps.push(s.footstep(p, false, 1.));
    }
    assert_eq!(
        steps
            .iter()
            .map(|(name, _, _)| name.as_str())
            .collect::<Vec<_>>(),
        ["bootstone", "bootdirt", "bootgrass", "bootwater"]
    );
    assert!(steps[2].1 < steps[1].1 && steps[1].1 < steps[0].1);
}

#[test]
fn the_sword_rewards_an_opening_and_the_mountains_take_more_hits() {
    for (id, beat, expected) in [
        (0, Beat::Hunt, 36),
        (0, Beat::Open, 24),
        (5, Beat::Hunt, 72),
    ] {
        let mut s = field(257., -1.);
        let h = &mut s.pack.hunters[id];
        h.at = point(259., -1.);
        h.beat = beat;
        s.quest.action = Action::Swing;
        s.quest.frame = s.quest.contact_frame();
        s.heading = std::f32::consts::FRAC_PI_2;
        s.quest.target = h.at;
        s.resolve(&mut vec![]);
        assert_eq!(s.pack.hunters[id].hp, expected);
    }
}
#[test]
fn a_rider_and_walker_hear_the_same_ground_on_both_sides_of_the_snow_line() {
    let mut w = field(612., -1.);
    let mut found = [false; 2];
    for x in 600..744 {
        let p = point(x as f32, -1.);
        if p.y > 50. {
            let hoof = w.footstep(p, true, 1.).0;
            let boot = w.footstep(p + Vec3::Y * 0.1, false, 1.).0;
            found[0] |= hoof == "hoofgrass" && boot == "bootgrass";
            found[1] |= hoof == "hoofice" && boot == "bootice";
        }
    }
    assert_eq!(found, [true, true]);
}

#[test]
fn the_cast_light_gathers_to_the_hand_and_extinguishes_on_a_dodge() {
    let mut s = begin();
    key(&mut s, "upwell", 1);
    assert!(rainharp::ward::charge(&read(&s)).is_none());
    key(&mut s, "primary", 1);
    s.step(6);
    let at = read(&s);
    let light = rainharp::ward::charge(&at).unwrap();
    assert_eq!(light.tip, rainharp::ward::stream(&at).unwrap().0);
    assert!(light.bloom > 0.95 && light.gather < 0.1);
    key(&mut s, "dodge", 1);
    s.step(1);
    let tail = rainharp::ward::charge(&read(&s)).unwrap();
    assert!(tail.bloom > 0. && tail.bloom < light.bloom);
    s.step(6);
    assert!(rainharp::ward::charge(&read(&s)).is_none());
    s.step(23);
    assert_eq!(read(&s).quest.resonance, 0);
}

#[test]
fn the_oak_above_the_ford_keeps_the_same_crown_across_the_meadow() {
    let mut trunk = None;
    for x in [295., 260., 230., 197.] {
        let w = field(x, -1.);
        let mut found = false;
        rainharp::realm::grove(&w, |name, id, p| {
            if name.contains("oak") && p.translation.x == 297. && p.translation.z == -11. {
                let tree = (name, id, p);
                assert_eq!(*trunk.get_or_insert(tree), tree);
                found = true;
            }
        });
        assert!(found);
    }
}

#[test]
fn the_air_cue_and_contact_survive_toggling_the_camera_mid_turn() {
    let input = Default::default();
    for (action, cue, lead) in [(Action::Spin, "whirl", 8), (Action::Finish, "cleave", 6)] {
        for toggle in 0..=61 {
            let mut s = field(257., -1.);
            s.quest.action = action;
            let mut sound = None;
            let mut hit = None;
            for t in 1..=70 {
                s.quest.steady = t >= toggle;
                let mut cues = vec![];
                s.intents(&input, Vec3::ZERO, "", &mut cues);
                let q = s.quest;
                if q.action != action {
                    break;
                }
                if cues.contains(&cue) {
                    assert!(sound.replace(t).is_none());
                }
                if q.frame == q.contact_frame() {
                    assert_eq!(q.quarter, 0);
                    assert!(hit.replace(t).is_none());
                }
                if toggle == 0 && q.frame < q.contact_frame() - 9 {
                    assert_eq!(q.frame, t);
                }
            }
            assert_eq!(hit.unwrap() - sound.unwrap(), lead);
        }
    }
}

#[test]
fn the_blade_crosses_the_target_and_keeps_moving_after_contact() {
    let mut s = field(257., -1.);
    s.heading = std::f32::consts::PI;
    for backhand in [false, true] {
        s.quest.action = Action::Swing;
        s.quest.backhand = backhand;
        let hit = s.quest.contact_frame();
        let x = |frame| (rainharp::ward::tip_at(&s, frame) - s.position).x;
        let dir = if backhand { -1. } else { 1. };
        assert!(dir * x(hit - 4) < -1.45 && dir * x(hit + 4) > 1.45);
        assert!(x(hit).abs() < 0.1);
    }
    for action in [Action::Spin, Action::Finish] {
        s.quest.action = action;
        let hit = s.quest.contact_frame();
        let tip = |f| rainharp::ward::tip_at(&s, f) - s.position;
        assert!(tip(hit).z > 1.9 && tip(hit).x.abs() < 0.18);
        assert!(tip(hit + 6).y < tip(hit).y - 0.60);
        if action == Action::Spin {
            // Load behind the shoulder, cross at chest height, then land low.
            assert!(tip(hit - 8).z < -0.9 && tip(hit - 8).y > 2.7);
            assert!((1.6..1.7).contains(&tip(hit).y));
            for f in 0..hit {
                assert!(tip(f).x < 0., "blade already crossed at key {f}");
            }
            assert!(tip(hit - 2).x < -1.2 && tip(hit + 3).x > 1.6);
            assert!((0.08..0.17).contains(&tip(57).y));
        } else {
            assert!(tip(hit - 4).y > 2.8);
        }
    }
}

#[test]
fn an_unreachable_patrol_cannot_steal_an_in_range_lock() {
    let mut s = field(257., -1.);
    s.arm_length = 1.;
    s.yaw = std::f32::consts::FRAC_PI_2;
    s.pitch = 0.032;
    s.pack.hunters[0].at = point(280., -0.2);
    let near = point(270., -1.6);
    s.pack.hunters[1].at = near;
    assert_eq!(s.aim_for(3), (near, true, false));
}

#[test]
fn the_stirrup_never_requires_turning_away_from_the_barrel() {
    for sign in [-1., 1.] {
        let mut s = field(39.9, 1.62 + sign * 0.72);
        s.heading = if sign > 0. { 0. } else { std::f32::consts::PI };
        let incoming = s.heading;
        for i in 0..15 {
            assert!(s.ride(i == 0, Vec3::ZERO, false, false));
            if s.riding() {
                break;
            }
            assert!(
                (s.heading - incoming).abs() < 0.45,
                "turned away on step {i}"
            );
        }
        assert!(s.riding());
    }
}

#[test]
fn an_alert_renews_the_draw_through_the_entire_music_tail() {
    let mut s = field(235., 0.);
    s.quest.equip = quest::EQUIPPED;
    for tick in 0..960 {
        s.realm
            .update(s.position.x, tick == 0 || tick == 378 || tick == 510);
        assert_eq!(s.keep_drawn(), rainharp::sound::music(&s)[4] > 0.);
        if tick < 930 {
            assert!(s.keep_drawn());
        } else if tick > 930 {
            assert!(!s.keep_drawn());
        }
    }
    assert!(!s.keep_drawn());
    s.quest.equip = 29;
    s.realm.update(s.position.x, true);
    assert!(s.keep_drawn());
    s.quest.equip = 0;
    s.rowan.mounted = true;
    assert!(!s.keep_drawn());
}

#[test]
fn the_fire_front_bends_stalks_outward_without_moving_roots() {
    let mut s = field(243., -4.);
    let clumps = |s: &Walk| {
        let mut v = Vec::new();
        rainharp::realm::grass(s, |name, id, pose| {
            if name == "@tuft" {
                v.push((id, pose));
            }
        });
        v
    };
    let initial = clumps(&s);
    assert!(initial.len() > 25);
    s.quest.spring = s.position;
    s.quest.spell = 3;
    s.quest.resonance = 53;
    let mut bent = 0;
    for ((id, a), (j, b)) in initial.iter().zip(clumps(&s)) {
        assert_eq!((*id, a.translation), (j, b.translation));
        let delta = b.rotation.rotate(Vec3::Y) - a.rotation.rotate(Vec3::Y);
        if delta.dot(b.translation - s.position) > 0.42 {
            bent += 1;
        }
    }
    assert!(bent > 4);
    s.quest.resonance = 0;
    assert_eq!(initial, clumps(&s));
}

#[test]
fn the_herons_push_off_once_and_follow_continuous_paths() {
    let mut s = field(168., -1.);
    let birds = |s: &Walk| {
        let mut points = vec![];
        rainharp::ward::parts(s, |name, _, p| {
            if name == "@heron" {
                points.push(p.translation)
            }
        });
        points
    };
    let mut cues = vec![];
    let motion = Vec3::X * 11.6;
    for velocity in [Vec3::ZERO, -motion, Vec3::Z * 11.6] {
        s.realm.flush_herons(s.position, velocity, &mut cues);
        assert_eq!(s.realm.flight, 0);
    }
    s.realm.flush_herons(s.position, motion, &mut cues);
    assert_eq!(s.realm.flight, 1);
    let mut last = birds(&s);
    assert_eq!(last.len(), 3);
    for f in 1..160 {
        s.realm.flight = f;
        let next = birds(&s);
        for (a, b) in last.iter().zip(&next) {
            assert!((*a - *b).length() < 0.22, "flight discontinuity at {f}");
        }
        last = next;
    }
    assert!(last.iter().all(|p| p.y > 4.));
}

#[test]
fn the_east_road_reaches_the_crater_on_foot() {
    let mut at = rainharp::realm::point(715., -1.);
    let mut region = rainharp::realm::Realm {
        region: 2,
        ..Default::default()
    };
    let mut wet = 0;
    for _ in 0..1650 {
        let next = quest::walkable(at, at + Vec3::X * 0.1);
        assert!((next.y - at.y).abs() < 0.14, "cliff at {at:?}");
        at = next;
        region.update(at.x, false);
        wet += usize::from(rainharp::realm::waterline(at).is_some());
    }
    assert!(
        at.x > 878. && wet > 180 && region.region == 3,
        "{at:?} wet {wet}"
    );
}

#[test]
fn the_hall_bridge_and_lookout_stay_above_the_lake() {
    for (x, z) in [(864., -44.), (903., -44.), (866., 38.), (912., 0.)] {
        let p = rainharp::realm::point(x, z);
        assert!(
            p.y > 50.5 && rainharp::realm::waterline(p).is_none(),
            "{p:?}"
        );
    }
}

#[test]
fn the_watch_and_the_steps_answer_the_courtyard_alarm() {
    let mut s = field(878., 0.);
    let mut cues = vec![];
    for _ in 0..80 {
        s.resolve(&mut cues);
    }
    assert!(
        s.pack
            .hunters
            .iter()
            .filter(|h| h.alert > 0 && h.at.x > 860.)
            .count()
            >= 2
    );
    assert_eq!(cues.iter().filter(|&&cue| cue == "downbeat").count(), 1);
    assert!(s.realm.rings.iter().any(|r| r[0] > 860.));
}

#[test]
fn guards_cut_at_close_and_full_reach_and_recoil_on_a_block() {
    for (id, reach) in [(14, 2.26), (15, 1.94), (16, 2.38)] {
        for reverse in [false, true] {
            for (gap, shield, step, health) in [
                (1.22, 0, false, 4),
                (reach, 0, false, 4),
                (reach, 60, false, 6),
                (reach, 0, true, 6),
                (reach + 0.58, 0, false, 6),
            ] {
                let mut s = field(840., -1.);
                for h in &mut s.pack.hunters {
                    h.hp = 0;
                }
                let h = &mut s.pack.hunters[id];
                h.hp = 54;
                h.alert = 60;
                h.at = point(840. + gap, -1.);
                h.facing = -std::f32::consts::FRAC_PI_2;
                h.beat = Beat::Sweep;
                h.reverse = reverse;
                s.quest.shield = shield;
                if step {
                    s.quest.action = Action::Step;
                }
                let mut cues = vec![];
                for tick in 1..=14 {
                    s.resolve(&mut cues);
                    let h = &s.pack.hunters[id];
                    if h.beat == Beat::Break && h.clock == 0 {
                        let (_, pose) = rainharp::traveller::enemy(&s, h, id);
                        assert!(h.recover);
                        assert!((23.0..=32.0).contains(&pose.first.1));
                        assert_eq!(pose.first.2, 0.);
                        assert_eq!(pose.weight, 0.);
                    }
                    if tick < 7 && shield == 0 {
                        assert_eq!(s.quest.life, 6);
                    }
                }
                assert_eq!(s.quest.life, health, "id={id}, rise={reverse}, gap={gap}");
                assert_eq!(
                    cues.iter().filter(|&&c| c == "armor").count(),
                    usize::from(health < 6)
                );
                if shield > 0 {
                    assert!(s.quest.parry > 0);
                }
            }
        }
    }
}

#[test]
fn basin_footsteps_follow_the_path_and_structures() {
    let mut s = field(766., -1.);
    for (x, z, material) in [
        (766., -1., "dirt"),
        (794., 1., "dirt"),
        (806., 7., "grass"),
        (873., 18., "grass"),
        (866., 38., "stone"),
        (904., -44., "stone"),
        (901., 0., "stone"),
        (865., -44., "wood"),
        (876., 0., "water"),
    ] {
        for hoof in [false, true] {
            let at = point(x, z);
            let leg = if hoof { "hoof" } else { "boot" };
            let expected = if material == "water" {
                format!("ford{leg}")
            } else {
                format!("{leg}{material}")
            };
            let (sound, _, _) = s.footstep(at, hoof, 1.);
            assert_eq!(sound, expected, "at {at:?}");
        }
    }
}

#[test]
fn both_guard_cuts_carry_the_hand_across_the_target() {
    for data in [
        include_bytes!("../assets/fen0.bin"),
        include_bytes!("../assets/fen1.bin"),
        include_bytes!("../assets/fen2.bin"),
    ] {
        for first in [0, 57] {
            let x = |frame: usize, end: usize| {
                let i = ((first + frame) * 2 + end) * 12;
                f32::from_le_bytes(data[i..i + 4].try_into().unwrap())
            };
            assert!(
                x(23, 1) < -0.60 && x(31, 1) > 0.60,
                "the edge should cross the body"
            );
            assert!(x(31, 0) - x(23, 0) > 0.31, "the hand has to drive the cut");
        }
    }
}
