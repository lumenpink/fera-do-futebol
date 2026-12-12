//! Replay headless de salto, pulo duplo, carrinho e parede (ticket #4).

use fera_core::{Event, IntentState, Level, Segment, Surface, Vec2, World};

fn seg(ax: f32, ay: f32, bx: f32, by: f32) -> Segment {
    Segment {
        a: Vec2::new(ax, ay),
        b: Vec2::new(bx, by),
        surface: Surface::Ground,
    }
}

fn flat() -> World {
    World::new(Level {
        segments: vec![seg(-200.0, 600.0, 4000.0, 600.0)],
        spawn: Vec2::new(200.0, 600.0),
        ball_spawner: None,
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    })
}

fn settle(world: &mut World) {
    for _ in 0..10 {
        world.step(IntentState::default());
    }
    assert!(world.player().grounded);
}

fn jump_press() -> IntentState {
    IntentState {
        jump_pressed: true,
        jump_held: true,
        ..Default::default()
    }
}

#[test]
fn salto_sobe_cerca_de_128_px_e_pousa() {
    let mut world = flat();
    settle(&mut world);
    let start_y = world.player().pos.y;
    let mut min_y = start_y;
    world.step(jump_press());
    for _ in 0..240 {
        world.step(IntentState {
            jump_held: true,
            ..Default::default()
        });
        min_y = min_y.min(world.player().pos.y);
    }
    let height = start_y - min_y;
    assert!((110.0..=145.0).contains(&height), "altura {height}");
    assert!(world.player().grounded, "deveria ter pousado");
}

#[test]
fn soltar_o_botao_corta_a_subida() {
    let mut world = flat();
    settle(&mut world);
    let start_y = world.player().pos.y;
    let mut min_y = start_y;
    world.step(jump_press());
    for _ in 0..240 {
        world.step(IntentState::default()); // soltou na hora
        min_y = min_y.min(world.player().pos.y);
    }
    assert!(start_y - min_y < 90.0, "salto curto: {}", start_y - min_y);
}

#[test]
fn pulo_duplo_so_uma_vez_por_saida_do_chao() {
    let mut world = flat();
    settle(&mut world);
    world.step(jump_press());
    for _ in 0..30 {
        world.step(IntentState {
            jump_held: true,
            ..Default::default()
        });
    }
    let events: Vec<Event> = world.step(jump_press()).to_vec();
    assert!(events.contains(&Event::DoubleJumped));
    assert!(world.player().vel.y < -400.0);
    for _ in 0..10 {
        world.step(IntentState {
            jump_held: true,
            ..Default::default()
        });
    }
    let events: Vec<Event> = world.step(jump_press()).to_vec();
    assert!(
        !events.contains(&Event::DoubleJumped),
        "segundo pulo duplo nao pode"
    );
}

#[test]
fn coyote_time_permite_saltar_logo_apos_a_borda() {
    let mut world = World::new(Level {
        segments: vec![seg(-200.0, 600.0, 800.0, 600.0)],
        spawn: Vec2::new(200.0, 600.0),
        ball_spawner: None,
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    });
    settle(&mut world);
    let right = IntentState {
        move_x: 1.0,
        ..Default::default()
    };
    while world.player().grounded {
        world.step(right);
    }
    for _ in 0..6 {
        world.step(right); // 50 ms no ar, dentro do coyote
    }
    let events: Vec<Event> = world
        .step(IntentState {
            move_x: 1.0,
            ..jump_press()
        })
        .to_vec();
    assert!(events.contains(&Event::Jumped), "coyote deveria valer");
    assert!(world.player().vel.y < -400.0);
}

#[test]
fn jump_buffer_salta_ao_pousar() {
    let mut world = flat();
    settle(&mut world);
    world.step(jump_press());
    // Espera cair perto do chao e aperta um pouco antes de pousar.
    let mut pressed = false;
    let mut jumped_again = false;
    for _ in 0..240 {
        let falling_near = !world.player().grounded
            && world.player().vel.y > 300.0
            && world.player().pos.y > 560.0;
        let intent = if falling_near && !pressed {
            pressed = true;
            jump_press()
        } else {
            IntentState {
                jump_held: pressed,
                ..Default::default()
            }
        };
        let events: Vec<Event> = world.step(intent).to_vec();
        if pressed && events.contains(&Event::Jumped) {
            jumped_again = true;
            break;
        }
    }
    assert!(pressed && jumped_again, "buffer deveria disparar no pouso");
}

