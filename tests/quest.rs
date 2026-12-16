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
fn the_bridge_is_open_even_before_the_lesson() {
    let mut s = begin();
    hold(&mut s, "right", 510);
    let at = state(&s).position;
    assert!(at.x > 37., "bridge blocked at {at:?}");
}
use rainharp::quest::{Beat, Stage};
fn bridge() -> Sim {
    let mut s = begin();
    hold(&mut s, "forward", 24);
    hold(&mut s, "use", 1);
    hold(&mut s, "cast", 1);
    assert_eq!(state(&s).quest.stage, Stage::Lesson);
    hold(&mut s, "right", 46);
    hold(&mut s, "cast", 1);
    hold(&mut s, "right", 280);
    assert_eq!(state(&s).quest.stage, Stage::Trail);
    Sim::load::<TheGame>(&s.save()).unwrap()
}
fn fight() -> Sim {
    let mut s = bridge();
    hold(&mut s, "right", 1936);
    assert_eq!(state(&s).quest.stage, Stage::Fight);
    s
}
fn until(s: &mut Sim, beat: Beat) {
    for _ in 0..500 {
        let w = state(s);
        if w.quest.beat == beat {
            return;
        }
        assert!(w.position.x > 168. && w.quest.hart.x > 169.);
        s.step(1);
    }
    panic!("never reached {beat:?} from {:?}", state(s));
}
#[test]
fn retreat_and_defeat_both_clear_the_bridge() {
    let mut s = fight();
    until(&mut s, Beat::Rush);
    hold(&mut s, "back", 66);
    assert_eq!(state(&s).quest.stage, Stage::Trail);
    assert_eq!(state(&s).quest.life, 3);
    let mut s = fight();
    s.step(1800);
    let w = state(&s);
    assert_eq!(w.quest.stage, Stage::Trail);
    assert!(w.position.x < 168.);
}
#[test]
fn only_two_separate_openings_release_the_hart() {
    let mut s = fight();
    hold(&mut s, "cast", 1);
    hold(&mut s, "primary", 1);
    until(&mut s, Beat::Tired);
    assert_eq!(state(&s).quest.seams, 2);
    for left in [1, 0] {
        until(&mut s, Beat::Tired);
        hold(&mut s, "cast", 1);
        s.step(23);
        assert_eq!(state(&s).quest.beat, Beat::Open);
        hold(&mut s, "primary", 1);
        hold(&mut s, "primary", 1);
        s.step(60);
        assert_eq!(state(&s).quest.seams, left);
    }
    assert_eq!(state(&s).quest.stage, Stage::Freed);
    s.step(180);
    let turn = state(&s).yaw;
    assert!(turn.is_finite());
}

#[test]
fn the_measured_fight_hits_both_seams_without_a_scratch() {
    let mut s = Sim::new::<TheGame>(
        Args {
            fight_test: true,
            ..Args::default()
        },
        SEED,
        IDENTITY,
    )
    .unwrap();
    let mut phase = Vec::new();
    for tick in 1..=1680 {
        s.step(1);
        let w = state(&s);
        assert!(w.position.x > 168. && w.quest.hart.x > 169.);
        if phase.last() != Some(&w.quest.beat) {
            phase.push(w.quest.beat)
        }
        assert_eq!(w.quest.life, 3, "{tick} {w:?}");
        if tick % 840 == 800 {
            assert_eq!(w.quest.stage, Stage::Freed, "{phase:?}");
        }
    }
    assert!(phase.contains(&Beat::Rush) && phase.contains(&Beat::Sweep));
}

#[test]
fn aim_can_be_cancelled_and_a_late_hit_does_not_break_the_shell() {
    let mut s = fight();
    until(&mut s, Beat::Tired);
    hold(&mut s, "aim", 8);
    s.step(1);
    assert!(!state(&s).quest.aimed);
    assert_eq!(state(&s).quest.beat, Beat::Tired);
    hold(&mut s, "cast", 1);
    until(&mut s, Beat::Open);
    s.step(254);
    hold(&mut s, "primary", 1);
    s.step(24);
    assert_eq!(state(&s).quest.seams, 2);
}

