//! Shell macroquad do Fera do Futebol.
//!
//! Janela em paisagem lógica 1280x720; a simulação vive no `fera-core`.

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Fera do Futebol".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(Color::from_rgba(0xf7, 0xf5, 0xee, 0xff));
        let label = format!(
            "Fera do Futebol - spike M1 (tick {:.4}s)",
            fera_core::TICK_DT
        );
        draw_text(
            &label,
            40.0,
            80.0,
            36.0,
            Color::from_rgba(0x1c, 0x1e, 0x26, 0xff),
        );
        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::{camera_target, intent_from_keys, Keys};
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
}
