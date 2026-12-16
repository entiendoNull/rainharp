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

#[test]
fn the_native_keys_and_mouse_play_the_entire_encounter() {
    use exact_game_native::{held, Command, Options, Start};
    use rainharp::{
        quest::{Action, Stage},
        sound,
    };
    let options = Options::<TheGame> {
        title: "Patrol",
        start: Start::new(IDENTITY, Args::default()).seed(SEED),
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
    let mut keys = held::script(include_str!("quest.input"))
        .unwrap()
        .into_iter()
        .peekable();
    let mut orbit = 0.0f32;
    let mut before = None;
    let mut hits = 0;
    for t in 0..2780 {
        while let Some((_, line)) = keys.next_if(|(at, _)| *at == t) {
            let held::Line::Event(event) = line else {
                unreachable!()
            };
            game.apply(event).unwrap();
            game.follow().unwrap();
        }
        game.session.advance(1).unwrap();
        let s = state(game.sim());
        let q = s.quest;
        let h = s.pack.hunters;
        if let Some(p) = before {
            let d: exact_game_core::math::Vec3 = s.position - p;
            assert!(d.length() < 0.3, "jump on tick {t}");
        }
        before = Some(s.position);
        if q.cutting() && q.frame == q.contact_frame() {
            hits += 1;
        }
        orbit = orbit.max(q.orbit);
        match t {
            60 => assert_eq!(q.stage, Stage::Explore),
            780 => assert!(s.rowan.mounted && s.seated() < 0.75),
            960 => assert!(s.rowan.mounted && s.seated() == 1.),
            2040 => assert!(s.rowan.seat > 0 && !s.rowan.mounted),
            2132 => assert!(!s.riding() && q.fighting() && q.aimed && q.selected == 1),
            2150 => assert!(!q.aimed && q.shield == 0 && q.mana == 100.),
            2170 => assert!(q.aimed && q.selected == 3 && h[0].alert > 0 && h[1].alert > 0),
            2198 => assert!(q.spell == 3 && q.action == Action::Draw && q.reuse[2] > 0 && !q.aimed),
            2240 => assert!(
                q.shield > 0
                    && h[0].hp == 1
                    && h[1].hp == 3
                    && (s.rowan.at - s.position).length() > 6.
            ),
            2310 => assert!(q.spell == 1 && q.action == Action::Draw && q.reuse[0] > 0),
            2380 => {
                assert!(q.fighting() && sound::music(&s)[4] > 0.3 && !h[0].alive() && h[1].alive())
            }
            2480 => assert_eq!(q.action, Action::Finish),
            2559 => assert!(q.heal > 0 && q.reuse[3] > 0 && !h[0].alive() && !h[1].alive()),
            2779 => assert!(
                q.stage == Stage::Explore
                    && sound::music(&s)[2] > 0.23
                    && sound::music(&s)[4] == 0.
            ),
            _ => {}
        }
    }
    assert!(orbit > 0.4 && hits >= 3);
}
