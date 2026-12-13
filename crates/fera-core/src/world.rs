//! Mundo: um tick determinístico de 120 Hz sobre polilinhas.

use crate::ball::{
    Ball, BallState, BALL_GRAVITY, BALL_RADIUS, BALL_RESTITUTION, KICK_SPEED, KICK_TICKS,
    PASS_SPEED,
};
use crate::intent::{ActiveDevice, IntentState};
use crate::level::{Cone, Defender, Level, Segment, Surface};
use crate::player::{Player, PLAYER_HEIGHT, PLAYER_RADIUS, PLAYER_SLIDE_HEIGHT};
use crate::vec2::Vec2;
use crate::TICK_DT;

pub const GRAVITY: f32 = 1800.0;
pub const V_BASE: f32 = 360.0;
pub const V_MAX: f32 = 650.0;
pub const RUN_ACCEL: f32 = 1750.0;
pub const BRAKE_ACCEL: f32 = 3200.0;
pub const GROUND_FRICTION: f32 = 520.0;
pub const AIR_ACCEL: f32 = 1400.0;
pub const MAX_FALL: f32 = 1150.0;
pub const SNAP_DISTANCE: f32 = 20.0;
/// Normal com `y` abaixo disto é chão (ângulo ≤ 60° da horizontal).
pub const GROUND_NORMAL_Y: f32 = -0.5;
pub const JUMP_IMPULSE: f32 = 680.0;
pub const DOUBLE_JUMP_IMPULSE: f32 = 600.0;
pub const WALL_JUMP_X: f32 = 265.0;
pub const WALL_JUMP_Y: f32 = 700.0;
pub const WALL_SLIDE_MAX_FALL: f32 = 140.0;
/// Escalada de parede segurando o pulo (Fancy Pants Adventures):
/// folego em ticks e velocidade inicial de subida, que decai.
pub const WALL_CLIMB_TICKS: u32 = 132;
pub const WALL_CLIMB_SPEED: f32 = 430.0;
pub const SLIDE_FRICTION: f32 = 110.0;
pub const COYOTE_TICKS: u32 = 12;
pub const COYOTE_TICKS_TOUCH: u32 = 17;
pub const JUMP_BUFFER_TICKS: u32 = 14;
pub const WALL_LOCKOUT_TICKS: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Landed { fall_speed: f32 },
    Jumped,
    DoubleJumped,
    WallJumped,
    SlideStarted,
    Respawned,
    Kicked,
    BallLost,
    BallCollected,
    BallSpawned,
    Hurt { hearts_left: u8 },
    CheckpointReached,
    Continued,
    ConeKnocked,
    BallTouched,
    BallPulled,
    Headed,
    BicycleKick,
    TrophyCollected { count: u32 },
    Finished,
    DefenderDown,
    GateOpened,
}

#[allow(clippy::struct_excessive_bools)]
pub struct World {
    level: Level,
    player: Player,
    ball: Ball,
    tick: u64,
    events: Vec<Event>,
    coyote_ticks: u32,
    double_jump_available: bool,
    wall_normal: Option<Vec2>,
    wall_lockout_ticks: u32,
    wall_climb_ticks: u32,
    jump_buffer_ticks: u32,
    jump_cut_applied: bool,
    hearts: u8,
    invulnerable_ticks: u32,
    checkpoint_pos: Vec2,
    checkpoint_reached: bool,
    cones: Vec<Cone>,
    defender: Defender,
    gate_open: bool,
    touch_cooldown_ticks: u32,
    kick_charge_ticks: u32,
    kick_charging: bool,
    flip_ticks: u32,
    header_cooldown_ticks: u32,
    trophies_taken: Vec<bool>,
    finished: bool,
}

