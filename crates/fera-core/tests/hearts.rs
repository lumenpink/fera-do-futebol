//! Coracoes, checkpoint e Continue (ticket #15).

use fera_core::{Event, IntentState, Level, Segment, Surface, Vec2, World};

fn pit_level() -> Level {
    Level {
        segments: vec![Segment {
            a: Vec2::new(-200.0, 300.0),
            b: Vec2::new(600.0, 300.0),
            surface: Surface::Ground,
        }],
        spawn: Vec2::new(100.0, 300.0),
        ball_spawner: None,
        checkpoint: Some(Vec2::new(400.0, 300.0)),
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    }
}

/// Corre numa direção até o primeiro dano (queda no abismo).
fn run_until_hurt(world: &mut World, move_x: f32) {
    for _ in 0..120 * 6 {
        let events = world
            .step(IntentState {
                move_x,
                ..Default::default()
            })
            .to_vec();
        if events.iter().any(|e| matches!(e, Event::Hurt { .. })) {
            return;
        }
    }
    panic!("deveria ter caido no abismo");
}

#[test]
fn cair_no_abismo_custa_coracao_e_volta_ao_spawn() {
    let mut world = World::new(pit_level());
    assert_eq!(world.hearts(), 3);
    run_until_hurt(&mut world, -1.0);
    assert_eq!(world.hearts(), 2);
    assert!(world.player().pos.y < 400.0);
}

#[test]
fn checkpoint_grava_retorno_e_continue_restaura_coracoes() {
    let mut world = World::new(pit_level());
    for _ in 0..3 {
        run_until_hurt(&mut world, 1.0);
    }
    assert_eq!(world.hearts(), 3, "Continue restaura os coracoes");
    assert!(
        (world.player().pos.x - 400.0).abs() < 120.0,
        "Continue volta ao checkpoint: {:?}",
        world.player().pos
    );
    assert!(world.has_ball());
}
