use exact_game_core::{InputEvent, InputKind, Player, Sim, Tick};
use rainharp::{Args, TheGame, Walk, IDENTITY, SEED};
fn state(s: &Sim) -> Walk {
    *s.world().resource::<Walk>()
}
fn begin() -> Sim {
    Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap()
}
fn hold(s: &mut Sim, key: &str, n: u64) {
    for (at, kind) in [
        (1, InputKind::Pressed(key.into())),
        (n + 1, InputKind::Released(key.into())),
    ] {
        s.input(InputEvent {
            at: Tick(s.tick().0 + at),
            player: Player(0),
            kind,
        })
        .unwrap();
    }
    s.step(n + 1);
}
#[test]
fn turning_back_at_the_gate_keeps_the_traveller_in_view() {
    use exact_game_core::math::Vec3;
    let mut walk = Walk {
        position: Vec3::new(183.19, 0., -0.94),
        arm_length: 1.,
        ..Walk::default()
    };
    for step in 0..=90 {
        walk.yaw = std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * step as f32 / 90.;
        let eye = walk.camera().pose;
        let head = eye
            .rotation
            .inverse()
            .rotate(walk.position + Vec3::Y * 1.665 - eye.translation);
        assert!(
            head.z < 0. && head.y.abs() < -0.48 * head.z && head.x.abs() < -0.78 * head.z,
            "head at {head:?} on step {step}"
        );
    }
}

#[test]
fn the_mouse_pitch_is_reversed_and_the_arrow_keys_are_unchanged() {
    let mut s = begin();
    s.input(InputEvent {
        at: Tick(0),
        player: Player(0),
        kind: InputKind::Axis("look".into(), [0., 0.12]),
    })
    .unwrap();
    s.step(1);
    assert!(state(&s).pitch > 0.11);
    hold(&mut s, "up", 2);
    assert!(state(&s).pitch > 0.15);
}
#[test]
fn hiding_prompts_keeps_the_split_hud_through_the_ride() {
    use exact_game_2d::{HudSprite, Region};
    use exact_game_core::{Settings, Size, View, ViewId};
    let mut view = View::new(
        ViewId(0),
        Size {
            width: 1920.,
            height: 1080.,
        },
        1.,
    )
    .lit();
    let mut check = |sim: &Sim, prompts| {
        sim.view(&mut view, &Settings::default());
        let visible = |u: u32, v: u32| {
            view.looks().instances::<HudSprite>().any(|(_, sprite)| {
                matches!(sprite.region, Region::Rect { x, y, .. } if x == 1024 + u && y == v)
                    && sprite.tint[3] > 0
            })
        };
        assert!(visible(0, 224), "XP at {:?}", sim.tick());
        assert!(visible(0, 0) && visible(384, 0), "life and mana");
        for i in 0..4 {
            assert!(
                visible(88 * i, 336) && visible(527 + 59 * i, 230),
                "spell and key {i}"
            );
        }
        assert_eq!(visible(360, 231), prompts);
        if (171..220).contains(&state(sim).realm.banner) {
            assert_eq!(visible(0, 464), prompts, "departure banner");
        }
    };
    let mut sim = begin();
    check(&sim, true);
    hold(&mut sim, "right", 522);
    sim.step(30);
    assert!(state(&sim).can_mount());
    hold(&mut sim, "hide", 1);
    check(&sim, false);
    hold(&mut sim, "use", 2);
    sim.step(70);
    assert!(state(&sim).riding());
    check(&sim, false);
    sim.step(94);
    hold(&mut sim, "right", 1665);
    assert!(
        (171..220).contains(&state(&sim).realm.banner),
        "{:?}",
        state(&sim).realm.banner
    );
    assert_eq!(state(&sim).seated(), 1.);
    check(&sim, false);
    hold(&mut sim, "hide", 1);
    check(&sim, true);
    hold(&mut sim, "use", 2);
    sim.step(150);
    assert!(!state(&sim).riding());
    check(&sim, true);
}

