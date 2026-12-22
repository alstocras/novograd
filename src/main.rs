mod hex_utils;
mod pathfinding;
mod types;
use hex_utils::*;
use macroquad::prelude::*;
use pathfinding::*;
use std::collections::*;
use types::*;

#[macroquad::main("Novograd")]
async fn main() {
    // maps
    let mut occupant_map: HashMap<AxialCoord, TileOccupant> = HashMap::new();
    let mut terrain_map: HashMap<AxialCoord, i32> = HashMap::new();

    // testing stuff
    let mut test_player: Unit = Unit {
        position: AxialCoord::new(0, 0),
        movement_points: 5.0,
        state: UnitState::Idle,
        target_hex_if_moving: None,
    };

    // building the map
    terrain_map.insert(AxialCoord::new(1, 1), 2); // mountains
    terrain_map.insert(AxialCoord::new(1, 2), 2); // mountains
    terrain_map.insert(AxialCoord::new(1, 3), 2); // mountains
    terrain_map.insert(AxialCoord::new(1, 4), 2); // mountains
    terrain_map.insert(AxialCoord::new(1, 5), 2); // mountains
    terrain_map.insert(AxialCoord::new(3, 3), i16::MAX as i32); // water (impassable)

    // hex related inits
    let hex_size: f32 = 40.0;
    let grid_start: Vec2 = Vec2::new(50.0, 50.0);
    let grid_end: Vec2 = Vec2::new(400.0, 400.0);

    // game related inits
    let mut turns_done: u64 = 0;

    // states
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
            let clicked_hex = AxialCoord::pixel_to_axial(
                Vec2::new(
                    x.clamp(grid_start.x, grid_end.x) - grid_start.x,
                    y.clamp(grid_start.y, grid_end.y) - grid_start.y,
                ),
                hex_size,
            );
            println!("clicked on hex: {:?}", clicked_hex);
            test_player.state = UnitState::Moving;
            test_player.target_hex_if_moving = Some(clicked_hex);
        }

        if test_player.state == UnitState::Moving {
            if test_player.position != test_player.target_hex_if_moving.unwrap() {
                find_path_and_move(
                    test_player.target_hex_if_moving.unwrap(),
                    &terrain_map,
                    &mut test_player,
                );
            }
        }

        // turn done (reset all MPs and stuff)
        if is_key_pressed(KeyCode::Space) {
            println!("turn done!");
            test_player.movement_points = 5.0;
            turns_done += 1;
        }

        // drawing
        occupant_map.insert(test_player.position, TileOccupant::Unit);
        draw_hex_grid(
            grid_start,
            grid_end,
            hex_size,
            3.0,
            BLACK,
            WHITE,
            &occupant_map,
            &terrain_map,
        );
        occupant_map.remove(&test_player.position);

        // ui
        let movement_points_label = format!("movement points: {}", test_player.movement_points);
        let movement_points_label_dimen = measure_text(&movement_points_label, None, 50, 1.0);

        let turn_label = format!("turn {}", turns_done);
        let turn_label_dimen = measure_text(&turn_label, None, 50, 1.0);

        draw_text(&movement_points_label, 400.0, 400.0, 50.0, WHITE);
        draw_text(&turn_label, 400.0, 300.0, 50.0, WHITE);

        next_frame().await
    }
}
