mod drawing;
use drawing::*;
use macroquad::prelude::*;

#[macroquad::main("Novograd")]
async fn main() {
    let mut centre: Vec2 = Vec2::new(0.0, 0.0);
    loop {
        centre.x = screen_width() / 2.0;
        centre.y = screen_height() / 2.0;

        draw_hex_grid(
            Vec2::new(0.0, 0.0),
            Vec2::new(screen_width(), screen_height()),
            40.0,
            5.0,
            RED,
            BLACK,
        );

        next_frame().await
    }
}
