mod hex_utils;
mod types;
use hex_utils::*;
use macroquad::prelude::*;
use std::collections::*;
use types::*;

struct Player {
    position: AxialCoord,
    colour: Color,
}

#[macroquad::main("Novograd")]
async fn main() {
    let mut map: HashMap<TileOccupant, AxialCoord> = HashMap::new();
    let mut main_player: Player = Player {
        position: AxialCoord::new(0, 0),
        colour: RED,
    };

    loop {
        map.insert(TileOccupant::Player, main_player.position);
        draw_hex_grid(
            Vec2::new(0.0, 0.0),
            Vec2::new(screen_width(), screen_height()),
            40.0,
            5.0,
            WHITE,
            BLACK,
            &map,
        );

        next_frame().await
    }
}
