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
    kick_held: bool,
}

/// Borda de subida derivada do estado segurado: imune ao auto-repeat
/// do teclado no navegador (cambalhota só no segundo toque).
fn press_edge(prev_held: bool, held: bool) -> bool {
    held && !prev_held
}

fn intent_from_keys(keys: Keys) -> IntentState {
    IntentState {
        move_x: f32::from(keys.right) - f32::from(keys.left),
        jump_pressed: keys.jump_pressed,
        jump_held: keys.jump_held,
        slide_held: keys.slide,
        kick_pressed: keys.kick_pressed,
        kick_held: keys.kick_held,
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

/// Thumbstick (touch ou analógico) -> intenção, com zona morta.
fn stick_intent(dx: f32, dy: f32) -> IntentState {
    let dead = |v: f32| {
        if v.abs() < 0.18 {
            0.0
        } else {
            v.clamp(-1.0, 1.0)
        }
    };
    IntentState {
        move_x: dead(dx),
        slide_held: dy > 0.55,
        aim_y: dead(dy),
        ..Default::default()
    }
}

fn intent_active(intent: &IntentState) -> bool {
    intent.move_x.abs() > 0.0
        || intent.jump_pressed
        || intent.jump_held
        || intent.slide_held
        || intent.kick_pressed
}

/// Soma intenções de dispositivos diferentes no mesmo tick.
fn merge_intents(a: IntentState, b: IntentState) -> IntentState {
    IntentState {
        move_x: (a.move_x + b.move_x).clamp(-1.0, 1.0),
        jump_pressed: a.jump_pressed || b.jump_pressed,
        jump_held: a.jump_held || b.jump_held,
        slide_held: a.slide_held || b.slide_held,
        kick_pressed: a.kick_pressed || b.kick_pressed,
        kick_held: a.kick_held || b.kick_held,
        aim_y: if b.aim_y.abs() > a.aim_y.abs() {
            b.aim_y
        } else {
            a.aim_y
        },
        active_device: if intent_active(&b) {
            b.active_device
        } else {
            a.active_device
        },
    }
}

#[derive(Default)]
struct TouchOverlay {
    visible: bool,
    stick: Option<(u64, Vec2, Vec2)>, // id, origem, atual
    jump_held: bool,
    kick_held: bool,
}

impl TouchOverlay {
    fn poll(&mut self) -> IntentState {
        let (width, height) = (screen_width(), screen_height());
        let jump_center = Vec2::new(width - 110.0, height - 110.0);
        let kick_center = Vec2::new(width - 250.0, height - 80.0);
        let mut jump_pressed = false;
        let mut kick_pressed = false;
        self.jump_held = false;
        self.kick_held = false;
        for touch in touches() {
            let pos = Vec2::new(touch.position.x, touch.position.y);
            match touch.phase {
                TouchPhase::Started => {
                    self.visible = true;
                    if (pos - jump_center).length() < 72.0 {
                        jump_pressed = true;
                    } else if (pos - kick_center).length() < 60.0 {
                        kick_pressed = true;
                    } else if pos.x < width / 2.0 {
                        self.stick = Some((touch.id, pos, pos));
                    }
                }
                TouchPhase::Moved => {
                    if let Some((id, origin, current)) = &mut self.stick {
                        if *id == touch.id {
                            *current = pos;
                            let _ = origin;
                        }
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if self.stick.is_some_and(|(id, _, _)| id == touch.id) {
                        self.stick = None;
                    }
                }
                TouchPhase::Stationary => {}
            }
            if (pos - jump_center).length() < 84.0 {
                self.jump_held = true;
            }
            if (pos - kick_center).length() < 72.0 {
                self.kick_held = true;
            }
        }
        let mut intent = self
            .stick
            .map_or_else(IntentState::default, |(_, origin, current)| {
                stick_intent((current.x - origin.x) / 70.0, (current.y - origin.y) / 70.0)
            });
        intent.jump_pressed = jump_pressed;
        intent.jump_held = self.jump_held;
        intent.kick_pressed = kick_pressed;
        intent.kick_held = self.kick_held;
        intent.active_device = fera_core::ActiveDevice::Touch;
        intent
    }

    fn draw(&self) {
        if !self.visible {
            return;
        }
        let (width, height) = (screen_width(), screen_height());
        let alpha = Color::new(0.110, 0.118, 0.149, 0.35);
        if let Some((_, origin, current)) = self.stick {
            draw_circle_lines(origin.x, origin.y, 70.0, 3.0, alpha);
            let knob = origin + (current - origin) * 0.6;
            draw_circle(knob.x, knob.y, 30.0, alpha);
        } else {
            draw_circle_lines(120.0, height - 120.0, 70.0, 3.0, alpha);
        }
        draw_circle_lines(width - 110.0, height - 110.0, 64.0, 3.0, alpha);
        draw_text("PULAR", width - 145.0, height - 102.0, 28.0, alpha);
        draw_circle_lines(width - 250.0, height - 80.0, 52.0, 3.0, alpha);
        draw_text("CHUTAR", width - 292.0, height - 72.0, 24.0, alpha);
    }
}

fn gamepad_intent(gamepads: &mut gamepads::Gamepads) -> IntentState {
    gamepads.poll();
    let mut intent = IntentState {
        active_device: fera_core::ActiveDevice::Gamepad,
        ..Default::default()
    };
    for pad in gamepads.all() {
        let (stick_x, stick_y) = pad.left_stick();
        intent = merge_intents(intent, {
            let mut stick = stick_intent(stick_x, stick_y);
            stick.active_device = fera_core::ActiveDevice::Gamepad;
            stick
        });
        for button in pad.all_currently_pressed() {
            match button {
                gamepads::Button::ActionDown => intent.jump_held = true,
                gamepads::Button::ActionLeft => intent.kick_held = true,
                gamepads::Button::ActionRight | gamepads::Button::FrontRightLower => {
                    intent.slide_held = true;
                }
                gamepads::Button::DPadLeft => intent.move_x = -1.0,
                gamepads::Button::DPadRight => intent.move_x = 1.0,
                gamepads::Button::DPadDown => intent.slide_held = true,
                _ => {}
            }
        }
        for button in pad.all_just_pressed() {
            match button {
                gamepads::Button::ActionDown => intent.jump_pressed = true,
                gamepads::Button::ActionLeft => {
                    intent.kick_pressed = true;
                    intent.kick_held = true;
                }
                _ => {}
            }
        }
    }
    intent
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
    editing: bool,
    edit_points: Vec<Vec2>,
    exported: Option<String>,
}

impl Shell {
    fn new() -> Self {
        let world = World::new(
            Level::parse(include_str!("../../../assets/levels/ato1.txt"))
                .unwrap_or_else(|_| Level::greybox()),
        );
        let spawn = world.player().pos;
        Self {
            world,
            prev_pos: spawn,
            accumulator: 0.0,
            camera: camera_target(spawn, Vec2::ZERO),
            run_phase: 0.0,
            flip_angle: 0.0,
            flipping: false,
            editing: false,
            edit_points: Vec::new(),
            exported: None,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }
}

fn editor_frame(shell: &mut Shell) {
    if shell.editing {
        let (width, height) = (screen_width(), screen_height());
        let scale = (width / 1280.0).min(height / 720.0);
        let (mx, my) = mouse_position();
        let cursor = screen_to_world(mx, my, width, height, scale, shell.camera);
        if is_mouse_button_pressed(MouseButton::Left) {
            shell.edit_points.push(cursor);
        }
        if is_key_pressed(KeyCode::Enter) && shell.edit_points.len() >= 2 {
            let segments = chain_segments(&shell.edit_points);
            shell.world.level_mut().segments.extend(segments);
            shell.edit_points.clear();
        }
        if is_key_pressed(KeyCode::T) {
            shell.world.level_mut().trophies.push(cursor);
        }
        if is_key_pressed(KeyCode::C) {
            shell.world.level_mut().cones.push(cursor);
        }
        if is_key_pressed(KeyCode::Backspace) {
            shell.world.level_mut().segments.pop();
        }
        if is_key_pressed(KeyCode::X) {
            let text = shell.world.level().to_text();
            println!("{text}");
            shell.exported = Some(text);
        }
        // Camera livre no editor com as setas.
        let pan = 700.0 * get_frame_time();
        if is_key_down(KeyCode::Left) {
            shell.camera.x -= pan;
        }
        if is_key_down(KeyCode::Right) {
            shell.camera.x += pan;
        }
        if is_key_down(KeyCode::Up) {
            shell.camera.y -= pan;
        }
        if is_key_down(KeyCode::Down) {
            shell.camera.y += pan;
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut shell = Shell::new();
    let mut gamepads = gamepads::Gamepads::new();
    let mut prev_jump_held = false;
    let mut prev_kick_held = false;
    let mut touch = TouchOverlay::default();
    loop {
        if is_key_pressed(KeyCode::R) && !shell.editing {
            shell.reset();
        }
        if is_key_pressed(KeyCode::E) {
            shell.editing = !shell.editing;
            shell.edit_points.clear();
            shell.exported = None;
        }
        if shell.editing {
            editor_frame(&mut shell);
            let render_pos = shell.world.player().pos;
            draw(&shell, render_pos);
            next_frame().await;
            continue;
        }
        let jump_held = is_key_down(KeyCode::Space)
            || is_key_down(KeyCode::W)
            || is_key_down(KeyCode::Up)
            || is_key_down(KeyCode::K);
        let kick_held = is_key_down(KeyCode::J) || is_key_down(KeyCode::X);
        let keys = Keys {
            left: is_key_down(KeyCode::Left) || is_key_down(KeyCode::A),
            right: is_key_down(KeyCode::Right) || is_key_down(KeyCode::D),
            jump_pressed: press_edge(prev_jump_held, jump_held),
            jump_held,
            slide: is_key_down(KeyCode::S) || is_key_down(KeyCode::Down),
            kick_pressed: press_edge(prev_kick_held, kick_held),
            kick_held,
        };
        prev_jump_held = jump_held;
        prev_kick_held = kick_held;
        let keyboard_intent = intent_from_keys(keys);
        if intent_active(&keyboard_intent) {
            touch.visible = false;
        }
        let intent = merge_intents(
            merge_intents(keyboard_intent, gamepad_intent(&mut gamepads)),
            touch.poll(),
        );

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
            // Cambalhota para frente, uma volta e para de pe.
            shell.flip_angle += get_frame_time() * 11.0 * player.facing;
            if shell.flip_angle.abs() >= std::f32::consts::TAU {
                shell.flipping = false;
                shell.flip_angle = 0.0;
            }
        }

        let target = camera_target(render_pos, player.vel);
        let smoothing = 1.0 - (-6.0 * get_frame_time()).exp();
        shell.camera = shell.camera + (target - shell.camera) * smoothing;

        draw(&shell, render_pos);
        touch.draw();
        next_frame().await;
    }
}

fn screen_to_world(mx: f32, my: f32, width: f32, height: f32, scale: f32, camera: Vec2) -> Vec2 {
    Vec2::new(
        (mx - width / 2.0) / scale + camera.x,
        (my - height / 2.0) / scale + camera.y,
    )
}

fn chain_segments(points: &[Vec2]) -> Vec<fera_core::Segment> {
    points
        .windows(2)
        .map(|pair| fera_core::Segment {
            a: pair[0],
            b: pair[1],
            surface: fera_core::Surface::Ground,
        })
        .collect()
}

#[allow(clippy::too_many_lines)]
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

    // Folha pautada arrancada de caderno espiral: linhas horizontais
    // presas ao mundo (desenho no caderno), margem vermelha, furos do
    // espiral e borda rasgada na esquerda da folha.
    let pauta_gap = 36.0 * scale;
    let offset_y = (height / 2.0 - shell.camera.y * scale).rem_euclid(pauta_gap);
    let mut y = offset_y;
    while y < height {
        draw_line(0.0, y, width, y, 1.0, PAUTA);
        y += pauta_gap;
    }
    // Margem vermelha da folha.
    draw_line(96.0 * scale, 0.0, 96.0 * scale, height, 1.6, MARGEM);
    // Borda rasgada: faixa esquerda com dentes irregulares.
    let torn = Color::new(0.925, 0.906, 0.855, 1.0);
    draw_rectangle(0.0, 0.0, 26.0 * scale, height, torn);
    let mut ty = 0.0;
    let mut tooth = 0;
    while ty < height {
        #[allow(clippy::cast_precision_loss)]
        let wobble = ((tooth * 37) % 13) as f32;
        draw_triangle(
            vec2(26.0 * scale, ty),
            vec2(26.0 * scale, ty + 18.0 * scale),
            vec2((34.0 + wobble) * scale, ty + 9.0 * scale),
            torn,
        );
        ty += 18.0 * scale;
        tooth += 1;
    }
    // Furos do espiral com o anel arrancado.
    let mut hy = 42.0 * scale;
    while hy < height {
        draw_circle(
            52.0 * scale,
            hy,
            11.0 * scale,
            Color::new(0.85, 0.83, 0.78, 1.0),
        );
        draw_circle_lines(52.0 * scale, hy, 11.0 * scale, 2.0, PAUTA);
        draw_circle(
            52.0 * scale,
            hy,
            6.5 * scale,
            Color::new(0.72, 0.70, 0.65, 1.0),
        );
        // Rasgo do furo ate a borda.
        draw_line(26.0 * scale, hy, 46.0 * scale, hy - 3.0 * scale, 2.0, torn);
        hy += 72.0 * scale;
    }

    // Terreno: a mesma polilinha da colisão, em nanquim com hachura.
    for seg in &shell.world.level().segments {
        let (ax, ay) = to_screen(seg.a);
        let (bx, by) = to_screen(seg.b);
        draw_line(ax, ay, bx, by, 4.0 * scale, INK);
        draw_circle(ax, ay, 2.2 * scale, INK);
        draw_circle(bx, by, 2.2 * scale, INK);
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

    draw_entities(shell, &to_screen, scale);
    if shell.editing {
        for pair in shell.edit_points.windows(2) {
            let (ax, ay) = to_screen(pair[0]);
            let (bx, by) = to_screen(pair[1]);
            draw_line(ax, ay, bx, by, 3.0 * scale, SHIRT);
        }
        for point in &shell.edit_points {
            let (x, y) = to_screen(*point);
            draw_circle(x, y, 6.0 * scale, SHIRT);
        }
        draw_text(
            "EDITOR: clique marca ponto - Enter fecha cadeia - T trofeu - C cone - Backspace desfaz - X exporta - E sai",
            24.0,
            height - 56.0,
            24.0,
            SHIRT,
        );
        if let Some(exported) = &shell.exported {
            for (i, line) in exported.lines().take(18).enumerate() {
                #[allow(clippy::cast_precision_loss)]
                draw_text(line, 24.0, 180.0 + i as f32 * 20.0, 20.0, INK);
            }
        }
    }
    if !shell.world.invulnerable() || (shell.world.tick() / 6) % 2 == 0 {
        draw_pedro(shell, render_pos, &to_screen, scale);
    }

    // HUD mínima do spike.
    let player = shell.world.player();
    let speed_label = format!("{:.0} px/s", player.vel.length());
    draw_text(&speed_label, 24.0, 40.0, 34.0, INK);
    for i in 0..3 {
        let x = 36.0 + f32::from(i) * 40.0;
        let color = if i < shell.world.hearts() {
            SHIRT
        } else {
            PAUTA
        };
        draw_circle(x - 8.0, 74.0, 10.0, color);
        draw_circle(x + 8.0, 74.0, 10.0, color);
        draw_triangle(
            vec2(x - 17.0, 80.0),
            vec2(x + 17.0, 80.0),
            vec2(x, 104.0),
            color,
        );
    }
    if shell.world.has_ball() {
        draw_text(
            "com a bola - J chuta - virou? J puxa",
            24.0,
            140.0,
            26.0,
            INK,
        );
    }
    let trophies_label = format!(
        "trofeus {} / {}",
        shell.world.trophies_collected(),
        shell.world.level().trophies.len()
    );
    draw_text(&trophies_label, width - 240.0, 40.0, 30.0, INK);
    let charge = shell.world.kick_charge();
    if charge > 0.0 {
        draw_rectangle(width / 2.0 - 90.0, 44.0, 180.0, 12.0, PAUTA);
        draw_rectangle(width / 2.0 - 90.0, 44.0, 180.0 * charge, 12.0, SHIRT);
    }
    let build_label = format!("build {}", option_env!("FERA_BUILD").unwrap_or("dev"));
    draw_text(&build_label, width - 150.0, 76.0, 26.0, INK);
    if shell.world.finished() {
        draw_text(
            "GOOOL! Ato 1 completo - R joga de novo",
            width / 2.0 - 320.0,
            120.0,
            44.0,
            SHIRT,
        );
    }
    draw_text(
        "WASD/setas move - K salta (2x cambalhota) - S carrinho - J chuta/puxa - R reinicia",
        24.0,
        height - 24.0,
        24.0,
        INK,
    );
}

#[allow(clippy::too_many_lines)]
fn draw_entities(shell: &Shell, to_screen: &dyn Fn(Vec2) -> (f32, f32), scale: f32) {
    let world = &shell.world;
    let level = world.level();
    // Bandeira de checkpoint.
    if let Some(checkpoint) = level.checkpoint {
        let (x, y) = to_screen(checkpoint);
        draw_line(x, y, x, y - 90.0 * scale, 3.0 * scale, INK);
        draw_triangle(
            vec2(x, y - 90.0 * scale),
            vec2(x, y - 58.0 * scale),
            vec2(x + 44.0 * scale, y - 74.0 * scale),
            SHIRT,
        );
    }
    // Cones.
    for cone in world.cones() {
        let (x, y) = to_screen(cone.pos);
        let orange = Color::new(0.941, 0.439, 0.149, 1.0);
        if cone.knocked {
            draw_triangle(
                vec2(x - 26.0 * scale, y),
                vec2(x + 26.0 * scale, y - 14.0 * scale),
                vec2(x + 26.0 * scale, y),
                orange,
            );
        } else {
            draw_triangle(
                vec2(x - 18.0 * scale, y),
                vec2(x + 18.0 * scale, y),
                vec2(x, y - 44.0 * scale),
                orange,
            );
            draw_line(
                x - 9.0 * scale,
                y - 20.0 * scale,
                x + 9.0 * scale,
                y - 20.0 * scale,
                5.0 * scale,
                PAPER,
            );
        }
    }
    // Zagueiro de papelao.
    let defender = world.defender();
    if defender.alive {
        let (x, y) = to_screen(defender.pos);
        let cardboard = Color::new(0.780, 0.616, 0.384, 1.0);
        draw_rectangle(
            x - 26.0 * scale,
            y - 84.0 * scale,
            52.0 * scale,
            84.0 * scale,
            cardboard,
        );
        draw_rectangle_lines(
            x - 26.0 * scale,
            y - 84.0 * scale,
            52.0 * scale,
            84.0 * scale,
            3.0 * scale,
            INK,
        );
        draw_circle(x - 10.0 * scale, y - 62.0 * scale, 4.0 * scale, INK);
        draw_circle(x + 10.0 * scale, y - 62.0 * scale, 4.0 * scale, INK);
        draw_line(
            x - 14.0 * scale,
            y - 40.0 * scale,
            x + 14.0 * scale,
            y - 40.0 * scale,
            3.0 * scale,
            INK,
        );
    }
    // Alvo do KickSwitch e portao.
    if let Some(switch) = level.kick_switch {
        let (x, y) = to_screen(switch);
        let color = if world.gate_open() { PAUTA } else { SHIRT };
        draw_circle_lines(x, y, 26.0 * scale, 4.0 * scale, color);
        draw_circle(x, y, 8.0 * scale, color);
    }
    if !world.gate_open() {
        if let Some(gate) = level.gate {
            let (ax, ay) = to_screen(gate.a);
            let (bx, by) = to_screen(gate.b);
            for i in 0..=4 {
                #[allow(clippy::cast_precision_loss)]
                let t = i as f32 / 4.0;
                let y = ay + (by - ay) * t;
                draw_line(ax - 14.0 * scale, y, ax + 14.0 * scale, y, 4.0 * scale, INK);
            }
            draw_line(ax, ay, bx, by, 5.0 * scale, INK);
        }
    }
    // Trofeus e chegada.
    for (index, trophy) in level.trophies.iter().enumerate() {
        if world.trophies_taken().get(index).copied().unwrap_or(false) {
            continue;
        }
        let (x, y) = to_screen(*trophy);
        let gold = Color::new(0.949, 0.718, 0.027, 1.0);
        draw_circle(x, y, 14.0 * scale, gold);
        draw_circle_lines(x, y, 14.0 * scale, 2.5 * scale, INK);
        draw_text("1", x - 5.0 * scale, y + 6.0 * scale, 22.0 * scale, INK);
    }
    if let Some(goal) = level.goal {
        let (x, y) = to_screen(goal);
        draw_line(x, y, x, y - 150.0 * scale, 4.0 * scale, INK);
        draw_line(
            x + 90.0 * scale,
            y,
            x + 90.0 * scale,
            y - 150.0 * scale,
            4.0 * scale,
            INK,
        );
        draw_line(
            x,
            y - 150.0 * scale,
            x + 90.0 * scale,
            y - 150.0 * scale,
            4.0 * scale,
            INK,
        );
        for i in 1..5 {
            #[allow(clippy::cast_precision_loss)]
            let gx = x + i as f32 * 18.0 * scale;
            draw_line(gx, y, gx, y - 150.0 * scale, 1.0, PAUTA);
        }
        for i in 1..6 {
            #[allow(clippy::cast_precision_loss)]
            let gy = y - i as f32 * 25.0 * scale;
            draw_line(x, gy, x + 90.0 * scale, gy, 1.0, PAUTA);
        }
    }
    // Bola.
    let ball = world.ball();
    if ball.state != fera_core::BallState::Despawned {
        let (x, y) = to_screen(ball.pos);
        draw_circle(x, y, 12.0 * scale, Color::new(1.0, 1.0, 1.0, 1.0));
        draw_circle_lines(x, y, 12.0 * scale, 2.5 * scale, INK);
        draw_circle(x, y, 4.5 * scale, INK);
        for i in 0..5 {
            #[allow(clippy::cast_precision_loss)]
            let angle = i as f32 * std::f32::consts::TAU / 5.0 + ball.pos.x * 0.02;
            draw_circle(
                x + angle.cos() * 9.0 * scale,
                y + angle.sin() * 9.0 * scale,
                2.2 * scale,
                INK,
            );
        }
    }
}

fn draw_pedro(shell: &Shell, feet: Vec2, to_screen: &dyn Fn(Vec2) -> (f32, f32), scale: f32) {
    let player = shell.world.player();
    let facing = player.facing;
    let speed = player.vel.length();
    // Ponto local (x para frente, y para cima) -> mundo, com cambalhota.
    // Inclinacao do corpo seguindo a rampa, como no Fancy Pants.
    let slope_angle = if player.grounded {
        player.ground_normal.x.atan2(-player.ground_normal.y) * 0.75
    } else {
        0.0
    };
    // Squash/stretch pela velocidade vertical.
    let stretch = 1.0 + (-player.vel.y / 2600.0).clamp(-0.16, 0.22);
    let local = |x: f32, y: f32| -> (f32, f32) {
        let (mut lx, mut ly) = (x * facing, -y * stretch);
        if slope_angle.abs() > 0.01 {
            let (sin, cos) = slope_angle.sin_cos();
            let cx = lx;
            lx = cx * cos - ly * sin;
            ly = cx * sin + ly * cos;
        }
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
    // Rastro: linhas atras da cabeca proporcionais a velocidade.
    if speed > 330.0 {
        for i in 0..3 {
            #[allow(clippy::cast_precision_loss)]
            let back = (speed - 300.0) * 0.09 + i as f32 * 7.0;
            #[allow(clippy::cast_precision_loss)]
            let a = local(lean - 8.0, 62.0 + i as f32 * 7.0);
            #[allow(clippy::cast_precision_loss)]
            let b = local(lean - 8.0 - back, 62.0 + i as f32 * 7.0);
            line(a, b, 2.0, PAUTA);
        }
    }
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
    use super::{
        camera_target, chain_segments, intent_from_keys, merge_intents, press_edge,
        screen_to_world, stick_intent, Keys,
    };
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
            kick_held: false,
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

    #[test]
    fn segurar_espaco_nao_repete_a_borda() {
        assert!(press_edge(false, true), "primeiro toque");
        assert!(!press_edge(true, true), "segurando: sem repeat");
        assert!(!press_edge(true, false), "soltando");
        assert!(press_edge(false, true), "segundo toque");
    }

    #[test]
    fn editor_converte_tela_para_mundo_e_cadeia_em_segmentos() {
        let world = screen_to_world(640.0, 360.0, 1280.0, 720.0, 1.0, Vec2::new(100.0, 200.0));
        assert_eq!(world, Vec2::new(100.0, 200.0));
        let segments = chain_segments(&[
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 0.0),
            Vec2::new(200.0, 50.0),
        ]);
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[1].b, Vec2::new(200.0, 50.0));
    }
}