impl World {
    #[must_use]
    pub fn new(level: Level) -> Self {
        let player = Player::new(level.spawn);
        let ball = Ball::at_feet(level.spawn, 1.0);
        let spawn = level.spawn;
        let cones: Vec<Cone> = level
            .cones
            .iter()
            .map(|pos| Cone {
                pos: *pos,
                knocked: false,
            })
            .collect();
        let defender = level.defender.map_or(
            Defender {
                pos: Vec2::ZERO,
                origin_x: 0.0,
                patrol_width: 0.0,
                dir: 1.0,
                alive: false,
            },
            |(pos, patrol_width)| Defender {
                pos,
                origin_x: pos.x,
                patrol_width,
                dir: 1.0,
                alive: true,
            },
        );
        let gate_open = level.gate.is_none();
        let trophies_taken = vec![false; level.trophies.len()];
        Self {
            level,
            player,
            ball,
            tick: 0,
            events: Vec::new(),
            coyote_ticks: 0,
            double_jump_available: true,
            wall_normal: None,
            wall_lockout_ticks: 0,
            wall_climb_ticks: WALL_CLIMB_TICKS,
            jump_buffer_ticks: 0,
            jump_cut_applied: false,
            hearts: 3,
            invulnerable_ticks: 0,
            checkpoint_pos: spawn,
            checkpoint_reached: false,
            cones,
            defender,
            gate_open,
            touch_cooldown_ticks: 0,
            kick_charge_ticks: 0,
            kick_charging: false,
            flip_ticks: 0,
            header_cooldown_ticks: 0,
            trophies_taken,
            finished: false,
        }
    }

    #[must_use]
    pub fn player(&self) -> &Player {
        &self.player
    }

    #[must_use]
    pub fn ball(&self) -> &Ball {
        &self.ball
    }

    #[must_use]
    pub fn cones(&self) -> &[Cone] {
        &self.cones
    }

    #[must_use]
    pub fn defender(&self) -> &Defender {
        &self.defender
    }

    #[must_use]
    pub fn gate_open(&self) -> bool {
        self.gate_open
    }

    #[must_use]
    pub fn trophies_collected(&self) -> u32 {
        u32::try_from(self.trophies_taken.iter().filter(|taken| **taken).count()).unwrap_or(0)
    }

    #[must_use]
    pub fn trophies_taken(&self) -> &[bool] {
        &self.trophies_taken
    }

    #[must_use]
    pub fn finished(&self) -> bool {
        self.finished
    }

    /// Carga do chute carregado, de 0 a 1, para o HUD.
    #[must_use]
    pub fn kick_charge(&self) -> f32 {
        if self.kick_charging {
            #[allow(clippy::cast_precision_loss)]
            let charge = self.kick_charge_ticks as f32 / 72.0;
            charge.min(1.0)
        } else {
            0.0
        }
    }

    #[must_use]
    pub fn hearts(&self) -> u8 {
        self.hearts
    }

    #[must_use]
    pub fn invulnerable(&self) -> bool {
        self.invulnerable_ticks > 0
    }

    #[must_use]
    pub fn has_ball(&self) -> bool {
        self.ball.state == BallState::Dribbling
    }

    #[must_use]
    pub fn level(&self) -> &Level {
        &self.level
    }

    pub fn level_mut(&mut self) -> &mut Level {
        &mut self.level
    }

    #[must_use]
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Avança um tick fixo e devolve os eventos gerados nele.
    pub fn step(&mut self, intent: IntentState) -> &[Event] {
        self.events.clear();
        self.tick += 1;
        let was_grounded = self.player.grounded;
        let prev_pos = self.player.pos;

        if intent.move_x.abs() > 0.1 {
            self.player.facing = intent.move_x.signum();
        }

        self.invulnerable_ticks = self.invulnerable_ticks.saturating_sub(1);
        self.flip_ticks = self.flip_ticks.saturating_sub(1);
        self.header_cooldown_ticks = self.header_cooldown_ticks.saturating_sub(1);
        if let Some(checkpoint) = self.level.checkpoint {
            if !self.checkpoint_reached && (self.player.pos - checkpoint).length() < 60.0 {
                self.checkpoint_reached = true;
                self.checkpoint_pos = checkpoint;
                self.events.push(Event::CheckpointReached);
            }
        }
        if self.player.grounded {
            self.wall_climb_ticks = WALL_CLIMB_TICKS;
        }
        self.update_slide(intent);
        if intent.jump_pressed {
            self.jump_buffer_ticks = JUMP_BUFFER_TICKS;
        }
        let jumped = self.try_jump(intent);
        if self.jump_buffer_ticks > 0 && !intent.jump_pressed {
            self.jump_buffer_ticks -= 1;
        }
        if !jumped {
            if self.player.grounded {
                self.ground_move(intent);
            } else {
                self.air_move(intent);
            }
        }
        // Corte de altura: soltar o botao subindo encurta o salto, uma vez.
        if !intent.jump_held
            && !self.player.grounded
            && self.player.vel.y < -240.0
            && !self.jump_cut_applied
        {
            self.player.vel.y *= 0.5;
            self.jump_cut_applied = true;
        }

        self.player.pos = self.player.pos + self.player.vel * TICK_DT;
        self.collide(prev_pos, was_grounded);
        self.update_entities();
        self.update_ball(intent);
        // Cair para fora da pista respawna no spawn, sem cair para sempre.
        let floor_y = self
            .level
            .segments
            .iter()
            .map(|segment| segment.a.y.max(segment.b.y))
            .fold(f32::MIN, f32::max);
        if self.player.pos.y > floor_y + 300.0 {
            self.hearts = self.hearts.saturating_sub(1);
            self.events.push(Event::Hurt {
                hearts_left: self.hearts,
            });
            if self.hearts == 0 {
                self.hearts = 3;
                self.events.push(Event::Continued);
            }
            self.player = Player::new(self.checkpoint_pos);
            self.ball = Ball::at_feet(self.checkpoint_pos, 1.0);
            self.double_jump_available = true;
            self.wall_normal = None;
            self.invulnerable_ticks = 180;
            self.events.push(Event::Respawned);
        }
        &self.events
    }

