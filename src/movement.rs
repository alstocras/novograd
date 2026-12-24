use crate::prelude::*;

pub fn handle_movement(
    present_units: &mut Vec<Unit>,
    camera: &Camera2D,
    mut pathfinding_checked_hexes: &mut HashMap<AxialCoord, Vec<AxialCoord>>,
    hex_size: f32,
    unit_map: &HashMap<AxialCoord, Unit>,
    terrain_map: &HashMap<AxialCoord, i32>,
    grid_start: &Vec2,
) {
    for unit in present_units.iter_mut() {
        // do the moving
        if is_mouse_button_pressed(MouseButton::Left) && unit.active_action == Action::MoveUnit {
            let mouse_pos_unprojected = camera.screen_to_world(mouse_position().into());
            pathfinding_checked_hexes.clear();
            println!(
                "goto click at {}, {}",
                mouse_pos_unprojected.x, mouse_pos_unprojected.y
            );
            let clicked_hex = AxialCoord::pixel_to_axial(
                Vec2::new(mouse_pos_unprojected.x, mouse_pos_unprojected.y),
                hex_size,
            );
            if !(unit_map.contains_key(&clicked_hex)
                && unit_map.get(&clicked_hex).unwrap().allegiance == Allegiance::Player)
                && unit.movement_points > 0.0
            {
                println!("clicked on hex: {:?}", clicked_hex);

                if unit.movement_points == 0.0 {
                    unit.active_action = Action::Idle;
                }
                if unit_map.get(&clicked_hex) != None {
                    if unit_map.get(&clicked_hex).unwrap().allegiance == Allegiance::Enemy {
                        unit.want_to_attack_tile = Some(clicked_hex);
                    }
                } else {
                    unit.state = UnitState::Moving;
                    unit.target_hex_if_moving = Some(clicked_hex);
                }
            }
        }

        if unit.state == UnitState::Moving {
            if unit.position != unit.target_hex_if_moving.unwrap() {
                find_path_and_move(unit.target_hex_if_moving.unwrap(), &terrain_map, unit);
            }
        }
    }
    // show potential movement path
    for unit in present_units.iter_mut() {
        if unit.active_action == Action::MoveUnit {
            let mouse_pos_unprojected = camera.screen_to_world(mouse_position().into());
            if !(unit_map
                .contains_key(&AxialCoord::pixel_to_axial(mouse_pos_unprojected, hex_size))
                && unit_map
                    .get(&AxialCoord::pixel_to_axial(mouse_pos_unprojected, hex_size))
                    .unwrap()
                    .allegiance
                    == Allegiance::Player)
            {
                let mut points_to_draw_through: Vec<Vec2> = Vec::new();
                let coords_to_draw: Vec<AxialCoord> = find_path_dry_run(
                    AxialCoord::pixel_to_axial(
                        Vec2::new(mouse_pos_unprojected.x, mouse_pos_unprojected.y),
                        hex_size,
                    ),
                    &terrain_map,
                    unit,
                    &mut pathfinding_checked_hexes,
                );
                for coord in coords_to_draw {
                    points_to_draw_through.push(AxialCoord::axial_to_pixel(&coord, hex_size))
                }
                for point_pair in points_to_draw_through.windows(2) {
                    draw_line(
                        point_pair[0].x + grid_start.x,
                        point_pair[0].y + grid_start.y,
                        point_pair[1].x + grid_start.x,
                        point_pair[1].y + grid_start.y,
                        5.0,
                        RED,
                    );
                }

                // round the corners
                for point in points_to_draw_through {
                    draw_circle(point.x + grid_start.x, point.y + grid_start.y, 2.5, RED);
                }
            }
        }
    }
}
