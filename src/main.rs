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
    let grid_start: Vec2 = Vec2::new(50.0, 50.0);
    let grid_end: Vec2 = Vec2::new(400.0, 400.0);
    let mut active_unit_action: Action = Action::Idle;

    loop {
        // state handler
        if is_key_pressed(KeyCode::G) {
            active_unit_action = Action::MoveUnit;
        } else if is_key_pressed(KeyCode::Escape) {
            active_unit_action = Action::Idle;
        }

        // movement
        if is_mouse_button_pressed(MouseButton::Left) && active_unit_action == Action::MoveUnit {
            let (x, y) = mouse_position();
            println!("goto click at {x}, {y}");
            let clicked_hex =
                AxialCoord::pixel_to_axial(Vec2::new(x - grid_start.x, y - grid_start.y), hex_size);
            println!("clicked on hex: {:?}", clicked_hex);
            test_player.position = clicked_hex;
        }

        // drawing
        map.insert(TileOccupant::Unit, test_player.position);
        draw_hex_grid(grid_start, grid_end, hex_size, 3.0, BLACK, WHITE, &map);

        next_frame().await
    }
}