    fn hurt(&mut self, knockback: Vec2) {
        if self.invulnerable_ticks > 0 {
            return;
        }
        self.hearts = self.hearts.saturating_sub(1);
        self.invulnerable_ticks = 180;
        self.player.vel = knockback;
        self.player.grounded = false;
        self.events.push(Event::Hurt {
            hearts_left: self.hearts,
        });
        if self.hearts == 0 {
            self.hearts = 3;
            self.player = Player::new(self.checkpoint_pos);
            self.ball = Ball::at_feet(self.checkpoint_pos, 1.0);
            self.events.push(Event::Continued);
            self.events.push(Event::Respawned);
        }
    }

    fn update_entities(&mut self) {
        let player = self.player;
        let ball = self.ball;
        // Cones: correndo freia, carrinho ou bola derruba sem frear.
        for cone in &mut self.cones {
            if cone.knocked {
                continue;
            }
            let player_hit = (player.pos - cone.pos).length() < 40.0;
            let ball_hit = ball.state == BallState::Kicked && (ball.pos - cone.pos).length() < 44.0;
            if ball_hit || (player_hit && player.sliding) {
                cone.knocked = true;
                self.events.push(Event::ConeKnocked);
            } else if player_hit && !ball_hit {
                // Tropeca e freia, mas o cone fica de pe.
                self.player.vel = self.player.vel * 0.35;
            }
        }
        // Zagueiro de papelao patrulha; encostar tira coracao, bola desmonta.
        if self.defender.alive {
            self.defender.pos.x += self.defender.dir * 90.0 * TICK_DT;
            if (self.defender.pos.x - self.defender.origin_x).abs() > self.defender.patrol_width {
                self.defender.dir *= -1.0;
                self.defender.pos.x =
                    self.defender.origin_x + self.defender.patrol_width * -self.defender.dir;
            }
            if ball.vel.length() > 300.0 && (ball.pos - self.defender.pos).length() < 56.0 {
                self.defender.alive = false;
                self.events.push(Event::DefenderDown);
            } else if (player.pos - self.defender.pos).length() < 44.0 {
                let away = (player.pos.x - self.defender.pos.x).signum();
                self.hurt(Vec2::new(away * 320.0, -380.0));
            }
        }
        // Trofeus e linha de chegada.
        for (index, trophy) in self.level.trophies.iter().enumerate() {
            if !self.trophies_taken[index] && (player.pos - *trophy).length() < 56.0 {
                self.trophies_taken[index] = true;
                let count = self.trophies_collected();
                self.events.push(Event::TrophyCollected { count });
            }
        }
        if !self.finished {
            if let Some(goal) = self.level.goal {
                if (player.pos - goal).length() < 60.0 {
                    self.finished = true;
                    self.events.push(Event::Finished);
                }
            }
        }
        // KickSwitch abre o portao.
        if !self.gate_open {
            if let Some(switch) = self.level.kick_switch {
                if ball.vel.length() > 300.0 && (ball.pos - switch).length() < 52.0 {
                    self.gate_open = true;
                    self.events.push(Event::GateOpened);
                }
            }
        }
    }

