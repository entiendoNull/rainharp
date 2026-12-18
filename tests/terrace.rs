use exact_game_core::{InputEvent, InputKind, Player, Sim};
use rainharp::{Args, TheGame, IDENTITY, SEED};
fn travel(actions: &[&str], ticks: u64) -> f32 {
    let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
    for name in actions {
        sim.input(InputEvent {
            at: sim.tick(),
            player: Player(0),
            kind: InputKind::Pressed(name.to_string()),
        })
        .unwrap();
    }
    sim.step(ticks);
    let distance = sim.world().resource::<rainharp::Walk>().position.length();
    distance
}
#[test]
fn the_rail_stops_a_sprint() {
    assert!((7.8..8.4).contains(&travel(&["forward", "sprint"], 180)));
}
#[test]
fn diagonals_do_not_add_speed() {
    let straight = travel(&["forward"], 18);
    assert!((travel(&["forward", "right"], 18) - straight).abs() < 0.001);
    assert!(straight > travel(&["forward", "walk"], 18));
    assert!(travel(&["forward", "sprint"], 18) > straight);
}
#[test]
fn the_terrace_and_market_have_stone_under_boot_and_hoof() {
    use exact_game_core::math::Vec3;
    let sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
    let mut s = *sim.world().resource::<rainharp::Walk>();
    for p in [
        Vec3::new(1.65, 0., -1.),
        rainharp::quest::HARP,
        Vec3::new(4.5, 0., -1.),
        Vec3::new(18., 0., -1.),
        Vec3::new(55., 0., -1.),
    ] {
        for (hoof, sound) in [(false, "bootstone"), (true, "hoofstone")] {
            assert_eq!(s.footstep(p, hoof, 1.).0, sound, "{p:?}");
        }
    }
    assert_eq!(s.realm.rings, [[0.; 4]; 6]);
}

#[test]
fn the_rail_does_not_run_the_animation_in_place() {
    let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
    sim.input(InputEvent {
        at: sim.tick(),
        player: Player(0),
        kind: InputKind::Pressed("forward".into()),
    })
    .unwrap();
    sim.step(180);
    let at_rail = *sim.world().resource::<rainharp::Walk>();
    sim.step(90);
    let later = *sim.world().resource::<rainharp::Walk>();
    assert_eq!(later.position, at_rail.position);
    assert_eq!(later.stride, at_rail.stride);
    assert_eq!(later.velocity.length(), 0.);
}

#[test]
fn one_walk_and_return_keeps_the_camera_above_the_terrace() {
    let mut sim = Sim::new::<TheGame>(
        Args {
            walk_test: true,
            ..Args::default()
        },
        SEED,
        IDENTITY,
    )
    .unwrap();
    let mut last = sim
        .world()
        .resource::<rainharp::Walk>()
        .camera()
        .pose
        .translation;
    let mut farthest = 0_f32;
    for _ in 0..900 {
        sim.step(1);
        let s = *sim.world().resource::<rainharp::Walk>();
        let eye = s.camera().pose.translation;
        assert!(eye.y >= 0.45);
        assert!(
            (eye - last).length() < 0.45,
            "camera jump at tick {}",
            s.ticks
        );
        farthest = farthest.max(s.position.length());
        last = eye;
    }
    assert!(farthest > 6.35);
    assert!(sim.world().resource::<rainharp::Walk>().position.length() < 0.001);
}

#[test]
fn the_three_paces_share_one_smooth_stride_curve() {
    use rainharp::traveller::stride;
    for (speed, metres) in [(1.6, 1.54), (4.6, 3.), (7., 4.)] {
        assert!((stride(speed) - metres).abs() < 0.0001);
        for offset in [-0.01, 0.01] {
            assert!(
                (stride(speed + offset) - metres).abs() < 0.0001,
                "pace change at {speed}"
            );
        }
    }
}

#[test]
fn inspecting_the_face_keeps_the_same_world_position_and_returns_to_play() {
    let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
    let eye = |sim: &Sim| {
        sim.world()
            .resource::<rainharp::Walk>()
            .camera()
            .pose
            .translation
    };
    let before = eye(&sim);
    sim.input(InputEvent {
        at: sim.tick(),
        player: Player(0),
        kind: InputKind::Pressed("portrait".into()),
    })
    .unwrap();
    sim.step(45);
    let at = eye(&sim);
    assert!(at.z < 1.1 && at.y > 1.55 && at.y < 1.85, "{at:?}");
    sim.input(InputEvent {
        at: sim.tick(),
        player: Player(0),
        kind: InputKind::Released("portrait".into()),
    })
    .unwrap();
    sim.step(45);
    assert_eq!(eye(&sim), before);
}
#[test]
fn the_opening_terrace_has_no_townspeople() {
    let mut s = rainharp::Walk::default();
    for tick in (0..2400).step_by(35) {
        s.ticks = tick;
        s.position.x = 35.;
        let mut count = 0;
        rainharp::market::residents(&s, |_, _, pose, _| {
            assert!(
                pose.translation.x > 23.,
                "resident at {:?}",
                pose.translation
            );
            count += 1;
        });
        assert!(count >= 20);
    }
}

