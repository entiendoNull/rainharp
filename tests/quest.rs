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
    hold(&mut s, "right", 136);
    assert_eq!(state(&s).quest.stage, Stage::Fight);
    s
}
fn until(s: &mut Sim, beat: Beat) {
    for _ in 0..500 {
        let w = state(s);
        if w.quest.beat == beat {
            return;
        }
        assert!(w.position.x > 30. && w.quest.hart.x > 31.);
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
    assert!(w.position.x < 30.);
}
#[test]
fn only_two_separate_openings_release_the_hart() {
    let mut s = fight();
    hold(&mut s, "cast", 1);
    hold(&mut s, "strike", 1);
    until(&mut s, Beat::Tired);
    assert_eq!(state(&s).quest.seams, 2);
    for left in [1, 0] {
        until(&mut s, Beat::Tired);
        hold(&mut s, "cast", 1);
        s.step(23);
        assert_eq!(state(&s).quest.beat, Beat::Open);
        hold(&mut s, "strike", 1);
        hold(&mut s, "strike", 1);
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
        assert!(w.position.x > 30. && w.quest.hart.x > 31.);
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
    hold(&mut s, "strike", 1);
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
        hold(&mut s, "strike", 1);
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
    hold(&mut s, "forward", 545);
    assert_eq!(state(&s).quest.stage, Stage::Home);
    assert!(state(&s).quest.playing());
    let mut again = Sim::load::<TheGame>(&s.save()).unwrap();
    again.step(100);
    s.step(100);
    assert_eq!(again.hash(), s.hash());
    assert_eq!(state(&s).quest.stage, Stage::Home);
}
#[test]
fn steady_camera_leaves_control_and_contact_times_alone() {
    let mut a = fight();
    let mut b = Sim::load::<TheGame>(&a.save()).unwrap();
    hold(&mut a, "steady", 1);
    b.step(2);
    let mut offset = 0f32;
    for _ in 0..2 {
        for s in [&mut a, &mut b] {
            until(s, Beat::Tired);
            hold(s, "cast", 1);
            until(s, Beat::Open);
            hold(s, "strike", 1);
        }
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
            offset =
                offset.max((u.camera().pose.translation - v.camera().pose.translation).length());
        }
    }
    assert!(offset > 0.1 && offset < 4.7);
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