    #[allow(clippy::too_many_lines)]
    fn update_ball(&mut self, intent: IntentState) {
        let player = self.player;
        if self.ball.state == BallState::Despawned {
            if let Some(spawner) = self.level.ball_spawner {
                self.ball = Ball {
                    pos: spawner + Vec2::new(0.0, -BALL_RADIUS),
                    vel: Vec2::ZERO,
                    state: BallState::Free,
                    kick_ticks_left: 0,
                };
                self.events.push(Event::BallSpawned);
            }
            return;
        }
        let feet = player.pos;
        let near = (self.ball.pos - feet).length() < 96.0;
        if near && self.events.contains(&Event::Jumped) {
            self.ball.vel = Vec2::new(player.vel.x + player.facing * 130.0, -650.0);
            self.ball.state = BallState::Free;
            self.header_cooldown_ticks = 36;
        }
        // Subir a parede levando a bola: no quique e durante a escalada,
        // Pedro chuta a bola para cima colada na parede, como quem sobe
        // driblando com a sola.
        let climbing = self.wall_normal.is_some() && player.vel.y < -180.0;
        if (self.ball.pos - feet).length() < 150.0
            && (climbing || self.events.contains(&Event::WallJumped))
        {
            self.ball.vel = Vec2::new(player.facing * 40.0, -840.0);
            self.ball.state = BallState::Free;
            self.header_cooldown_ticks = 36;
        }
        // Cabecada: bola caindo na cabeca no ar sai para a frente.
        let head = feet + Vec2::new(0.0, -64.0);
        if !player.grounded
            && self.wall_normal.is_none()
            && !intent.kick_pressed
            && !intent.kick_held
            && self.header_cooldown_ticks == 0
            && self.ball.state != BallState::Kicked
            && self.ball.vel.y > -120.0
            && (self.ball.pos - head).length() < 46.0
        {
            self.ball.vel = Vec2::new(player.facing * 640.0, -110.0);
            self.ball.state = BallState::Free;
            self.header_cooldown_ticks = 48;
            self.events.push(Event::Headed);
        }
        // Bicicleta: chute durante a cambalhota do pulo duplo.
        if self.flip_ticks > 0 && intent.kick_pressed && (self.ball.pos - feet).length() < 130.0 {
            self.ball.vel = Vec2::new(player.facing * 1280.0, -160.0);
            self.ball.state = BallState::Kicked;
            self.ball.kick_ticks_left = KICK_TICKS;
            self.kick_charging = false;
            self.events.push(Event::BicycleKick);
        }
        // Puxada: bola atras dos pes e toque no chute puxa ela para a
        // frente do novo sentido, controlada, sem disparar como chute.
        let ball_behind = (self.ball.pos.x - feet.x) * player.facing < -10.0;
        if player.grounded
            && ball_behind
            && (self.ball.pos - feet).length() < 190.0
            && intent.kick_pressed
        {
            self.ball.vel = Vec2::new(player.facing * 560.0, -60.0);
            self.ball.state = BallState::Free;
            self.kick_charging = false;
            self.events.push(Event::BallPulled);
        }
        // Chute carregado: apertar J perto da bola comeca a carregar,
        // soltar dispara. Toque rapido e o chute normal; segurar ate
        // 0,6s leva a forca de 920 a 1520 px/s.
        if near
            && intent.kick_pressed
            && intent.kick_held
            && !self.events.contains(&Event::BallPulled)
        {
            self.kick_charging = true;
            self.kick_charge_ticks = 0;
        }
        if self.kick_charging && intent.kick_held {
            self.kick_charge_ticks = (self.kick_charge_ticks + 1).min(72);
        }
        let release = self.kick_charging && !intent.kick_held;
        let instant = near
            && intent.kick_pressed
            && !intent.kick_held
            && !self.events.contains(&Event::BallPulled)
            && !self.events.contains(&Event::BicycleKick);
        if release || instant {
            let charge = if release { self.kick_charge() } else { 0.0 };
            self.kick_charging = false;
            self.kick_charge_ticks = 0;
            if near {
                let volley = if player.grounded { 0.0 } else { -260.0 };
                let speed = KICK_SPEED + charge * 600.0;
                self.ball.vel = Vec2::new(player.facing * speed, intent.aim_y * 460.0 + volley);
                self.ball.state = BallState::Kicked;
                self.ball.kick_ticks_left = KICK_TICKS;
                self.events.push(Event::Kicked);
            }
        } else if near && self.events.contains(&Event::SlideStarted) {
            self.ball.vel = Vec2::new(player.facing * PASS_SPEED, 0.0);
            self.ball.state = BallState::Kicked;
            self.ball.kick_ticks_left = KICK_TICKS;
            self.events.push(Event::Kicked);
        }
        // Conducao por toquinhos, como num jogo: correndo e com a bola
        // perto, Pedro toca ela para a frente; ela rola solta com a
        // inercia, ele alcanca e toca de novo. Virar de direcao ou
        // pular deixa a bola rolando ate parar; nada de bola grudada.
        self.touch_cooldown_ticks = self.touch_cooldown_ticks.saturating_sub(1);
        let ball_ahead = (self.ball.pos.x - feet.x) * player.facing > -16.0;
        if player.grounded
            && self.ball.state != BallState::Kicked
            && self.touch_cooldown_ticks == 0
            && player.vel.x * player.facing > 90.0
            && (self.ball.pos - feet).length() < 74.0
            && ball_ahead
        {
            self.ball.vel = Vec2::new(
                player.vel.x * 0.96 + player.facing * 42.0,
                player.vel.y.min(0.0) - 40.0,
            );
            self.touch_cooldown_ticks = 18;
            self.events.push(Event::BallTouched);
        }
        // Controle de conducao: perto dos pes e sem ter sido chutada, a
        // bola perde o excesso de velocidade em relacao ao Pedro. Nao
        // gruda nem puxa de volta; so nao foge sozinha.
        let ball_ahead_now = (self.ball.pos.x - feet.x) * player.facing > -8.0;
        if player.grounded
            && self.ball.state != BallState::Kicked
            && ball_ahead_now
            && self.ball.vel.x * player.facing > player.vel.x * player.facing
            && (self.ball.pos - feet).length() < 132.0
        {
            let target = player.vel.x * 1.02;
            self.ball.vel.x += (target - self.ball.vel.x) * 0.05;
        }
        self.ball.vel.y += BALL_GRAVITY * TICK_DT;
        self.ball.pos = self.ball.pos + self.ball.vel * TICK_DT;
        self.collide_ball();
        if self.ball.state == BallState::Kicked {
            self.ball.kick_ticks_left = self.ball.kick_ticks_left.saturating_sub(1);
            if self.ball.kick_ticks_left == 0 {
                self.ball.state = BallState::Free;
            }
        }
        // Posse e estado derivado: no chao e perto dos pes.
        if self.ball.state != BallState::Kicked {
            let controlled = player.grounded && (self.ball.pos - feet).length() < 84.0;
            let was = self.ball.state;
            self.ball.state = if controlled {
                BallState::Dribbling
            } else {
                BallState::Free
            };
            if controlled && was == BallState::Free {
                self.events.push(Event::BallCollected);
            }
            if !controlled && was == BallState::Dribbling {
                self.events.push(Event::BallLost);
            }
        }
        // Bola perdida no abismo some; spawner repoe.
        let floor_y = self
            .level
            .segments
            .iter()
            .map(|segment| segment.a.y.max(segment.b.y))
            .fold(f32::MIN, f32::max);
        if self.ball.pos.y > floor_y + 300.0 {
            self.ball.state = BallState::Despawned;
        }
    }

