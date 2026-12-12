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

#[test]
fn sobe_a_parede_levando_a_bola() {
    let level = Level::parse(
        "spawn 200 600\nsegment -200 600 600 600 ground\nsegment 600 600 600 220 ground\nsegment 600 220 1400 220 ground\n",
    )
    .expect("fase valida");
    let mut world = World::new(level);
    let mut holding = false;
    let mut ball_on_top = false;
    for _ in 0..120 * 10 {
        let player = world.player();
        let ground_press = player.grounded && player.pos.x > 500.0 && player.pos.x < 600.0;
        if ground_press {
            holding = true;
        }
        world.step(IntentState {
            move_x: 1.0,
            jump_pressed: ground_press,
            jump_held: holding,
            ..Default::default()
        });
        let ball = world.ball();
        ball_on_top |= ball.pos.x > 620.0 && ball.pos.y < 300.0;
    }
    assert!(ball_on_top, "bola devia subir a parede junto");
}

#[test]
fn chute_carregado_segurando_j() {
    // Toque rapido: chute normal. Segurar: carrega e solta bem mais forte.
    let mut tap = World::new(Level::greybox());
    run(&mut tap, IntentState::default(), 10);
    tap.step(IntentState {
        kick_pressed: true,
        kick_held: true,
        ..Default::default()
    });
    tap.step(IntentState::default());
    let tap_speed = tap.ball().vel.x;
    assert!(
        (800.0..1000.0).contains(&tap_speed),
        "toque normal: {tap_speed}"
    );

    let mut charged = World::new(Level::greybox());
    run(&mut charged, IntentState::default(), 10);
    charged.step(IntentState {
        kick_pressed: true,
        kick_held: true,
        ..Default::default()
    });
    for _ in 0..72 {
        charged.step(IntentState {
            kick_held: true,
            ..Default::default()
        });
    }
    assert!(charged.kick_charge() > 0.5, "carga visivel para o HUD");
    charged.step(IntentState::default());
    assert!(
        charged.ball().vel.x > 1250.0,
        "carregado: {}",
        charged.ball().vel.x
    );
}

#[test]
fn puxada_vira_a_bola_junto_com_o_personagem() {
    // Manual, nao automatico: correndo para a direita, vira para a
    // esquerda e toca J com a bola atras: ela e puxada para o novo lado.
    let mut world = World::new(Level::greybox());
    run(&mut world, IntentState::default(), 10);
    run(
        &mut world,
        IntentState {
            move_x: 1.0,
            ..Default::default()
        },
        110,
    );
    // Vira e puxa.
    world.step(IntentState {
        move_x: -1.0,
        kick_pressed: true,
        ..Default::default()
    });
    assert!(
        (-650.0..-350.0).contains(&world.ball().vel.x),
        "puxada controlada: {:?}",
        world.ball().vel
    );
    run(
        &mut world,
        IntentState {
            move_x: -1.0,
            ..Default::default()
        },
        40,
    );
    assert!(
        world.ball().pos.x < world.player().pos.x + 40.0,
        "bola acompanha o novo sentido"
    );
}

#[test]
fn cabecada_no_pulo_manda_a_bola_para_frente() {
    let mut world = World::new(Level::greybox());
    run(&mut world, IntentState::default(), 10);
    // Chapeu: pula com a bola, ela sobe e cai na cabeca.
    world.step(IntentState {
        move_x: 1.0,
        jump_pressed: true,
        jump_held: true,
        ..Default::default()
    });
    let mut headed = false;
    for _ in 0..120 * 2 {
        let events = world
            .step(IntentState {
                move_x: 1.0,
                jump_held: true,
                ..Default::default()
            })
            .to_vec();
        headed |= events.iter().any(|e| matches!(e, fera_core::Event::Headed));
    }
    assert!(headed, "bola caindo na cabeca vira cabecada");
}

#[test]
fn bicicleta_na_cambalhota_chuta_forte() {
    let mut world = World::new(Level::greybox());
    run(&mut world, IntentState::default(), 10);
    world.step(IntentState {
        move_x: 1.0,
        jump_pressed: true,
        jump_held: true,
        ..Default::default()
    });
    run(
        &mut world,
        IntentState {
            move_x: 1.0,
            jump_held: true,
            ..Default::default()
        },
        20,
    );
    // Cambalhota e chute no meio dela.
    world.step(IntentState {
        move_x: 1.0,
        jump_pressed: true,
        jump_held: true,
        ..Default::default()
    });
    world.step(IntentState {
        move_x: 1.0,
        kick_pressed: true,
        ..Default::default()
    });
    assert!(
        world.ball().vel.x > 1050.0,
        "bicicleta forte: {:?}",
        world.ball().vel
    );
}

#[test]
fn conducao_firme_nao_perde_a_bola_correndo() {
    let level = Level::parse(
        "spawn 120 560\nsegment -200 560 700 560 ground\nsegment 700 560 1400 900 ground\nsegment 1400 900 3000 900 ground\n",
    )
    .expect("fase valida");
    let mut world = World::new(level);
    run(&mut world, IntentState::default(), 10);
    let mut max_gap = 0.0f32;
    for _ in 0..120 * 4 {
        world.step(IntentState {
            move_x: 1.0,
            ..Default::default()
        });
        let gap = (world.ball().pos - world.player().pos).length();
        max_gap = max_gap.max(gap);
    }
    assert!(max_gap < 130.0, "bola nao foge conduzindo: gap {max_gap}");
}
