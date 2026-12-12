//! Replay headless do movimento básico: corrida, embalo e snap (ticket #3).

use fera_core::{IntentState, Level, Segment, Surface, Vec2, World};

fn seg(ax: f32, ay: f32, bx: f32, by: f32) -> Segment {
    Segment {
        a: Vec2::new(ax, ay),
        b: Vec2::new(bx, by),
        surface: Surface::Ground,
    }
}

fn run(world: &mut World, intent: IntentState, ticks: u32) {
    for _ in 0..ticks {
        world.step(intent);
    }
}

fn right() -> IntentState {
    IntentState {
        move_x: 1.0,
        ..Default::default()
    }
}

#[test]
fn corrida_no_plano_tende_a_v_base_sem_passar() {
    let level = Level {
        segments: vec![seg(-200.0, 600.0, 4000.0, 600.0)],
        spawn: Vec2::new(100.0, 600.0),
        ball_spawner: None,
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    };
    let mut world = World::new(level);
    run(&mut world, right(), 240); // 2 s
    let speed = world.player().vel.length();
    assert!(world.player().grounded);
    assert!(speed > 330.0, "velocidade baixa demais: {speed}");
    assert!(speed <= 365.0, "input sozinho nao passa de v_base: {speed}");
}

#[test]
fn descida_ganha_embalo_alem_de_v_base() {
    // Plano curto, descida de ~26 graus e plano longo no fundo.
    let level = Level {
        segments: vec![
            seg(-200.0, 300.0, 300.0, 300.0),
            seg(300.0, 300.0, 1100.0, 700.0),
            seg(1100.0, 700.0, 4000.0, 700.0),
        ],
        spawn: Vec2::new(100.0, 300.0),
        ball_spawner: None,
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    };
    let mut world = World::new(level);
    let mut max_speed = 0.0f32;
    for _ in 0..480 {
        world.step(right());
        max_speed = max_speed.max(world.player().vel.length());
    }
    assert!(
        max_speed > 500.0,
        "descida deveria embalar alem de 500 px/s, max foi {max_speed}"
    );
    assert!(max_speed <= 655.0, "v_max respeitado: {max_speed}");
}

#[test]
fn vertice_convexo_em_descida_nao_descola() {
    // Descida que quebra para um plano: sem snap, o Pedro decolaria no vertice.
    let level = Level {
        segments: vec![
            seg(-200.0, 200.0, 200.0, 200.0),
            seg(200.0, 200.0, 800.0, 500.0),
            seg(800.0, 500.0, 3000.0, 500.0),
        ],
        spawn: Vec2::new(50.0, 200.0),
        ball_spawner: None,
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    };
    let mut world = World::new(level);
    let mut airborne_ticks = 0;
    for _ in 0..360 {
        world.step(right());
        if world.player().pos.x > 250.0 && !world.player().grounded {
            airborne_ticks += 1;
        }
    }
    assert_eq!(airborne_ticks, 0, "snap deve manter o Pedro no chao");
}

#[test]
fn parede_a_v_max_nao_sofre_tunneling() {
    let level = Level {
        segments: vec![
            seg(-200.0, 600.0, 2000.0, 600.0),
            seg(1200.0, 600.0, 1200.0, 300.0),
        ],
        spawn: Vec2::new(100.0, 600.0),
        ball_spawner: None,
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    };
    let mut world = World::new(level);
    // Embala artificialmente ate perto de v_max e corre contra a parede.
    run(&mut world, right(), 120);
    for _ in 0..480 {
        world.step(right());
        assert!(
            world.player().pos.x < 1200.0,
            "atravessou a parede: x={}",
            world.player().pos.x
        );
    }
}

#[test]
fn sem_input_excesso_de_embalo_decai_e_para() {
    let level = Level {
        segments: vec![
            seg(-200.0, 300.0, 300.0, 300.0),
            seg(300.0, 300.0, 1100.0, 700.0),
            seg(1100.0, 700.0, 6000.0, 700.0),
        ],
        spawn: Vec2::new(100.0, 300.0),
        ball_spawner: None,
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    };
    let mut world = World::new(level);
    run(&mut world, right(), 300); // desce embalado
    assert!(world.player().vel.length() > 400.0);
    run(&mut world, IntentState::default(), 600); // 5 s sem input
    assert!(
        world.player().vel.length() < 20.0,
        "deveria ter parado: {}",
        world.player().vel.length()
    );
}

#[test]
fn greybox_correndo_sobe_o_half_pipe_ate_o_plato() {
    // Playtest 2026-12-11: o topo do half-pipe nao pode virar parede.
    let mut world = World::new(Level::greybox());
    let mut reached_plateau = false;
    for _ in 0..120 * 10 {
        world.step(right());
        let pos = world.player().pos;
        reached_plateau |= pos.x > 2750.0 && pos.y < 520.0;
    }
    assert!(reached_plateau, "nunca alcancou o plato do half-pipe");
}

#[test]
fn cair_para_fora_da_pista_respawna_no_spawn() {
    let level = Level {
        segments: vec![seg(-200.0, 300.0, 400.0, 300.0)],
        spawn: Vec2::new(100.0, 300.0),
        ball_spawner: None,
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    };
    let mut world = World::new(level);
    let mut respawned = false;
    for _ in 0..120 * 5 {
        let events = world.step(right()).to_vec();
        respawned |= events.contains(&fera_core::Event::Respawned);
    }
    assert!(respawned, "deveria respawnar ao cair fora da pista");
    assert!(world.player().pos.y < 600.0, "nao pode cair para sempre");
}