    fn collide_ball(&mut self) {
        let gate = if self.gate_open {
            None
        } else {
            self.level.gate
        };
        for segment in self.level.segments.iter().copied().chain(gate) {
            if segment.surface == Surface::OneWay && self.ball.vel.y < 0.0 {
                continue;
            }
            let closest = segment.closest_point(self.ball.pos);
            let delta = self.ball.pos - closest;
            let dist = delta.length();
            if dist < BALL_RADIUS && dist > f32::EPSILON {
                let normal = delta * (1.0 / dist);
                self.ball.pos = closest + normal * BALL_RADIUS;
                let vn = self.ball.vel.dot(normal);
                if vn < 0.0 {
                    let tangent = self.ball.vel - normal * vn;
                    let bounce = if vn.abs() > 90.0 {
                        -vn * BALL_RESTITUTION
                    } else {
                        0.0
                    };
                    // Atrito de rolamento: desaceleracao linear no chao.
                    let tangent = if normal.y < -0.5 {
                        let speed = tangent.length();
                        let friction = if self.ball.state == BallState::Kicked {
                            150.0
                        } else {
                            380.0
                        };
                        let slowed = (speed - friction * TICK_DT).max(0.0);
                        if speed > f32::EPSILON {
                            tangent * (slowed / speed)
                        } else {
                            tangent
                        }
                    } else {
                        tangent
                    };
                    self.ball.vel = tangent + normal * bounce;
                    if self.ball.state == BallState::Kicked && normal.y > -0.5 {
                        self.ball.state = BallState::Free;
                    }
                }
            }
        }
    }