#[test]
fn the_market_has_walking_routes_and_seven_neighbours_who_stop_to_talk() {
    let mut walk = rainharp::Walk::default();
    walk.position.x = 29.;
    let mut first = [None; 24];
    let mut moves = [false; 24];
    for tick in 0..1350 {
        walk.walk_market();
        walk.ticks = tick;
        rainharp::market::residents(&walk, |i, _, p, _| {
            let at = first[i].get_or_insert(p.translation);
            moves[i] |= (*at - p.translation).length() > 0.03;
        });
    }
    assert!(first.iter().all(Option::is_some));
    assert_eq!(moves.into_iter().filter(|v| *v).count(), 17);
}

#[test]
fn the_high_bridge_connects_the_terrace_to_the_root_walk_in_both_directions() {
    use exact_game_core::math::Vec3;
    use rainharp::{quest, Walk};
    let route = [
        (-5.35, 7.9),
        (-9.1, 15.),
        (-14., 23.7),
        (-11.6, 28.2),
        (-5.7, 30.2),
        (-2.65, 35.),
        (1., 38.55),
        (7., 38.55),
        (15., 38.55),
        (19., 34.),
        (20.6, 28.),
        (24.5, 16.),
        (24.5, 3.),
    ];
    let mut p = Vec3::new(-4.65, 0., -6.6);
    let mut high = 0f32;
    for &(x, north) in route.iter().chain(route.iter().rev()) {
        let target = Vec3::new(x, 0., -north);
        for _ in 0..195 {
            let offset = target - Vec3::new(p.x, 0., p.z);
            if offset.length() < 0.08 {
                break;
            }
            let next = quest::walkable(p, p + offset.normalize_or_zero() * 0.1);
            assert!((next.y - p.y).abs() < 0.07, "{p:?} -> {next:?}");
            p = next;
            high = high.max(p.y);
        }
        assert!(
            (Vec3::new(p.x, 0., p.z) - target).length() < 0.12,
            "stuck at {p:?} on the way to {target:?}"
        );
        if x == 7. {
            assert!((p.y - 12.).abs() < 0.04);
            let mut view = Walk {
                position: p,
                arm_length: 1.,
                ..Walk::default()
            };
            for i in 0..48 {
                view.yaw = i as f32 * std::f32::consts::TAU / 48.;
                assert!(view.camera().pose.translation.y > p.y + 0.4);
            }
        }
        if north < 8. {
            assert!(p.y.abs() < 0.04);
        }
    }
    assert!(high >= 11.98);
}

#[test]
fn the_hall_opens_onto_a_garden_and_stops_at_the_pool_and_balustrades() {
    use exact_game_core::math::Vec3;
    use rainharp::quest::walkable;
    let mut p = Vec3::new(7., 12., -38.55);
    for _ in 0..120 {
        p = walkable(p, p - Vec3::Z * 0.1);
    }
    assert!((-46.2..-45.5).contains(&p.z), "{p:?}");
    for target in [
        (10., 46.),
        (10., 51.),
        (7., 53.),
        (4., 51.),
        (4., 45.),
        (7., 42.),
        (7., 38.),
    ] {
        let q = Vec3::new(target.0, 12., -target.1);
        for _ in 0..100 {
            if (q - p).length() < 0.11 {
                break;
            }
            p = walkable(p, p + (q - p).normalize_or_zero() * 0.1);
            assert!((p.y - 12.).abs() < 0.03);
        }
        assert!((q - p).length() < 0.12, "{p:?} to {q:?}");
    }
    for _ in 0..120 {
        p = walkable(p, p + Vec3::Z * 0.1);
    }
    assert!((-35.1..-34.).contains(&p.z), "{p:?}");
}

#[test]
fn the_gate_does_not_snap_the_camera_forward_after_the_descent() {
    use exact_game_core::math::Vec3;
    use rainharp::Walk;
    let mut hero = Walk {
        position: Vec3::new(25., 0., -2.78),
        yaw: 1.568,
        arm_length: 1.,
        ..Walk::default()
    };
    let mut eye = hero.camera().pose.translation;
    for _ in 0..80 {
        hero.position.x += 4.6 / 60.;
        let next = hero.camera().pose.translation;
        assert!((next - eye).length() < 0.31, "{eye:?} to {next:?}");
        eye = next;
    }
}

