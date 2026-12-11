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
