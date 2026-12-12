//! Núcleo de simulação determinística do Fera do Futebol.
//!
//! Sem engine, sem janela, sem relógio de parede: o shell (`fera-app`)
//! alimenta ticks fixos de 120 Hz com `IntentState` e lê o estado do
//! mundo para renderizar. Ver `docs/ADR-001` e `docs/SPEC-001`.

mod ball;
mod intent;
mod level;
mod player;
mod vec2;
mod world;

pub use ball::{Ball, BallState, BALL_RADIUS};
pub use intent::{ActiveDevice, IntentState};
pub use level::{Cone, Defender, Level, Segment, Surface};
pub use player::{Player, PLAYER_HEIGHT, PLAYER_RADIUS, PLAYER_SLIDE_HEIGHT};
pub use vec2::Vec2;
pub use world::{Event, World, GRAVITY, V_BASE, V_MAX};

/// Timestep fixo da simulação, em segundos (120 Hz).
pub const TICK_DT: f32 = 1.0 / 120.0;

#[cfg(test)]
mod tests {
    use super::TICK_DT;

    #[test]
    fn timestep_e_120_hz() {
        assert!((TICK_DT * 120.0 - 1.0).abs() < f32::EPSILON);
    }
}