    fn ground_move(&mut self, intent: IntentState) {
        let normal = self.player.ground_normal;
        let tangent = Vec2::new(-normal.y, normal.x);
        let mut speed = self.player.vel.dot(tangent);
        // Gravidade tangencial: é daqui que vem o embalo em descida.
        speed += Vec2::new(0.0, GRAVITY).dot(tangent) * TICK_DT;

        let dir = intent.move_x;
        if self.player.sliding {
            let friction = SLIDE_FRICTION * TICK_DT;
            if speed.abs() > friction {
                speed -= speed.signum() * friction;
            }
            if dir.abs() > 0.1 && speed * dir.signum() < V_BASE {
                speed += dir.signum() * RUN_ACCEL * 0.5 * TICK_DT;
            }
        } else if dir.abs() > 0.1 {
            let sign = dir.signum();
            if speed * sign < 0.0 {
                speed += sign * BRAKE_ACCEL * TICK_DT;
            } else if speed * sign < V_BASE {
                speed = (speed + sign * RUN_ACCEL * TICK_DT * dir.abs())
                    .clamp(-V_BASE.max(speed.abs()), V_BASE.max(speed.abs()));
                if speed * sign > V_BASE && speed.abs() <= V_BASE + RUN_ACCEL * TICK_DT {
                    speed = sign * V_BASE;
                }
            }
            // Acima de v_base com input a favor: embalo se mantém, sem somar.
        } else {
            let friction = GROUND_FRICTION * TICK_DT;
            if speed.abs() <= friction {
                // Em rampa, a gravidade tangencial volta a acelerar no
                // próximo tick; no plano, para de vez.
                if Vec2::new(0.0, GRAVITY).dot(tangent).abs() < 1.0 {
                    speed = 0.0;
                } else {
                    speed -= speed.signum() * friction;
                }
            } else {
                speed -= speed.signum() * friction;
            }
        }
        speed = speed.clamp(-V_MAX, V_MAX);
        self.player.vel = tangent * speed;
    }

    fn air_move(&mut self, intent: IntentState) {
        self.player.vel.y = (self.player.vel.y + GRAVITY * TICK_DT).min(MAX_FALL);
        if let Some(wall) = self.wall_normal {
            let toward_wall = intent.move_x * -wall.x > 0.1;
            if intent.jump_held && toward_wall && self.wall_climb_ticks > 0 {
                // Escala chutando a parede: sobe forte no comeco e o
                // folego acaba, ai a gravidade vence devagar.
                #[allow(clippy::cast_precision_loss)]
                let vigor = self.wall_climb_ticks as f32 / WALL_CLIMB_TICKS as f32;
                self.player.vel.y = -WALL_CLIMB_SPEED * (0.45 + 0.55 * vigor);
                self.wall_climb_ticks -= 1;
            } else if self.player.vel.y > WALL_SLIDE_MAX_FALL {
                self.player.vel.y = WALL_SLIDE_MAX_FALL;
            }
        }
        let dir = if self.wall_lockout_ticks > 0 {
            0.0
        } else {
            intent.move_x
        };
        if dir.abs() > 0.1 {
            let sign = dir.signum();
            if self.player.vel.x * sign < V_BASE {
                self.player.vel.x += sign * AIR_ACCEL * TICK_DT * dir.abs();
                if self.player.vel.x * sign > V_BASE {
                    self.player.vel.x = sign * V_BASE;
                }
            }
        }
    }

