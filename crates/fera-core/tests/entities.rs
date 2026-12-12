//! Cones, zagueiro, switch e portao (ticket #16).

use fera_core::{IntentState, Level, Segment, Surface, Vec2, World};

fn seg(ax: f32, ay: f32, bx: f32, by: f32) -> Segment {
    Segment {
        a: Vec2::new(ax, ay),
        b: Vec2::new(bx, by),
        surface: Surface::Ground,
    }
}

fn level() -> Level {
    Level {
        segments: vec![seg(-200.0, 300.0, 3000.0, 300.0)],
        spawn: Vec2::new(100.0, 300.0),
        ball_spawner: None,
        checkpoint: None,
        cones: vec![Vec2::new(500.0, 300.0)],
        defender: Some((Vec2::new(900.0, 300.0), 120.0)),
        kick_switch: Some(Vec2::new(1400.0, 280.0)),
        gate: Some(seg(1700.0, 300.0, 1700.0, 100.0)),
        trophies: Vec::new(),
        goal: None,
    }
}

#[test]
fn cone_nao_cai_conduzindo_so_com_chute() {
    let mut world = World::new(level());
    let mut slowed = false;
    for _ in 0..120 * 2 {
        world.step(IntentState {
            move_x: 1.0,
            ..Default::default()
        });
        if world.cones()[0].knocked && world.player().vel.x < 200.0 {
            slowed = true;
        }
    }
    assert!(!world.cones()[0].knocked, "conduzindo nao derruba cone");
    let _ = slowed;
    assert_eq!(world.hearts(), 3, "cone nao tira coracao");
}

#[test]
fn bola_chutada_desmonta_zagueiro_e_abre_portao() {
    let mut world = World::new(level());
    for _ in 0..10 {
        world.step(IntentState::default());
    }
    // Chuta de longe: a bola derruba o cone, desmonta o zagueiro e
    // acerta o switch abrindo o portao.
    world.step(IntentState {
        kick_pressed: true,
        ..Default::default()
    });
    for _ in 0..120 * 4 {
        world.step(IntentState::default());
    }
    assert!(world.cones()[0].knocked, "bola derruba cone");
    assert!(!world.defender().alive, "bola desmonta zagueiro");
    assert!(world.gate_open(), "switch abre o portao");
}
