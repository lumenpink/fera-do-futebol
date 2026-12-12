//! Coracoes, checkpoint e Continue (ticket #15).

use fera_core::{IntentState, Level, Segment, Surface, Vec2, World};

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
    }
}

fn run(world: &mut World, intent: IntentState, ticks: u32) {
    for _ in 0..ticks {
        world.step(intent);
    }
}

#[test]
fn cair_no_abismo_custa_coracao_e_volta_ao_spawn() {
    let mut world = World::new(pit_level());
    assert_eq!(world.hearts(), 3);
    run(
        &mut world,
        IntentState {
            move_x: -1.0,
            ..Default::default()
        },
        120 * 4,
    );
    assert_eq!(world.hearts(), 2);
    assert!(world.player().pos.y < 400.0);
}

#[test]
fn checkpoint_grava_retorno_e_continue_restaura_coracoes() {
    let mut world = World::new(pit_level());
    // Passa pelo checkpoint e cai no abismo da direita tres vezes.
    for _ in 0..3 {
        run(
            &mut world,
            IntentState {
                move_x: 1.0,
                ..Default::default()
            },
            120 * 4,
        );
    }
    assert_eq!(world.hearts(), 3, "Continue restaura os coracoes");
    assert!(
        (world.player().pos.x - 400.0).abs() < 120.0,
        "Continue volta ao checkpoint: {:?}",
        world.player().pos
    );
    assert!(world.has_ball());
}
