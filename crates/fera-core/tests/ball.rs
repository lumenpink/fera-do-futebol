//! Replay da bola: posse, chute, passe e perda (ticket #13).

use fera_core::{BallState, IntentState, Level, World};

fn run(world: &mut World, intent: IntentState, ticks: u32) {
    for _ in 0..ticks {
        world.step(intent);
    }
}

#[test]
fn comeca_com_posse_e_chuta_para_frente() {
    let mut world = World::new(Level::greybox());
    run(&mut world, IntentState::default(), 10);
    assert!(world.has_ball());
    assert_eq!(world.ball().state, BallState::Dribbling);
    world.step(IntentState {
        kick_pressed: true,
        ..Default::default()
    });
    assert!(!world.has_ball());
    assert_eq!(world.ball().state, BallState::Kicked);
    assert!(
        world.ball().vel.x > 700.0,
        "chute rasante: {:?}",
        world.ball().vel
    );
}

#[test]
fn carrinho_com_bola_vira_passe() {
    let mut world = World::new(Level::greybox());
    let right = IntentState {
        move_x: 1.0,
        ..Default::default()
    };
    run(&mut world, right, 60);
    world.step(IntentState {
        move_x: 1.0,
        slide_held: true,
        ..Default::default()
    });
    assert!(!world.has_ball(), "passe de carrinho solta a bola");
    assert!(world.ball().vel.x > 300.0);
}

#[test]
fn pulo_mantem_posse() {
    let mut world = World::new(Level::greybox());
    run(&mut world, IntentState::default(), 10);
    world.step(IntentState {
        jump_pressed: true,
        jump_held: true,
        ..Default::default()
    });
    run(
        &mut world,
        IntentState {
            jump_held: true,
            ..Default::default()
        },
        30,
    );
    assert!(world.has_ball(), "pulo simples nao solta a bola");
}