    fn update_slide(&mut self, intent: IntentState) {
        if self.player.grounded && intent.slide_held && !self.player.sliding {
            self.player.sliding = true;
            self.player.height = PLAYER_SLIDE_HEIGHT;
            self.events.push(Event::SlideStarted);
        } else if self.player.sliding && !intent.slide_held && self.headroom_clear() {
            self.player.sliding = false;
            self.player.height = PLAYER_HEIGHT;
        }
    }

    fn headroom_clear(&self) -> bool {
        let mut probe = self.player;
        probe.height = PLAYER_HEIGHT;
        let (top, bottom) = probe.capsule_axis();
        self.level.segments.iter().all(|seg| {
            let (on_capsule, on_seg) = closest_points_between_segments(top, bottom, seg.a, seg.b);
            (on_capsule - on_seg).length() >= PLAYER_RADIUS - 0.5
                || seg.normal().y < GROUND_NORMAL_Y
        })
    }

    fn ground_below_within(&self, distance: f32) -> bool {
        let feet = self.player.pos;
        self.level.segments.iter().any(|seg| {
            if seg.normal().y >= GROUND_NORMAL_Y {
                return false;
            }
            let closest = seg.closest_point(feet);
            (0.0..=distance).contains(&(closest.y - feet.y)) && (closest.x - feet.x).abs() <= 24.0
        })
    }

    /// Tenta consumir o jump buffer. Devolve se algum salto disparou.
    fn try_jump(&mut self, intent: IntentState) -> bool {
        if self.jump_buffer_ticks == 0 {
            return false;
        }
        let coyote_limit = if intent.active_device == ActiveDevice::Touch {
            COYOTE_TICKS_TOUCH
        } else {
            COYOTE_TICKS
        };
        if self.player.grounded || self.coyote_ticks <= coyote_limit {
            let normal = self.player.ground_normal;
            let tangent = Vec2::new(-normal.y, normal.x);
            let speed = self.player.vel.dot(tangent);
            self.player.vel = tangent * speed + normal * JUMP_IMPULSE;
            self.player.grounded = false;
            self.coyote_ticks = u32::MAX / 2;
            self.jump_buffer_ticks = 0;
            self.jump_cut_applied = false;
            self.events.push(Event::Jumped);
            return true;
        }
        if let Some(wall) = self.wall_normal {
            self.player.vel = Vec2::new(wall.x * WALL_JUMP_X, -WALL_JUMP_Y);
            self.player.facing = wall.x.signum();
            self.double_jump_available = true;
            self.wall_lockout_ticks = WALL_LOCKOUT_TICKS;
            self.jump_buffer_ticks = 0;
            // Quique na parede e impulso cheio: sem corte ao soltar.
            self.jump_cut_applied = true;
            self.events.push(Event::WallJumped);
            return true;
        }
        // Perto do chao, o buffer espera o pouso em vez de gastar o duplo.
        if intent.jump_pressed && self.double_jump_available && !self.ground_below_within(56.0) {
            self.player.vel.y = -DOUBLE_JUMP_IMPULSE;
            self.double_jump_available = false;
            self.jump_buffer_ticks = 0;
            self.jump_cut_applied = false;
            self.flip_ticks = 66;
            self.events.push(Event::DoubleJumped);
            return true;
        }
        false
    }