#[test]
fn the_portrait_lens_widens_beside_rowan() {
    let mut sim = begin();
    hold(&mut sim, "right", 522);
    hold(&mut sim, "back", 11);
    sim.step(628);
    hold(&mut sim, "portrait", 34);
    let s = state(&sim);
    assert_eq!(rainharp::traveller::motion(&s).1, "stroke-left");
    let eye = s.camera().pose.translation;
    let distance = (eye - s.position).length();
    assert!(
        s.portrait > 0.9 && s.field_of_view() >= 0.78 && distance > 1.9,
        "{eye:?}"
    );
}

#[test]
fn resting_beside_rowan_gives_one_stroke_and_movement_interrupts_it() {
    let mut sim = begin();
    hold(&mut sim, "right", 522);
    hold(&mut sim, "back", 11);
    sim.step(36);
    let at = state(&sim).position;
    let touching = |s: &Sim| rainharp::traveller::motion(&state(s)).1 == "stroke-left";
    sim.step(420);
    assert!((state(&sim).position - at).length() < 0.005);
    for _ in 0..360 {
        if touching(&sim) {
            break;
        }
        sim.step(1);
    }
    assert!(
        touching(&sim),
        "no greeting from {at:?} at {:?}",
        state(&sim).position
    );
    sim.step(71);
    assert!(touching(&sim) && state(&sim).horse_motion().weight > 0.1);
    let foot = state(&sim).position;
    hold(&mut sim, "forward", 8);
    assert!(!touching(&sim) && (state(&sim).position - foot).length() > 0.2);
    sim.step(900);
    assert!(!touching(&sim));
}

#[test]
fn the_market_is_peaceful_and_has_room_to_explore_both_sides() {
    let mut s = begin();
    hold(&mut s, "right", 586);
    let at = state(&s);
    assert_eq!(at.quest.stage, rainharp::quest::Stage::Explore);
    assert!(at.position.x > 43.);
    hold(&mut s, "forward", 133);
    assert!(state(&s).position.z < -9.);
    hold(&mut s, "back", 269);
    assert!(state(&s).position.z > 7.);
}

fn replay(input: &str, duration: u64, check: impl FnMut(u64, Walk)) {
    replay_from(Args::default(), input, duration, check);
}
fn replay_from(args: Args, input: &str, duration: u64, mut check: impl FnMut(u64, Walk)) {
    use exact_game_native::{held, Command, Options, Start};

    let options = Options::<TheGame> {
        title: "Patrol",
        start: Start::new(IDENTITY, args).seed(SEED),
        bindings: Some(rainharp::bindings()),
        size: [960., 540.],
    };
    let (mut game, _) = held::run(
        &options,
        &Command {
            held: true,
            ..Default::default()
        },
    )
    .unwrap();
    let mut keys = held::script(input).unwrap().into_iter().peekable();
    let mut before = None;
    for t in 0..duration {
        while let Some((_, line)) = keys.next_if(|(at, _)| *at == t) {
            let held::Line::Event(event) = line else {
                unreachable!()
            };
            game.apply(event).unwrap();
            game.follow().unwrap();
        }
        game.session.advance(1).unwrap();
        let s = state(game.sim());

        if let Some(p) = before {
            let d: exact_game_core::math::Vec3 = s.position - p;
            assert!(d.length() < 0.3, "jump on tick {t}");
        }
        before = Some(s.position);
        check(t, s);
    }
}

