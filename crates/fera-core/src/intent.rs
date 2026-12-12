//! Camada de intenção de entrada (`SPEC-001` §1).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveDevice {
    #[default]
    Keyboard,
    Gamepad,
    Touch,
}

#[allow(clippy::struct_excessive_bools)] // contrato da SPEC-001: botoes sao bools mesmo
/// Intenção consolidada pelo shell a cada tick; a física nunca lê hardware.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct IntentState {
    /// Direção horizontal desejada em `[-1.0, 1.0]`.
    pub move_x: f32,
    pub jump_pressed: bool,
    pub jump_held: bool,
    pub slide_held: bool,
    pub kick_pressed: bool,
    pub kick_held: bool,
    /// Mira vertical do chute em `[-1.0, 1.0]` (negativo = para cima).
    pub aim_y: f32,
    pub active_device: ActiveDevice,
}