#[test]
fn the_live_high_walk_reaches_both_landings_in_peace() {
    use rainharp::{quest::Stage, Walk};
    let mut sim = Sim::new::<TheGame>(
        Args {
            hall_test: true,
            ..Args::default()
        },
        SEED,
        IDENTITY,
    )
    .unwrap();
    let mut top = false;
    let mut east = false;
    for _ in 0..3000 {
        sim.step(1);
        let s = sim.world().resource::<Walk>();
        assert!(s.quest.stage == Stage::Explore);
        top |= s.position.y > 11.98;
        east |= s.position.x > 24. && s.position.z > -3.2;
        assert!(s.camera().pose.translation.y >= s.position.y + 0.4);
    }
    let p = sim.world().resource::<Walk>().position;
    assert!(
        top && east && p.x < -4. && p.z > -8.,
        "{p:?} top {top} east {east}"
    );
}

#[test]
fn every_market_step_is_continuous_even_with_a_blocked_lane() {
    use exact_game_core::Sim;
    use rainharp::{market::residents, Args, TheGame, IDENTITY, SEED};
    let mut sim = Sim::new::<TheGame>(
        Args {
            market_test: true,
            ..Args::default()
        },
        SEED,
        IDENTITY,
    )
    .unwrap();
    let mut previous = [None; 24];
    let mut walked = [0f32; 24];
    for tick in 1..=3600 {
        sim.step(1);
        let s = sim.world().resource::<rainharp::Walk>();
        let mut seen = 0;
        residents(&s, |id, kind, pose, _| {
            let at = pose.translation;
            if let Some((before, look)) = previous[id] {
                assert_eq!(kind, look);
                let delta: exact_game_core::math::Vec3 = at - before;
                walked[id] += delta.length();
                assert!(
                    delta.length() < 0.05,
                    "citizen {id} jumped {delta:?} at {tick}"
                );
            }
            for &(other, look) in previous[..id].iter().flatten() {
                let gap = (at - other).length();
                assert!(
                    gap >= 0.65 && (look != kind || gap > 2.),
                    "crowd at {at:?} on {tick}"
                );
            }
            previous[id] = Some((at, kind));
            seen += 1;
        });
        assert_eq!(seen, 24);
    }
    assert!(
        walked[7..].iter().all(|d| *d > 35.),
        "blocked route {walked:?}"
    );
}

#[test]
fn a_stationary_player_can_block_a_lane_then_leave_the_market_unseen() {
    let mut walk = rainharp::Walk::default();
    let blocker = exact_game_core::math::Vec3::new(35., 0., 0.15);
    walk.position = blocker;
    let mut last = [None; 24];
    let mut distance = [0.; 24];
    for tick in 1..=3600 {
        walk.ticks = tick;
        if tick == 1350 {
            walk.position.x = 235.;
        }
        walk.walk_market();
        // Inspect the same town after moving the camera back, without
        // changing any of the routes or clocks in the simulation.
        let mut visible = walk;
        visible.position = blocker;
        rainharp::market::residents(&visible, |id, _, pose, _| {
            let at = pose.translation;
            if id >= 7 && tick < 1350 {
                assert!((at - blocker).length() > 0.64, "walker {id} tick {tick}");
            }
            if let Some(old) = last[id] {
                let step: exact_game_core::math::Vec3 = at - old;
                assert!(step.length() < 0.05);
                if tick >= 1350 {
                    distance[id] += step.length();
                }
            }
            last[id] = Some(at);
        });
    }
    assert!(
        distance[7..].iter().all(|d| *d > 12.),
        "stalled after leaving {distance:?}"
    );
}

#[test]
fn market_walkers_make_progress_while_their_legs_are_moving() {
    use exact_game_core::math::Vec3;
    use rainharp::{market::residents, Walk};

    for (x, z) in [(30., -1.), (35., 0.15), (52., -1.), (30., -2.)] {
        let mut s = Walk::default();
        s.position = Vec3::new(x, 0., z);
        let mut start = [Vec3::ZERO; 24];
        let mut walking = [0.; 24];
        for tick in 0..=14_400 {
            s.ticks = tick;
            residents(&s, |id, _, pose, motion| {
                if motion.clip != "hero-gait" {
                    return;
                }
                let at = pose.translation;
                if tick != 0 {
                    walking[id] += motion.weight;
                }
                if tick % 60 == 0 {
                    let distance = (at - start[id]).length();
                    assert!(
                        walking[id] < 30. || distance > 0.25,
                        "walker {id} moved {distance} m in {} walking ticks at {at:?} on tick {tick}",
                        walking[id]
                    );
                    walking[id] = 0.;
                    start[id] = at;
                }
            });
            s.walk_market();
        }
    }
}