#[test]
fn one_raises_only_the_veil_even_during_an_upwell_cast() {
    for prior in [
        "",
        "2 key Digit3 down\n3 key Digit3 up\n",
        "2 key Digit3 down\n3 key Digit3 up\n5 button MouseLeft down\n7 button MouseLeft up\n",
        "2 key Digit3 down\n3 key Digit3 up\n12 button MouseLeft down\n12 key KeyF down\n",
    ] {
        let input = format!("0 lock granted\n{prior}12 key Digit1 down\n14 key Digit1 up\n");
        replay(&input, 64, |t, s| {
            let q = s.quest;
            if t == 10 && prior.contains("5 button") {
                assert!(rainharp::ward::stream(&s).is_some());
            }
            if t > 12 {
                assert!(q.shield > 0 && q.reuse[1] > 0 && !q.aimed && q.selected == 0);
                assert!(rainharp::ward::stream(&s).is_none() && q.resonance == 0);
                assert_eq!(q.reuse[0] > 0, prior.contains("5 button"));
            }
        });
    }
}

// Both native replays have a clear approach and no camera override.
fn check_finisher(s: &Walk, until_hit: i64) {
    let q = s.quest;
    let remaining = q.contact_frame() as f32 - q.pose_frame();
    if (-8..=46).contains(&until_hit) {
        use exact_game_core::math::Vec3;
        assert!(q.finishing());
        let camera = s.camera().pose;
        let check = |point| {
            let at = camera.rotation.inverse().rotate(point - camera.translation);
            let half_height = -(s.field_of_view() * 0.5).tan() * at.z;
            // Keep the arc and both figures inside even the narrower 16:10 frame.
            assert!(
                at.y.abs() < half_height && at.x.abs() < 1.6 * half_height,
                "{:?} at {} ticks to contact: {at:?}",
                q.action,
                until_hit
            );
        };
        let tip = rainharp::ward::tip_at(s, q.frame);
        check(
            tip + (rainharp::ward::tip_at(s, q.frame + 1) - tip)
                * (q.pose_frame() - q.frame as f32),
        );
        check(s.position + Vec3::Y * 1.35);
        check(q.hart + Vec3::Y * 2.35);
    }
    match until_hit {
        35..=55 if q.action == rainharp::quest::Action::Spin => {
            // Set the rear foot and load the sword at normal speed.
            assert_eq!(q.pose_frame(), (55 - until_hit) as f32);
        }
        9..=33 if q.action == rainharp::quest::Action::Spin => {
            // The sword winds back during the slowed leap.
            assert_eq!(q.pose_frame(), 21. + (33 - until_hit) as f32 * 0.25);
        }
        1..=4 if q.action == rainharp::quest::Action::Spin => {
            assert_eq!(remaining, 1.5 * until_hit as f32);
        }
        27 | 26 => {
            assert!(q.finishing() && !q.landed);
            assert_eq!(remaining, if until_hit == 27 { 18.5 } else { 18.25 });
        }
        1..=3 => assert_eq!(remaining, 2. * until_hit as f32),
        0 => assert!(q.landed && remaining == 0. && q.freeze == 0),
        -1 => assert!(remaining <= -1. && s.pack.hunters[1].clock > 0),
        _ => {}
    }
    if until_hit == 12 {
        assert!(s.field_of_view() < 0.70, "lens {}", s.field_of_view());
    }
}

#[test]
fn the_showcase_reaches_the_finisher_and_returns_to_rowan() {
    use rainharp::{quest::Action, traveller::motion};
    let mut strokes = 0;
    replay(include_str!("showcase.input"), 4100, |t, s| {
        if t >= 1600 {
            assert!(s.quest.hidden && s.quest.life > 0 && s.quest.retry == 0);
        }
        let (_, clip, _, frame) = motion(&s);
        if clip == "stroke-right" && frame == 1. {
            strokes += 1;
        }
        match t {
            1445 => assert_eq!(s.realm.flight, 0),
            1475 => assert!(
                s.riding() && (18..=27).contains(&s.realm.flight),
                "the lead heron should already be off the water at the old trigger"
            ),
            1660 => assert!(s.riding() && s.realm.flight > 0),
            2040 => assert!(s.rowan.seat > 0 && !s.rowan.mounted),
            2235 => assert!(s.quest.parry > 0),
            2462 => assert!(s.quest.action == Action::Spin && s.pack.xp == 50),
            3840 => {
                let horse = s.horse_motion();
                assert_eq!(horse.second.0, "courser-graze");
                assert!(horse.weight > 0.99);
                assert!(clip == "hero-gait" && s.quest.equip == 0 && s.portrait == 0.);
                let camera = s.camera().pose;
                let depth = -camera
                    .rotation
                    .inverse()
                    .rotate(s.position - camera.translation)
                    .z;
                let height = 2. * depth * (s.field_of_view() * 0.5).tan();
                assert!(
                    height > 2.9,
                    "include the meadow around the pair, height {height}"
                );
            }
            3990 => assert!(clip == "hero-gait" && s.gait < 0.03),
            _ => {}
        }
    });
    assert_eq!(strokes, 0);
}