    fn collide(&mut self, prev_pos: Vec2, was_grounded: bool) {
        let fall_speed = self.player.vel.y;
        let prev_speed = self.player.vel.length();
        let mut grounded = false;
        let mut ground_normal = self.player.ground_normal;
        self.wall_normal = None;

        for _ in 0..3 {
            let mut pushed = false;
            let gate = if self.gate_open {
                None
            } else {
                self.level.gate
            };
            for seg in self.level.segments.iter().copied().chain(gate) {
                if let Some((normal, depth)) = self.capsule_penetration(seg, prev_pos) {
                    self.player.pos = self.player.pos + normal * depth;
                    pushed = true;
                    let into = self.player.vel.dot(normal);
                    if into < 0.0 {
                        self.player.vel = self.player.vel - normal * into;
                    }
                    if normal.y < GROUND_NORMAL_Y {
                        grounded = true;
                        ground_normal = seg.normal();
                        if seg.surface == Surface::NetBounce {
                            self.player.vel.y = -820.0;
                            grounded = false;
                        }
                    } else if normal.y > 0.5 {
                        // Teto: só bloqueia, sem estado próprio.
                    } else {
                        self.wall_normal = Some(normal);
                    }
                }
            }
            if !pushed {
                break;
            }
        }

        if !grounded && was_grounded && self.player.vel.y >= -50.0 {
            if let Some((pos, normal)) = self.snap_to_ground() {
                self.player.pos = pos;
                grounded = true;
                ground_normal = normal;
                let tangent = Vec2::new(-normal.y, normal.x);
                self.player.vel = tangent * self.player.vel.dot(tangent);
            }
        }

        // Vertice concavo no chao preserva o modulo da velocidade ao longo
        // da nova tangente: sem isto, o fundo da rampa comeria o embalo.
        if grounded && was_grounded && self.wall_normal.is_none() {
            let tangent = Vec2::new(-ground_normal.y, ground_normal.x);
            let sign = if self.player.vel.dot(tangent) < 0.0 {
                -1.0
            } else {
                1.0
            };
            self.player.vel = tangent * (sign * prev_speed.min(V_MAX));
        }

        if grounded && !was_grounded && fall_speed > 120.0 {
            self.events.push(Event::Landed { fall_speed });
        }
        self.player.grounded = grounded;
        if grounded {
            self.player.ground_normal = ground_normal;
            self.coyote_ticks = 0;
            self.double_jump_available = true;
        } else {
            self.coyote_ticks = self.coyote_ticks.saturating_add(1);
        }
        if self.wall_lockout_ticks > 0 {
            self.wall_lockout_ticks -= 1;
        }
    }

    /// Penetração da cápsula num segmento: normal de saída e profundidade.
    fn capsule_penetration(&self, seg: Segment, prev_pos: Vec2) -> Option<(Vec2, f32)> {
        if seg.surface == Surface::OneWay {
            // Só colide caindo, com os pés acima da superfície no tick anterior.
            if self.player.vel.y < 0.0 || prev_pos.y > seg.a.y.min(seg.b.y) + 1.0 {
                return None;
            }
        }
        let (top, bottom) = self.player.capsule_axis();
        let (on_capsule, on_seg) = closest_points_between_segments(top, bottom, seg.a, seg.b);
        let delta = on_capsule - on_seg;
        let dist = delta.length();
        if dist >= PLAYER_RADIUS {
            return None;
        }
        let normal = if dist > f32::EPSILON {
            delta * (1.0 / dist)
        } else {
            seg.normal()
        };
        if seg.surface == Surface::OneWay && normal.y >= GROUND_NORMAL_Y {
            return None;
        }
        Some((normal, PLAYER_RADIUS - dist))
    }

    fn snap_to_ground(&self) -> Option<(Vec2, Vec2)> {
        let feet = self.player.pos;
        let mut best: Option<(f32, Vec2, Vec2)> = None;
        for seg in &self.level.segments {
            if seg.surface == Surface::OneWay {
                continue;
            }
            let normal = seg.normal();
            if normal.y >= GROUND_NORMAL_Y {
                continue;
            }
            let closest = seg.closest_point(feet);
            let drop = closest.y - feet.y;
            if (-2.0..=SNAP_DISTANCE).contains(&drop)
                && (closest.x - feet.x).abs() <= 24.0
                && best.is_none_or(|(d, _, _)| drop < d)
            {
                best = Some((drop, closest, normal));
            }
        }
        best.map(|(_, closest, normal)| (Vec2::new(feet.x, closest.y), normal))
    }
}

/// Par de pontos mais próximos entre dois segmentos (algoritmo classico
/// de Ericson, nomes curtos sao a notacao do algoritmo).
#[allow(clippy::many_single_char_names)]
fn closest_points_between_segments(p1: Vec2, q1: Vec2, p2: Vec2, q2: Vec2) -> (Vec2, Vec2) {
    let d1 = q1 - p1;
    let d2 = q2 - p2;
    let r = p1 - p2;
    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);
    let (mut s, mut t);
    if a <= f32::EPSILON && e <= f32::EPSILON {
        return (p1, p2);
    } else if a <= f32::EPSILON {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(r);
        if e <= f32::EPSILON {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            s = if denom > f32::EPSILON {
                ((b * f - c * e) / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
        }
    }
    (p1 + d1 * s, p2 + d2 * t)
}
