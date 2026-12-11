//! Mundo: um tick determinístico de 120 Hz sobre polilinhas.

use crate::intent::IntentState;
use crate::level::{Level, Segment, Surface};
use crate::player::{Player, PLAYER_RADIUS};
use crate::vec2::Vec2;
use crate::TICK_DT;

pub const GRAVITY: f32 = 1800.0;
pub const V_BASE: f32 = 360.0;
pub const V_MAX: f32 = 650.0;
pub const RUN_ACCEL: f32 = 2400.0;
pub const BRAKE_ACCEL: f32 = 3200.0;
pub const GROUND_FRICTION: f32 = 700.0;
pub const AIR_ACCEL: f32 = 1500.0;
pub const MAX_FALL: f32 = 1150.0;
pub const SNAP_DISTANCE: f32 = 20.0;
/// Normal com `y` abaixo disto é chão (ângulo ≤ 60° da horizontal).
pub const GROUND_NORMAL_Y: f32 = -0.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Landed { fall_speed: f32 },
    Jumped,
    DoubleJumped,
    WallJumped,
    SlideStarted,
}

pub struct World {
    level: Level,
    player: Player,
    tick: u64,
    events: Vec<Event>,
    coyote_ticks: u32,
    double_jump_available: bool,
    wall_normal: Option<Vec2>,
    wall_lockout_ticks: u32,
}

impl World {
    #[must_use]
    pub fn new(level: Level) -> Self {
        let player = Player::new(level.spawn);
        Self {
            level,
            player,
            tick: 0,
            events: Vec::new(),
            coyote_ticks: 0,
            double_jump_available: true,
            wall_normal: None,
            wall_lockout_ticks: 0,
        }
    }

    #[must_use]
    pub fn player(&self) -> &Player {
        &self.player
    }

    #[must_use]
    pub fn level(&self) -> &Level {
        &self.level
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

        if self.player.grounded {
            self.ground_move(intent);
        } else {
            self.air_move(intent);
        }

        self.player.pos = self.player.pos + self.player.vel * TICK_DT;
        self.collide(prev_pos, was_grounded);
        &self.events
    }

    fn ground_move(&mut self, intent: IntentState) {
        let normal = self.player.ground_normal;
        let tangent = Vec2::new(-normal.y, normal.x);
        let mut speed = self.player.vel.dot(tangent);
        // Gravidade tangencial: é daqui que vem o embalo em descida.
        speed += Vec2::new(0.0, GRAVITY).dot(tangent) * TICK_DT;

        let dir = intent.move_x;
        if dir.abs() > 0.1 {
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
        let dir = intent.move_x;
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

    fn collide(&mut self, prev_pos: Vec2, was_grounded: bool) {
        let fall_speed = self.player.vel.y;
        let prev_speed = self.player.vel.length();
        let mut grounded = false;
        let mut ground_normal = self.player.ground_normal;
        self.wall_normal = None;

        for _ in 0..3 {
            let mut pushed = false;
            for seg in &self.level.segments {
                if let Some((normal, depth)) = self.capsule_penetration(*seg, prev_pos) {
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
