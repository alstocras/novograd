mod hex_utils;
mod types;
use hex_utils::*;
use macroquad::prelude::*;
use std::collections::*;
use types::*;

struct Unit {
    position: AxialCoord,
}

#[macroquad::main("Novograd")]
async fn main() {
    let mut map: HashMap<TileOccupant, AxialCoord> = HashMap::new();
    let mut test_player: Unit = Unit {
        position: AxialCoord::new(0, 0),
    };
    let hex_size: f32 = 40.0;

    loop {
        // movement
        if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();
            println!("goto click at {x}, {y}");
            let clicked_hex = AxialCoord::pixel_to_axial(Vec2::new(x, y), hex_size);
            println!("clicked on hex: {:?}", clicked_hex);
        }

        // drawing
        map.insert(TileOccupant::Unit, test_player.position);
        draw_hex_grid(
            Vec2::new(50.0, 50.0),
            Vec2::new(200.0, 200.0),
            hex_size,
            5.0,
            WHITE,
            BLACK,
            &map,
        );

        next_frame().await
    }
}
