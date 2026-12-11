//! Shell macroquad do Fera do Futebol: janela, render greybox, câmera e
//! teclado. Toda a lógica de jogo vive no `fera-core` (`ADR-001`).

use fera_core::{Event, IntentState, Level, Vec2, World, TICK_DT};
use macroquad::prelude::*;

const PAPER: Color = Color::new(0.968, 0.961, 0.933, 1.0);
const PAUTA: Color = Color::new(0.722, 0.816, 0.910, 1.0);
const MARGEM: Color = Color::new(0.886, 0.541, 0.541, 1.0);
const INK: Color = Color::new(0.110, 0.118, 0.149, 1.0);
const HAIR: Color = Color::new(0.949, 0.710, 0.020, 1.0);
const SHIRT: Color = Color::new(0.902, 0.224, 0.275, 1.0);
const SHORTS: Color = Color::new(0.114, 0.208, 0.341, 1.0);

#[derive(Debug, Clone, Copy, Default)]
#[allow(clippy::struct_excessive_bools)] // espelho do IntentState
struct Keys {
    left: bool,
    right: bool,
    jump_pressed: bool,
    jump_held: bool,
    slide: bool,
    kick_pressed: bool,
}

fn intent_from_keys(keys: Keys) -> IntentState {
    IntentState {
        move_x: f32::from(keys.right) - f32::from(keys.left),
        jump_pressed: keys.jump_pressed,
        jump_held: keys.jump_held,
        slide_held: keys.slide,
        kick_pressed: keys.kick_pressed,
        aim_y: 0.0,
        active_device: fera_core::ActiveDevice::Keyboard,
    }
}

