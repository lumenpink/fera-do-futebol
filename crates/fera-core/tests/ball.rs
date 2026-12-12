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
fn virar_de_direcao_deixa_bola_rolando_ate_parar() {
    let mut world = World::new(Level::greybox());
    let right = IntentState {
        move_x: 1.0,
        ..Default::default()
    };
    run(&mut world, right, 120);
    assert!(world.has_ball(), "conduzindo correndo");
    let turn_x = world.ball().pos.x;
    // Vira para a esquerda: a bola segue rolando para a direita um tempo.
    run(
        &mut world,
        IntentState {
            move_x: -1.0,
            ..Default::default()
        },
        30,
    );
    assert!(
        world.ball().pos.x > turn_x + 20.0,
        "bola continua com a inercia: {} -> {}",
        turn_x,
        world.ball().pos.x
    );
    assert!(!world.has_ball(), "bola ficou para tras");
    // E eventualmente para sozinha.
    run(&mut world, IntentState::default(), 120 * 4);
    assert!(
        world.ball().vel.length() < 30.0,
        "bola para: {:?}",
        world.ball().vel
    );
}

#[test]
fn bola_chutada_quica_e_e_coletada_correndo() {
    let mut world = World::new(Level::greybox());
    run(&mut world, IntentState::default(), 10);
    world.step(IntentState {
        kick_pressed: true,
        ..Default::default()
    });
    let mut min_ball_y = f32::MAX;
    let mut collected = false;
    for _ in 0..120 * 8 {
        world.step(IntentState {
            move_x: 1.0,
            ..Default::default()
        });
        min_ball_y = min_ball_y.min(world.ball().pos.y);
        collected |= world.has_ball();
    }
    assert!(min_ball_y < 560.0, "bola deveria voar/quicar: {min_ball_y}");
    assert!(collected, "correndo atras deveria coletar a bola");
}

#[test]
fn spawner_repoe_bola_perdida_no_abismo() {
    let level = fera_core::Level {
        segments: vec![fera_core::Segment {
            a: fera_core::Vec2::new(-200.0, 300.0),
            b: fera_core::Vec2::new(600.0, 300.0),
            surface: fera_core::Surface::Ground,
        }],
        spawn: fera_core::Vec2::new(100.0, 300.0),
        ball_spawner: Some(fera_core::Vec2::new(200.0, 300.0)),
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    };
    let mut world = World::new(level);
    run(&mut world, IntentState::default(), 10);
    world.step(IntentState {
        kick_pressed: true,
        ..Default::default()
    });
    let mut respawned = false;
    for _ in 0..120 * 6 {
        world.step(IntentState::default());
        respawned |=
            world.ball().state == BallState::Free && (world.ball().pos.x - 200.0).abs() < 60.0;
    }
    assert!(respawned, "spawner deveria repor a bola perdida");
}

#[test]
fn pular_com_bola_da_chapeu_e_sobe_junto() {
    let mut world = World::new(Level::greybox());
    run(&mut world, IntentState::default(), 10);
    assert!(world.has_ball());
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
        25,
    );
    assert!(
        world.ball().pos.y < 480.0,
        "bola sobe junto no chapeu: {:?}",
        world.ball().pos
    );
    // Voleio no ar com a bola perto.
    world.step(IntentState {
        kick_pressed: true,
        ..Default::default()
    });
    assert!(world.ball().vel.x > 500.0, "voleio: {:?}", world.ball().vel);
}

#[test]
fn passe_de_carrinho_para_perto() {
    let mut world = World::new(Level::greybox());
    let right = IntentState {
        move_x: 1.0,
        ..Default::default()
    };
    run(&mut world, right, 60);
    let start_x = world.ball().pos.x;
    world.step(IntentState {
        move_x: 1.0,
        slide_held: true,
        ..Default::default()
    });
    run(&mut world, IntentState::default(), 120 * 4);
    assert!(
        world.ball().pos.x - start_x < 650.0,
        "passe nao pode sair do cenario: {} -> {}",
        start_x,
        world.ball().pos.x
    );
}
