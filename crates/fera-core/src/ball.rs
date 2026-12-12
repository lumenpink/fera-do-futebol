//! Bola: posse real, sem teleporte mágico (`SPEC-001`).

use crate::Vec2;

pub const BALL_RADIUS: f32 = 12.0;
pub const BALL_GRAVITY: f32 = 1200.0;
pub const KICK_SPEED: f32 = 920.0;
pub const PASS_SPEED: f32 = 400.0;
pub const BALL_RESTITUTION: f32 = 0.72;
/// Ticks até um chute virar bola livre sem impacto (0,45 s).
pub const KICK_TICKS: u32 = 54;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BallState {
    Dribbling,
    Kicked,
    Free,
    Despawned,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ball {
    pub pos: Vec2,
    pub vel: Vec2,
    pub state: BallState,
    pub kick_ticks_left: u32,
}

impl Ball {
    #[must_use]
    pub fn at_feet(feet: Vec2, facing: f32) -> Self {
        Self {
            pos: feet + Vec2::new(facing * 30.0, -BALL_RADIUS),
            vel: Vec2::ZERO,
            state: BallState::Dribbling,
            kick_ticks_left: 0,
        }
    }
}