fn camera(s: &mut Sim, yaw: f32) {
    let delta = yaw - state(s).yaw;
    for (i, x) in [delta, 0.].into_iter().enumerate() {
        s.input(InputEvent {
            at: Tick(s.tick().0 + i as u64),
            player: Player(0),
            kind: InputKind::Axis("look".into(), [x, 0.]),
        })
        .unwrap();
    }
    s.step(2)
}
#[test]
fn the_sluice_restores_the_channel_and_survives_reload() {
    let mut s = fight();
    for _ in 0..2 {
        until(&mut s, Beat::Tired);
        hold(&mut s, "cast", 1);
        until(&mut s, Beat::Open);
        hold(&mut s, "primary", 1);
        s.step(45);
    }
    s.step(130);
    assert_eq!(state(&s).quest.stage, Stage::Freed);
    camera(&mut s, std::f32::consts::FRAC_PI_2);
    hold(&mut s, "forward", 162);
    hold(&mut s, "use", 1);
    assert_eq!(state(&s).quest.stage, Stage::Return);
    assert!(!state(&s).quest.playing());
    s.step(120);
    let mut s = Sim::load::<TheGame>(&s.save()).unwrap();
    assert!(state(&s).quest.water() > 23.);
    camera(&mut s, -std::f32::consts::FRAC_PI_2);
    hold(&mut s, "forward", 2345);
    assert_eq!(state(&s).quest.stage, Stage::Home);
    assert!(state(&s).quest.playing());
    let mut again = Sim::load::<TheGame>(&s.save()).unwrap();
    again.step(100);
    s.step(100);
    assert_eq!(again.hash(), s.hash());
    assert_eq!(state(&s).quest.stage, Stage::Home);
}
#[test]
fn turning_back_at_the_seal_keeps_the_traveller_in_view() {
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
fn steady_camera_leaves_control_and_contact_times_alone() {
    let mut a = fight();
    let mut b = Sim::load::<TheGame>(&a.save()).unwrap();
    hold(&mut a, "steady", 1);
    b.step(2);
    let mut offset = 0f32;
    let mut narrow = 1f32;
    for _ in 0..2 {
        for s in [&mut a, &mut b] {
            until(s, Beat::Tired);
            hold(s, "cast", 1);
            until(s, Beat::Open);
            hold(s, "primary", 1);
        }
        let mut eye = state(&b).camera().pose.translation;
        for _ in 0..64 {
            a.step(1);
            b.step(1);
            let u = state(&a);
            let v = state(&b);
            assert_eq!(a.tick(), b.tick());
            assert_eq!(
                (u.position, u.yaw, u.quest.seams),
                (v.position, v.yaw, v.quest.seams)
            );
            let next = v.camera().pose.translation;
            assert!(
                (next - eye).length() < 0.41,
                "camera jump at tick {}",
                v.ticks
            );
            eye = next;
            assert_eq!(u.field_of_view(), 0.96);
            narrow = narrow.min(v.field_of_view());
            offset =
                offset.max((u.camera().pose.translation - v.camera().pose.translation).length());
        }
    }
    assert!(narrow < 0.81, "lens {narrow}");
    assert!((4.7..6.9).contains(&offset), "orbit distance {offset}");
}
#[test]
fn the_duel_moves_in_at_shoulder_height_and_keeps_both_silhouettes() {
    let mut s = fight();
    until(&mut s, Beat::Paw);
    let w = state(&s);
    let c = w.camera().pose;
    let eye = c.translation;
    let offset = eye - w.position;
    assert!((3.3..4.4).contains(&offset.length()), "{offset:?}");
    assert!(eye.y < 2.1, "camera height {}", eye.y);
    for foot in [w.position, w.quest.hart] {
        let d = c.rotation.inverse().rotate(foot - eye);
        assert!(
            d.z < 0. && d.x.abs() < -0.74 * d.z && d.y.abs() < -0.51 * d.z,
            "{d:?}"
        );
    }
}
#[test]
fn sidestepping_the_rush_keeps_the_attacker_in_the_view() {
    let mut s = fight();
    until(&mut s, Beat::Rush);
    s.step(16);
    hold(&mut s, "dodge", 1);
    for _ in 0..68 {
        s.step(1);
        let w = state(&s);
        let eye = w.camera().pose;
        let relative = eye
            .rotation
            .inverse()
            .rotate(w.quest.hart - eye.translation);
        assert!(
            relative.z < -1. && relative.x.abs() < -relative.z * 0.77,
            "{} {relative:?}",
            w.ticks
        );
        assert_eq!(w.quest.life, 3);
    }
}

#[test]
fn the_ward_catches_the_sweep_and_the_second_cut_has_a_held_lift() {
    let mut s = fight();
    until(&mut s, Beat::Tired);
    hold(&mut s, "cast", 1);
    until(&mut s, Beat::Open);
    hold(&mut s, "primary", 1);
    until(&mut s, Beat::Coil);
    s.step(46);
    let hp = state(&s).quest.life;
    hold(&mut s, "shield", 1);
    let mut s = Sim::load::<TheGame>(&s.save()).unwrap();
    until(&mut s, Beat::Tired);
    assert_eq!(state(&s).quest.life, hp);
    hold(&mut s, "cast", 1);
    until(&mut s, Beat::Open);
    hold(&mut s, "primary", 1);
    s.step(30);
    assert_eq!(state(&s).quest.seams, 1);
    s.step(16);
    assert_eq!(state(&s).quest.stage, Stage::Freed);
}

#[test]
fn the_held_lift_slows_the_water_but_a_dodge_still_interrupts_it() {
    let mut s = Sim::new::<TheGame>(
        Args {
            fight_test: true,
            ..Args::default()
        },
        SEED,
        IDENTITY,
    )
    .unwrap();
    s.step(676);
    let at = state(&s);
    assert_eq!(at.quest.action, rainharp::quest::Action::Finish);
    let water = |w: Walk| {
        let mut found = None;
        rainharp::ward::water(&w, |name, _, p| {
            if name == "@eddy" {
                found = Some(p.rotation.rotate(exact_game_core::math::Vec3::X))
            }
        });
        found.unwrap()
    };
    s.step(12);
    let shift = (water(state(&s)) - water(at)).length();
    assert!((0.10..0.22).contains(&shift), "eddy motion {shift}");
    hold(&mut s, "dodge", 1);
    assert_eq!(state(&s).quest.action, rainharp::quest::Action::Step);
    s.step(30);
    assert_eq!(state(&s).quest.seams, 1);
}

#[test]
fn the_veil_pushes_on_contact_and_catches_a_charge_only_once() {
    let mut s = fight();
    until(&mut s, Beat::Rush);
    let far = state(&s);
    assert!((far.position - far.quest.hart).length() > 5.);
    hold(&mut s, "shield", 1);
    let mut parried = false;
    let mut contact = 0.;
    let mut furthest = 0_f32;
    for _ in 0..79 {
        let w = state(&s);
        let gap = (w.quest.hart - w.position).length();
        assert_eq!(w.quest.life, 3);
        if w.quest.shield > 15 && w.quest.shield < 74 {
            assert!(gap >= 2.82, "charge passed the Veil at {gap}");
        }
        if w.quest.parry == 25 {
            assert!(!parried && gap < 3.1, "hit twice or at a distance");
            parried = true;
            contact = gap;
            let mut copy = Sim::load::<TheGame>(&s.save()).unwrap();
            copy.step(6);
            let mut resumed = Sim::load::<TheGame>(&copy.save()).unwrap();
            resumed.step(23);
            copy.step(23);
            assert_eq!(copy.hash(), resumed.hash());
        }
        if parried {
            assert!(gap >= contact - 0.001);
            furthest = furthest.max(gap);
        }
        s.step(1);
    }
    assert!(parried && furthest > contact + 0.38 && furthest < 4.);
    assert_eq!(state(&s).quest.beat, Beat::Tired);
}

#[test]
fn the_veil_opens_against_a_nearby_body_without_teleporting_it() {
    let mut s = fight();
    until(&mut s, Beat::Tired);
    let initial = state(&s);
    let axis = (initial.quest.hart - initial.position).normalize_or_zero();
    let mut last = initial.quest.hart;
    assert!((last - initial.position).length() < 2.);
    hold(&mut s, "shield", 1);
    for _ in 0..40 {
        let w = state(&s);
        let step = (w.quest.hart - last).dot(axis);
        assert!((-0.001..0.26).contains(&step), "step {step}");
        if w.quest.shield <= 74 {
            assert!((w.quest.hart - initial.position).dot(axis) >= 2.82);
        }
        assert_eq!(w.quest.parry, 0);
        assert_eq!(w.quest.life, initial.quest.life);
        assert_eq!(w.quest.beat, Beat::Tired);
        last = w.quest.hart;
        s.step(1);
    }
    assert!((last - initial.quest.hart).dot(axis) > 0.9);
}

#[test]
fn the_veil_checks_the_sweep_before_the_arm_crosses_its_surface() {
    let mut s = fight();
    until(&mut s, Beat::Tired);
    hold(&mut s, "cast", 1);
    until(&mut s, Beat::Open);
    hold(&mut s, "primary", 1);
    until(&mut s, Beat::Coil);
    s.step(31);
    hold(&mut s, "shield", 1);
    until(&mut s, Beat::Sweep);
    let hp = state(&s).quest.life;
    let mut contacts = 0;
    for _ in 0..33 {
        let w = state(&s);
        assert!((w.position - w.quest.hart).length() > 2.82);
        assert_eq!(w.quest.life, hp);
        if w.quest.parry == 25 {
            contacts += 1;
        }
        let (_, pose) = rainharp::traveller::ashbound(&w).unwrap();
        if pose.first.0 == "ash-low" {
            assert!(pose.first.1 <= 23.);
        }
        s.step(1);
    }
    assert_eq!(contacts, 1);
    assert_eq!(state(&s).quest.beat, Beat::Tired);
}

#[test]
fn the_storm_and_both_impacts_sound_on_contact_only() {
    use rainharp::quest::{Action, Quest, COURT};
    let mut w = Walk {
        position: COURT,
        quest: Quest {
            stage: Stage::Fight,
            hart: COURT + exact_game_core::math::Vec3::X * 2.,
            beat: Beat::Tired,
            action: Action::Draw,
            frame: 17,
            connected: true,
            seams: 2,
            ..Quest::default()
        },
        ..Walk::default()
    };
    let mut cues = Vec::new();
    w.resolve(&mut cues);
    assert!(cues.is_empty());
    w.quest.frame = 18;
    w.resolve(&mut cues);
    assert_eq!(cues, vec!["storm"]);
    assert_eq!(w.quest.beat, Beat::Open);
    for (action, impact) in [(Action::Swing, "break"), (Action::Finish, "release")] {
        w.quest.beat = Beat::Open;
        w.quest.action = action;
        w.quest.frame = w.quest.contact_frame() - 1;
        cues.clear();
        w.resolve(&mut cues);
        assert!(cues.is_empty());
        w.quest.frame += 1;
        w.resolve(&mut cues);
        assert_eq!(cues, vec![impact]);
        w.quest.frame += 1;
        cues.clear();
        w.resolve(&mut cues);
        assert!(cues.is_empty());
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
fn one_button_casts_then_strikes() {
    let mut s = fight();
    until(&mut s, Beat::Tired);
    hold(&mut s, "primary", 1);
    s.step(23);
    assert_eq!(state(&s).quest.beat, Beat::Open);
    hold(&mut s, "primary", 1);
    s.step(60);
    assert_eq!(state(&s).quest.seams, 1);
}
#[test]
fn the_market_is_peaceful_and_has_room_to_explore_both_sides() {
    let mut s = bridge();
    hold(&mut s, "right", 222);
    let at = state(&s);
    assert_eq!(at.quest.stage, Stage::Trail);
    assert!(at.position.x > 37.);
    hold(&mut s, "forward", 111);
    assert!(state(&s).position.z < -9.);
    hold(&mut s, "back", 254);
    assert!(state(&s).position.z > 7.);
}
#[test]
fn rowan_is_available_before_the_lesson_and_e_returns_to_foot() {
    let mut s = begin();
    hold(&mut s, "right", 522);
    s.step(40);
    hold(&mut s, "use", 1);
    s.step(60);
    assert!(state(&s).rowan.mounted);
    hold(&mut s, "right", 120);
    assert!(state(&s).position.x > 49.);
    hold(&mut s, "use", 1);
    s.step(60);
    hold(&mut s, "right", 60);
    assert!((4.1..5.1).contains(&state(&s).gait));
}

#[test]
fn a_long_ride_stops_before_the_fight_and_can_be_replayed_from_mid_stride() {
    let mut s = bridge();
    hold(&mut s, "right", 222);
    s.step(25);
    hold(&mut s, "use", 1);
    s.step(55);
    assert!(state(&s).rowan.mounted);
    hold(&mut s, "right", 535);
    let at = state(&s);
    assert!(
        at.position.x > 85. && at.position.x < 96. && at.rowan.mounted,
        "{at:?}"
    );
    assert_eq!(at.quest.stage, Stage::Trail);
    let mut loaded = Sim::load::<TheGame>(&s.save()).unwrap();
    for sim in [&mut s, &mut loaded] {
        hold(sim, "right", 1010);
        let last = state(sim);
        assert!(last.quest.fighting());
        assert!(!last.riding());
        assert!(last.rowan.at.x > 160. && last.rowan.at.x < rainharp::quest::RETREAT);
    }
    assert_eq!(loaded.hash(), s.hash());
}
#[test]
fn remount_at_the_woodland_edge_and_turn_for_home() {
    let mut s = begin();
    hold(&mut s, "right", 522);
    hold(&mut s, "use", 1);
    hold(&mut s, "right", 1350);
    s.step(70);
    assert!(!state(&s).riding());
    hold(&mut s, "use", 1);
    s.step(65);
    assert!(state(&s).rowan.mounted);
    hold(&mut s, "left", 222);
    assert!(state(&s).rowan.mounted && state(&s).position.x < 151.);
}