#[test]
fn the_native_keys_and_mouse_play_the_entire_encounter() {
    use rainharp::{
        quest::{Action, Stage},
        sound,
    };
    let mut orbit = 0.0f32;
    let mut hits = 0;
    replay(include_str!("quest.input"), 2940, |t, s| {
        check_finisher(&s, 2459 - t as i64);
        let q = s.quest;
        let h = s.pack.hunters;
        if q.cutting() && q.frame == q.contact_frame() && q.freeze == 0 && q.quarter == 0 {
            hits += 1;
        }
        orbit = orbit.max(q.orbit);
        match t {
            60 => assert_eq!(q.stage, Stage::Explore),
            635 => assert!(s.rowan.mounted && s.seated() < 0.75),
            960 => assert!(s.rowan.mounted && s.seated() == 1.),
            2040 => assert!(s.rowan.seat > 0 && !s.rowan.mounted),
            2095 => assert_eq!(q.life, rainharp::quest::MAX_LIFE, "strike during dismount"),
            2132 => assert!(!s.riding() && q.fighting() && q.aimed && q.selected == 1),
            2150 => assert!(!q.aimed && q.shield == 0 && q.mana == 100.),
            2170 => assert!(q.aimed && q.selected == 3 && h[0].alert > 0 && h[1].alert > 0),
            2198 => assert!(q.spell == 3 && q.action == Action::Draw && q.reuse[2] > 0 && !q.aimed),
            2240 => assert!(
                q.shield > 0
                    && h[0].hp == 18
                    && h[1].hp == 48
                    && (s.rowan.at - s.position).length() > 6.
            ),
            2310 => assert!(q.spell == 1 && q.action == Action::Draw && q.reuse[0] > 0),
            2380 => {
                assert!(q.fighting() && sound::music(&s)[4] > 0.3 && !h[0].alive() && h[1].alive())
            }
            2420 => {
                assert_eq!(q.action, Action::Finish);
                assert_eq!(h[1].hp, 6);
                assert_eq!(s.pack.xp, 25);
            }
            2459 => {
                assert_eq!(q.action, Action::Finish);
                assert_eq!(q.frame, q.contact_frame());
                assert_eq!(s.pack.xp, 50);
                assert!(s
                    .pack
                    .notices
                    .iter()
                    .any(|n| n.xp == 25 && n.amount == 6 && n.age == 0));
            }
            2559 => assert!(q.heal > 0 && q.reuse[3] > 0 && !h[0].alive() && !h[1].alive()),
            2750 => assert_eq!(sound::music(&s), [0., 0., 0., 0., 0.34]),
            2939 => assert!(
                q.stage == Stage::Explore
                    && sound::music(&s)[2] > 0.23
                    && sound::music(&s)[4] == 0.
            ),
            _ => {}
        }
    });
    assert!(orbit > 0.4 && hits == 2, "orbit {orbit} hits {hits}");
}