#[test]
fn carrinho_passa_sob_teto_baixo_e_levanta_depois() {
    let mut world = World::new(Level {
        segments: vec![
            seg(-200.0, 600.0, 4000.0, 600.0),
            seg(900.0, 560.0, 1500.0, 560.0), // teto a 40 px do chao
        ],
        spawn: Vec2::new(200.0, 600.0),
        ball_spawner: None,
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    });
    settle(&mut world);
    let slide_right = IntentState {
        move_x: 1.0,
        slide_held: true,
        ..Default::default()
    };
    let mut height_under_ceiling = 0.0;
    for _ in 0..600 {
        world.step(slide_right);
        if (1000.0..1400.0).contains(&world.player().pos.x) {
            height_under_ceiling = world.player().height;
        }
        if world.player().pos.x > 1700.0 {
            break;
        }
    }
    assert_eq!(height_under_ceiling, 32.0);
    assert!(world.player().pos.x > 1700.0, "atravessou o tunel");
    // Solta o carrinho fora do tunel: levanta.
    for _ in 0..10 {
        world.step(IntentState {
            move_x: 1.0,
            ..Default::default()
        });
    }
    assert_eq!(world.player().height, 64.0);
}

#[test]
fn wall_jump_empurra_para_longe_da_parede() {
    let mut world = World::new(Level {
        segments: vec![
            seg(-200.0, 600.0, 2000.0, 600.0),
            seg(1000.0, 600.0, 1000.0, 100.0),
        ],
        spawn: Vec2::new(700.0, 600.0),
        ball_spawner: None,
        checkpoint: None,
        cones: Vec::new(),
        defender: None,
        kick_switch: None,
        gate: None,
        trophies: Vec::new(),
        goal: None,
    });
    settle(&mut world);
    let right = IntentState {
        move_x: 1.0,
        ..Default::default()
    };
    for _ in 0..60 {
        world.step(right);
    }
    world.step(IntentState {
        move_x: 1.0,
        ..jump_press()
    });
    // Sobe encostado na parede e salta de novo contra ela.
    let mut wall_jumped = false;
    for _ in 0..120 {
        let intent = if world.player().pos.x > 960.0 && !world.player().grounded {
            IntentState {
                move_x: 1.0,
                ..jump_press()
            }
        } else {
            IntentState {
                move_x: 1.0,
                jump_held: true,
                ..Default::default()
            }
        };
        let events: Vec<Event> = world.step(intent).to_vec();
        if events.contains(&Event::WallJumped) {
            wall_jumped = true;
            break;
        }
    }
    assert!(wall_jumped, "wall jump deveria disparar");
    assert!(world.player().vel.x < -200.0, "empurrao para a esquerda");
    assert!(world.player().vel.y < -400.0);
}

#[test]
fn wall_jump_com_toque_sobe_a_parede_do_greybox() {
    // Playtest 2026-12-11: tocar Espaco no quique nao pode perder altura.
    let mut world = World::new(Level::greybox());
    let mut reached_top = false;
    let mut hold_ticks: u32 = 0;
    for _ in 0..120 * 20 {
        let player = world.player();
        let ground_press = player.grounded && player.pos.x > 3650.0 && player.pos.x < 3900.0;
        let wall_press = !player.grounded && player.pos.x > 3870.0 && player.vel.y > 100.0;
        if ground_press {
            hold_ticks = 36; // salto inicial segurado, como jogando
        }
        let held = hold_ticks > 0;
        hold_ticks = hold_ticks.saturating_sub(1);
        world.step(IntentState {
            move_x: 1.0,
            jump_pressed: ground_press || wall_press,
            jump_held: held || wall_press, // quique e toque: solta depois
            ..Default::default()
        });
        let player = world.player();
        reached_top |= player.pos.x > 3950.0 && player.pos.y < 420.0;
    }
    assert!(reached_top, "toques no wall-jump deveriam alcancar o plato");
}

#[test]
fn segurar_pulo_na_parede_escala_chutando() {
    // Fancy Pants Adventures: segurar o pulo encostado na parede escala
    // chutando, subindo antes de a gravidade vencer. Sem nenhum toque
    // extra de wall-jump, so segurar, ele alcanca o plato da parede.
    let mut world = World::new(Level::greybox());
    let mut reached_top = false;
    let mut holding = false;
    for _ in 0..120 * 20 {
        let player = world.player();
        let ground_press = player.grounded && player.pos.x > 3650.0 && player.pos.x < 3900.0;
        if ground_press {
            holding = true;
        }
        world.step(IntentState {
            move_x: 1.0,
            jump_pressed: ground_press,
            jump_held: holding,
            ..Default::default()
        });
        let player = world.player();
        reached_top |= player.pos.x > 3950.0 && player.pos.y < 420.0;
    }
    assert!(reached_top, "segurar o pulo devia escalar ate o plato");
}
