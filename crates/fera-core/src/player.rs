//! Estado do Pedro: cápsula de raio 16 px, `pos` no centro dos pés.

use crate::Vec2;

pub const PLAYER_RADIUS: f32 = 16.0;
pub const PLAYER_HEIGHT: f32 = 64.0;
pub const PLAYER_SLIDE_HEIGHT: f32 = 32.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    /// `1.0` para a direita, `-1.0` para a esquerda.
    pub facing: f32,
    pub grounded: bool,
    pub ground_normal: Vec2,
    pub height: f32,
    pub sliding: bool,
}

impl Player {
    #[must_use]
    pub fn new(spawn: Vec2) -> Self {
        Self {
            pos: spawn,
            vel: Vec2::ZERO,
            facing: 1.0,
            grounded: false,
            ground_normal: Vec2::UP,
            height: PLAYER_HEIGHT,
            sliding: false,
        }
    }

    /// Extremos do eixo da cápsula (topo e base, sem o raio).
    #[must_use]
    pub fn capsule_axis(&self) -> (Vec2, Vec2) {
        let top = self.pos + Vec2::new(0.0, -(self.height - PLAYER_RADIUS));
        let bottom = self.pos + Vec2::new(0.0, -PLAYER_RADIUS);
        (top, bottom)
    }
}