#[test]
fn the_patrol_can_be_beaten_with_only_the_sword() {
    use rainharp::quest::{Action, Stage};
    let mut swings = 0;
    let mut spins = 0;
    let mut returns = 0;
    replay(include_str!("steel.input"), 3000, |t, s| {
        check_finisher(&s, 2462 - t as i64);
        let q = s.quest;
        assert!(q.action != Action::Draw && q.resonance == 0 && q.shield == 0);
        assert!(rainharp::ward::stream(&s).is_none());
        assert!(rainharp::ward::charge(&s).is_none());
        if q.cutting() && q.frame == q.contact_frame() && q.freeze == 0 && q.quarter == 0 {
            if q.action == Action::Spin {
                spins += 1;
            } else {
                assert_eq!(q.action, Action::Swing);
                returns += q.backhand as u32;
                swings += 1;
            }
        }
        let h = &s.pack.hunters;
        if t == 2290 {
            assert_eq!(h[1].hp, 24, "both attackers crossed the blade twice");
            assert_eq!(q.action, Action::Swing);
            assert!(q.fighting() && !h[0].alive() && h[1].alive());
            assert!(h[0].visible(s.position));
        }
        if t == 2369 {
            assert_eq!(h[1].beat, rainharp::quest::Beat::Sweep);
            assert!(q.action == Action::Step && q.life == 2);
        }
        if t == 2384 {
            assert_eq!(q.life, 2, "the sidestep should clear the claw");
        }
        if t == 2459 {
            assert_eq!(q.action, Action::Spin);
            assert!(h[1].alive() && h[1].hp == 12 && s.pack.xp == 25);
        }
        if t == 2462 {
            assert_eq!(q.frame, q.contact_frame());
            assert!(q.landed && q.freeze == 0 && q.finisher_cooldown > 0 && s.pack.xp == 50);
            assert!(s
                .pack
                .notices
                .iter()
                .any(|n| n.xp == 25 && n.amount == 12 && n.age == 0));
            assert!(q.aftermath() && !h[0].visible(s.position) && h[1].visible(s.position));
        }
        if t == 2481 {
            let recoil = (h[1].at - q.hart).length();
            assert!((0.55..1.1).contains(&recoil), "spin recoil {recoil}");
        }
        if t >= 2462 && rainharp::sound::music(&s)[4] > 0. {
            assert_eq!(
                q.equip,
                rainharp::quest::EQUIPPED,
                "stowed during drums at {t}"
            );
        }
        if t == 2999 {
            assert_eq!(q.equip, 0);
        }
        if t == 2619 {
            assert_eq!(q.stage, Stage::Explore);
            for foe in &h[..2] {
                assert!(!foe.alive() && !foe.visible(s.position));
            }
        }
    });
    assert_eq!((swings, returns, spins), (5, 2, 1));
}

#[test]
fn grazing_yields_to_riding_and_the_loose_horse_stays_close() {
    let mut last = None;
    let mut home = None;
    let mut walked = false;
    let mut grazed = false;
    replay(include_str!("pasture.input"), 4080, |t, s| {
        let m = s.horse_motion();
        if t < 1700 {
            assert_ne!(m.second.0, "courser-graze");
        }
        if t == 2800 {
            assert!(s.riding() && m.second.0 == "courser-graze" && m.weight > 0.98);
        }
        if t == 2840 {
            assert!(s.velocity.length() > 0.1);
        }
        if t == 2848 {
            assert!(m.second.0 == "courser-graze" && (0.1..0.8).contains(&m.weight));
        }
        if t == 2858 {
            assert_ne!(m.second.0, "courser-graze");
        }
        if (2830..2860).contains(&t) {
            s.tack(|name, id, pose| {
                if name == "@rein" && id == 1 {
                    if let Some(p) = last {
                        let step: exact_game_core::math::Vec3 = pose.translation - p;
                        assert!(step.length() < 0.25, "bridle at {t} moved {step:?}");
                    }
                    last = Some(pose.translation);
                }
            });
        }
        if t >= 3160 {
            assert!(!s.riding());
            let start = *home.get_or_insert(s.rowan.at);
            let d = (s.rowan.at - start).length();
            assert!(d < 2.71);
            walked |= m.second.0 == "courser-walk" && d > 0.75;
            grazed |= m.second.0 == "courser-graze" && m.weight > 0.98;
        }
    });
    assert!(walked && grazed);
}

