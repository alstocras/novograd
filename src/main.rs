mod hex_utils;
use hex_utils::*;
use macroquad::prelude::*;

#[macroquad::main("Novograd")]
async fn main() {
    loop {
        draw_hex_grid(
            Vec2::new(0.0, 0.0),
            Vec2::new(screen_width(), screen_height()),
            40.0,
            5.0,
            WHITE,
            BLACK,
        );

        next_frame().await
    }
}