/// Alvo da câmera: posição do Pedro com lookahead pela velocidade,
/// preso aos limites da pista greybox.
fn camera_target(pos: Vec2, vel: Vec2) -> Vec2 {
    Vec2::new(
        (pos.x + vel.x * 0.35).clamp(0.0, 6200.0),
        (pos.y + vel.y * 0.15 - 80.0).clamp(0.0, 1000.0),
    )
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Fera do Futebol".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

struct Shell {
    world: World,
    prev_pos: Vec2,
    accumulator: f32,
    camera: Vec2,
    run_phase: f32,
    flip_angle: f32,
    flipping: bool,
}

impl Shell {
    fn new() -> Self {
        let world = World::new(Level::greybox());
        let spawn = world.player().pos;
        Self {
            world,
            prev_pos: spawn,
            accumulator: 0.0,
            camera: camera_target(spawn, Vec2::ZERO),
            run_phase: 0.0,
            flip_angle: 0.0,
            flipping: false,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut shell = Shell::new();
    loop {
        if is_key_pressed(KeyCode::R) {
            shell.reset();
        }
        let keys = Keys {
            left: is_key_down(KeyCode::Left) || is_key_down(KeyCode::A),
            right: is_key_down(KeyCode::Right) || is_key_down(KeyCode::D),
            jump_pressed: is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::W)
                || is_key_pressed(KeyCode::Up),
            jump_held: is_key_down(KeyCode::Space)
                || is_key_down(KeyCode::W)
                || is_key_down(KeyCode::Up),
            slide: is_key_down(KeyCode::S) || is_key_down(KeyCode::Down),
            kick_pressed: is_key_pressed(KeyCode::J) || is_key_pressed(KeyCode::X),
        };
        let intent = intent_from_keys(keys);

        shell.accumulator = (shell.accumulator + get_frame_time()).min(0.25);
        let mut first_tick = true;
        while shell.accumulator >= TICK_DT {
            shell.prev_pos = shell.world.player().pos;
            // Borda de subida só no primeiro tick do frame.
            let tick_intent = if first_tick {
                intent
            } else {
                IntentState {
                    jump_pressed: false,
                    kick_pressed: false,
                    ..intent
                }
            };
            first_tick = false;
            let events: Vec<Event> = shell.world.step(tick_intent).to_vec();
            for event in events {
                if event == Event::DoubleJumped {
                    shell.flipping = true;
                    shell.flip_angle = 0.0;
                }
                if matches!(event, Event::Landed { .. }) {
                    shell.flipping = false;
                    shell.flip_angle = 0.0;
                }
            }
            shell.accumulator -= TICK_DT;
        }

        let player = *shell.world.player();
        let alpha = shell.accumulator / TICK_DT;
        let render_pos = shell.prev_pos + (player.pos - shell.prev_pos) * alpha;
        if player.grounded {
            shell.run_phase += player.vel.length() * get_frame_time() * 0.045;
        }
        if shell.flipping {
            shell.flip_angle -= get_frame_time() * 9.0 * player.facing;
        }

        let target = camera_target(render_pos, player.vel);
        let smoothing = 1.0 - (-6.0 * get_frame_time()).exp();
        shell.camera = shell.camera + (target - shell.camera) * smoothing;

        draw(&shell, render_pos);
        next_frame().await;
    }
}

fn draw(shell: &Shell, render_pos: Vec2) {
    clear_background(PAPER);
    let (width, height) = (screen_width(), screen_height());
    let scale = (width / 1280.0).min(height / 720.0);
    let to_screen = |p: Vec2| -> (f32, f32) {
        (
            (p.x - shell.camera.x) * scale + width / 2.0,
            (p.y - shell.camera.y) * scale + height / 2.0,
        )
    };

    // Papel pautado com paralaxe leve.
    let pauta_gap = 36.0 * scale;
    let offset_y = (-shell.camera.y * 0.3 * scale).rem_euclid(pauta_gap);
    let mut y = offset_y;
    while y < height {
        draw_line(0.0, y, width, y, 1.0, PAUTA);
        y += pauta_gap;
    }
    let margem_x = (120.0 - shell.camera.x * 0.3 * scale).rem_euclid(width);
    draw_line(margem_x, 0.0, margem_x, height, 1.5, MARGEM);

    // Terreno: a mesma polilinha da colisão, em nanquim com hachura.
    for seg in &shell.world.level().segments {
        let (ax, ay) = to_screen(seg.a);
        let (bx, by) = to_screen(seg.b);
        draw_line(ax, ay, bx, by, 4.0 * scale, INK);
        #[allow(clippy::cast_possible_truncation)]
        let steps = ((seg.b - seg.a).length() / 46.0) as i32;
        for i in 0..=steps.max(1) {
            #[allow(clippy::cast_precision_loss)]
            let t = i as f32 / steps.max(1) as f32;
            let p = seg.a + (seg.b - seg.a) * t;
            let (px, py) = to_screen(p);
            draw_line(px, py, px - 10.0 * scale, py + 16.0 * scale, 1.5, INK);
        }
    }

    draw_pedro(shell, render_pos, &to_screen, scale);

    // HUD mínima do spike.
    let player = shell.world.player();
    let speed_label = format!("{:.0} px/s", player.vel.length());
    draw_text(&speed_label, 24.0, 40.0, 34.0, INK);
    draw_text(
        "setas/AD move - espaco salta (2x = cambalhota) - S carrinho - R reinicia",
        24.0,
        height - 24.0,
        24.0,
        INK,
    );
}

fn draw_pedro(shell: &Shell, feet: Vec2, to_screen: &dyn Fn(Vec2) -> (f32, f32), scale: f32) {
    let player = shell.world.player();
    let facing = player.facing;
    let speed = player.vel.length();
    // Ponto local (x para frente, y para cima) -> mundo, com cambalhota.
    let local = |x: f32, y: f32| -> (f32, f32) {
        let (mut lx, mut ly) = (x * facing, -y);
        if shell.flipping {
            let (sin, cos) = shell.flip_angle.sin_cos();
            let cx = lx;
            lx = cx * cos - (ly + 32.0) * sin;
            ly = cx * sin + (ly + 32.0) * cos - 32.0;
        }
        to_screen(feet + Vec2::new(lx, ly))
    };
    let line = |a: (f32, f32), b: (f32, f32), thick: f32, color: Color| {
        draw_line(a.0, a.1, b.0, b.1, thick * scale, color);
    };

    if player.sliding {
        // Carrinho: corpo deitado, pernas esticadas para frente.
        let hip = local(-6.0, 14.0);
        let shoulder = local(-30.0, 26.0);
        let head = local(-40.0, 34.0);
        line(hip, shoulder, 7.0, SHIRT);
        line(hip, local(34.0, 6.0), 6.0, SHORTS);
        line(hip, local(26.0, 16.0), 6.0, INK);
        line(shoulder, local(-16.0, 6.0), 5.0, INK);
        draw_circle(head.0, head.1, 11.0 * scale, PAPER);
        draw_circle_lines(head.0, head.1, 11.0 * scale, 2.5 * scale, INK);
        draw_circle(head.0, head.1 - 7.0 * scale, 7.0 * scale, HAIR);
        return;
    }

    let lean = (speed / 650.0) * 14.0;
    let hip = local(lean * 0.4, 34.0);
    let shoulder = local(lean, 54.0);
    let head = local(lean + 2.0, 68.0);
    let swing = if player.grounded {
        shell.run_phase.sin() * (10.0 + speed * 0.035)
    } else {
        16.0
    };
    let lift = if player.grounded {
        (shell.run_phase.cos() * 8.0).abs()
    } else {
        14.0
    };
    // Pernas e braços em oposição de fase.
    line(hip, local(swing, lift), 6.0, SHORTS);
    line(hip, local(-swing, 16.0 - lift * 0.5), 6.0, INK);
    line(shoulder, local(-swing * 0.8, 38.0), 5.0, SHIRT);
    line(shoulder, local(swing * 0.8, 38.0), 5.0, INK);
    line(hip, shoulder, 8.0, SHIRT);
    draw_circle(head.0, head.1, 12.0 * scale, PAPER);
    draw_circle_lines(head.0, head.1, 12.0 * scale, 2.5 * scale, INK);
    // Cabelo espetado.
    for i in -1_i32..=1 {
        #[allow(clippy::cast_precision_loss)]
        let base = local(lean + 2.0 + i as f32 * 6.0, 76.0);
        #[allow(clippy::cast_precision_loss)]
        let tip = local(lean + 2.0 + i as f32 * 9.0, 88.0);
        line(base, tip, 4.0, HAIR);
    }
}
#[cfg(test)]
mod tests {
    use super::{camera_target, intent_from_keys, merge_intents, stick_intent, Keys};
    use fera_core::Vec2;

    #[test]
    fn camera_olha_para_frente_na_direcao_da_velocidade() {
        let target = camera_target(Vec2::new(1000.0, 600.0), Vec2::new(600.0, 0.0));
        assert!(target.x > 1000.0, "lookahead a direita: {}", target.x);
        let target = camera_target(Vec2::new(1000.0, 600.0), Vec2::new(-600.0, 0.0));
        assert!(target.x < 1000.0, "lookahead a esquerda: {}", target.x);
    }

    #[test]
    fn camera_nao_sai_dos_limites_da_pista() {
        let target = camera_target(Vec2::new(0.0, 0.0), Vec2::new(-650.0, -650.0));
        assert!(target.x >= 0.0 && target.y >= 0.0);
        let target = camera_target(Vec2::new(6200.0, 900.0), Vec2::new(650.0, 650.0));
        assert!(target.x <= 6200.0 && target.y <= 1000.0);
    }

    #[test]
    fn teclado_vira_intent() {
        let intent = intent_from_keys(Keys {
            left: false,
            right: true,
            jump_pressed: true,
            jump_held: true,
            slide: false,
            kick_pressed: false,
        });
        assert_eq!(intent.move_x, 1.0);
        assert!(intent.jump_pressed && intent.jump_held);
        let intent = intent_from_keys(Keys {
            left: true,
            right: true,
            ..Default::default()
        });
        assert_eq!(intent.move_x, 0.0, "esquerda+direita se anulam");
    }

    #[test]
    fn thumbstick_tem_zona_morta_e_carrinho_para_baixo() {
        let intent = stick_intent(0.1, 0.0);
        assert_eq!(intent.move_x, 0.0, "zona morta");
        let intent = stick_intent(0.9, 0.8);
        assert!(intent.move_x > 0.8);
        assert!(intent.slide_held, "arrastar para baixo = carrinho");
        assert!(intent.aim_y > 0.5);
    }

    #[test]
    fn merge_soma_dispositivos_e_clampa() {
        let a = fera_core::IntentState {
            move_x: 1.0,
            jump_pressed: true,
            ..Default::default()
        };
        let b = fera_core::IntentState {
            move_x: 1.0,
            slide_held: true,
            active_device: fera_core::ActiveDevice::Touch,
            ..Default::default()
        };
        let merged = merge_intents(a, b);
        assert_eq!(merged.move_x, 1.0);
        assert!(merged.jump_pressed && merged.slide_held);
        assert_eq!(merged.active_device, fera_core::ActiveDevice::Touch);
    }
}