#[test]
fn casting_at_a_distant_patrol_costs_nothing() {
    replay(include_str!("range.input"), 2170, |t, s| {
        if (2100..2155).contains(&t) {
            assert!(s.quest.aimed && s.quest.selected == 3);
            let (p, lock, far) = s.aim_for(3);
            assert!(!lock && far && (p - s.position).length() <= 15.001);
            assert_eq!(s.quest.mana, 100.);
            assert_eq!(s.quest.reuse, [0; 4]);
        }
        if t == 2165 {
            assert!(!s.quest.aimed && s.quest.shield == 0);
        }
    });
}

#[test]
fn rowan_splashes_only_inside_the_hollow_on_the_ride_to_the_gate() {
    let mut contacts = 0;
    replay(include_str!("crossing.input"), 1920, |_, s| {
        let [x, z, age, power] = s.realm.rings[(s.realm.next as usize + 5) % 6];
        if age == 0. && power > 0. {
            assert!(s.rowan.mounted && power == 1.);
            assert!((x - 177.).hypot(z + 1.) < 4.5);
            assert!(s.position.y < 0.);
            contacts += 1;
        }
    });
    assert!(contacts >= 3, "{contacts} contacts");
}

#[test]
fn the_ford_tracks_each_boot_and_galloping_hoof() {
    for (path, hoof) in [
        (include_str!("ford.input"), false),
        (include_str!("crossing.input"), true),
    ] {
        let mut contacts = 0;
        replay(path, if hoof { 2345 } else { 2620 }, |t, s| {
            let i = (s.realm.next as usize + s.realm.rings.len() - 1) % s.realm.rings.len();
            let [x, z, age, strength] = s.realm.rings[i];
            if t > 2200 && age == 0. && strength > 0. {
                assert_eq!(s.rowan.mounted, hoof);
                assert_eq!(strength, if hoof { 1. } else { 0.76 });
                let step = rainharp::realm::point(x, z);
                assert_eq!(rainharp::realm::surface(step), "water");
                assert!((step - s.position).length() < 2.);
                contacts += 1;
            }
        });
        assert!(contacts >= 6, "{contacts} contacts");
    }
}

#[test]
fn the_high_ride_changes_score_and_footing_then_dismounts_on_ice() {
    let mut previous = 0;
    let mut feet = [0; 3];
    replay(include_str!("crossing.input"), 5400, |t, mut s| {
        let score = rainharp::sound::music(&s);
        match t {
            2760 | 3310 | 3500 | 3900 | 4270 => {
                assert_eq!(score, [0., 0., 0., 0., 0.34], "tick {t}")
            }
            2940 => assert!(score[2] > 0. && score[3] > 0. && score[4] > 0.3),
            3010 => assert!(score[2] > 0.1 && score[3] > 0.1 && score[4] < 0.1),
            3120 | 5100 => assert!(score[3] > 0.22 && score[4] == 0.),
            4000 => assert!(score[3] > 0. && score[4] > 0.3),
            _ => {}
        }
        if previous == s.footfalls {
            return;
        }
        previous = s.footfalls;
        let (i, p, name) = match t {
            3952..=4000 => (0, s.rowan.at, "hoofice"),
            4085..=4140 => (1, s.rowan.at, "hoofgrass"),
            5000..=5370 => (2, rainharp::traveller::footfall(&s), "bootice"),
            _ => return,
        };
        assert_eq!(s.footstep(p, s.riding(), 1.).0, name, "tick {t} at {p:?}");
        feet[i] += 1;
    });
    assert!(feet.iter().all(|n| *n >= 5), "{feet:?}");
}

#[test]
fn raising_the_veil_takes_one_step_and_plants() {
    let mut s = begin();
    let start = state(&s).position;
    hold(&mut s, "veil", 1);
    s.step(14);
    let plant = state(&s).position;
    let d = plant - start;
    assert!((d.length() - 0.50).abs() < 0.001, "{d:?}");
    assert!(d.dot(state(&s).velocity) >= 0.);
    s.step(30);
    assert!((state(&s).position - plant).length() < 0.001);
}

#[test]
fn one_click_while_closing_casts_at_the_edge_of_upwell() {
    let mut casts = 0;
    replay(include_str!("range.input"), 2510, |t, s| {
        let q = s.quest;
        if t == 2205 {
            assert!(q.pending > 0 && q.sight.short > 5. && q.mana == 100.);
        }
        if t == 2335 {
            assert_eq!(s.pack.hunters[0].hp, 48 - rainharp::quest::UPWELL);
            assert_eq!(s.pack.hunters[1].hp, 48);
        }
        if t >= 2170 && q.action == rainharp::quest::Action::Draw && q.frame == 0 {
            let distance = (q.target - s.position).length();
            assert!(
                q.connected && q.spell == 1 && (19.7..20.01).contains(&distance),
                "{t}: {distance}"
            );
            casts += 1;
        }
    });
    assert_eq!(casts, 1);
}

#[test]
fn abandoning_an_early_click_never_spends_mana() {
    for cancel in [
        "2210 button MouseRight down\n2212 button MouseRight up\n",
        "2210 key KeyW up\n2215 key KeyW down\n",
        "2210 motion 590 0\n2215 motion -590 0\n",
    ] {
        let input = include_str!("range.input").replace("2335 key", &format!("{cancel}2335 key"));
        replay(&input, 2390, |t, s| {
            if t == 2200 {
                assert!(s.quest.pending > 0);
            }
            if t > 2212 {
                assert_eq!(s.quest.pending, 0, "{cancel}");
                assert_eq!(s.quest.mana, 100.);
            }
        });
    }
}

#[test]
fn the_ride_into_vhar_zaal_reaches_the_summit() {
    replay_from(
        Args {
            vhar: true,
            ..Args::default()
        },
        include_str!("vhar.input"),
        1688,
        |t, s| match t {
            380 => assert!(s.realm.region == 3 && s.realm.banner > 0 && s.riding()),
            605 => assert!(s.realm.rings.iter().any(|r| r[0] > 825. && r[2] < 0.5)),
            768 => {
                assert!(s.realm.alarm > 0);
                assert!(s.pack.hunters[14..16].iter().all(|h| h.alert == 0));
                assert!(s.pack.hunters[17..20].iter().all(|h| h.alert > 0));
            }
            929 => assert!(
                s.quest.resonance > 0 && s.realm.rings.iter().any(|r| r[0] > 873. && r[2] < 0.5)
            ),
            1100 => assert_eq!(s.pack.xp, 105),
            1687 => {
                assert!(s.position.x > 912. && s.position.z.abs() < 3.);
                assert!(s.position.y > 63. && s.quest.life > 0 && !s.riding());
            }
            _ => {}
        },
    )
}

#[test]
fn the_side_routes_reach_the_hall_and_watchtower_from_the_pass() {
    for (script, ticks, x, z) in [
        (include_str!("vhar-hall.input"), 1150, 904., -44.),
        (include_str!("vhar-watch.input"), 915, 866., 38.),
    ] {
        replay_from(
            Args {
                vhar: true,
                ..Args::default()
            },
            script,
            ticks,
            |t, s| {
                if t == ticks - 1 {
                    assert!(
                        (s.position.x - x).abs() < 4. && (s.position.z - z).abs() < 4.,
                        "missed ({x}, {z}) at {:?}",
                        s.position
                    );
                    assert!(rainharp::realm::waterline(s.position).is_none());
                }
            },
        );
    }
}
