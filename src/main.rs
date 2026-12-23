mod camera_manipulation;
mod combat;
mod hex_utils;
mod pathfinding;
mod prelude;
mod terrain_gen;
mod units;
use prelude::*;

#[macroquad::main("Novograd")]
async fn main() {
    // maps
    let mut unit_map: HashMap<AxialCoord, Unit> = HashMap::new();
    let mut terrain_map: HashMap<AxialCoord, i32> = HashMap::new();

    // unit related stuff
    let mut index_you_will_not_unselect: usize = 0;
    let mut present_units: Vec<Unit> = Vec::new();
    present_units.push(Unit {
        position: AxialCoord::new(0, 0),
        movement_points: 5.0,
        state: UnitState::Idle,
        target_hex_if_moving: None,
        active_action: Action::Idle,
        health: 20.0,
        allegiance: Allegiance::Player,
        attack_power: 1.0,
        defence_power: 10.0,
        want_to_attack_tile: None,
        is_selected_for_drawing: false,
        type_of_unit: UnitType::BigArmourDefender,
        max_movement_points: 5.0,
    });
    present_units.push(Unit {
        position: AxialCoord::new(0, 1),
        movement_points: 5.0,
        state: UnitState::Idle,
        target_hex_if_moving: None,
        active_action: Action::Idle,
        health: 20.0,
        allegiance: Allegiance::Player,
        attack_power: 10.0,
        defence_power: 1.0,
        want_to_attack_tile: None,
        is_selected_for_drawing: false,
        type_of_unit: UnitType::LightFastAttacker,
        max_movement_points: 5.0,
    });
    present_units.push(Unit {
        position: AxialCoord::new(0, 2),
        movement_points: 5.0,
        state: UnitState::Idle,
        target_hex_if_moving: None,
        active_action: Action::Idle,
        health: 20.0,
        allegiance: Allegiance::Player,
        attack_power: 10.0,
        defence_power: 1.0,
        want_to_attack_tile: None,
        is_selected_for_drawing: false,
        type_of_unit: UnitType::CityFounder,
        max_movement_points: 5.0,
    });
    present_units.push(Unit {
        position: AxialCoord::new(1, 0),
        movement_points: 5.0,
        state: UnitState::Idle,
        target_hex_if_moving: None,
        active_action: Action::Idle,
        health: 5.0,
        allegiance: Allegiance::Enemy,
        attack_power: 1.0,
        defence_power: 1.0,
        want_to_attack_tile: None,
        is_selected_for_drawing: false,
        type_of_unit: UnitType::LightFastAttacker,
        max_movement_points: 5.0,
    });
    let mut selected_unit_index: Option<usize> = None;

    // modify units
    for unit in &mut present_units {
        init_unit_based_on_type(unit);
    }

    // camera inits
    let mut camera: Camera2D;
    let mut camera_position: Vec2 = Vec2::ZERO;
    let mut camera_zoom: f32 = 1.0;

    // building the map
    fill_terrain_procedurally(&mut terrain_map, 18710318);

    // hex related inits
    let hex_size: f32 = 40.0;
    let grid_start: Vec2 = Vec2::new(0.0, 0.0);

    // pathfinding related inits
    let mut pathfinding_checked_hexes: HashMap<AxialCoord, Vec<AxialCoord>> = HashMap::new();

    // game related inits
    let mut turns_done: u64 = 0;

    loop {
        // camera movement
        let camera_rect = Rect::new(
            camera_position.x,
            camera_position.y,
            screen_width() / camera_zoom,
            screen_height() / camera_zoom,
        );
        camera = Camera2D::from_display_rect(camera_rect);
        camera.zoom.y = -camera.zoom.y;
        handle_panning(&mut camera_position, &camera);
        handle_zooming(&mut camera_zoom, &mut camera_position);

        // camera start
        set_camera(&camera);

        // state handler
        if is_key_pressed(KeyCode::G) {
            present_units[selected_unit_index.unwrap()].active_action = Action::MoveUnit;
        } else if is_key_pressed(KeyCode::Escape) {
            present_units[selected_unit_index.unwrap()].active_action = Action::Idle;
            present_units[selected_unit_index.unwrap()].is_selected_for_drawing = false;
        }

        // select all the units that can be automatically moved
        for (index, unit) in present_units.iter_mut().enumerate() {
            if selected_unit_index == None
                && unit.state == UnitState::Idle
                && unit.allegiance == Allegiance::Player
            {
                selected_unit_index = Some(index);
                pathfinding_checked_hexes.clear();
            }
        }

        // manual selection
        for (index, unit) in &mut present_units.iter_mut().enumerate() {
            if is_mouse_button_pressed(MouseButton::Left) {
                let mouse_pos_unprojected = camera.screen_to_world(mouse_position().into());
                if AxialCoord::pixel_to_axial(
                    Vec2::new(mouse_pos_unprojected.x, mouse_pos_unprojected.y),
                    hex_size,
                ) == unit.position
                    && unit.allegiance == Allegiance::Player
                {
                    unit.active_action = Action::Selected;
                    selected_unit_index = Some(index);
                    pathfinding_checked_hexes.clear();
                    index_you_will_not_unselect = index;
                    unit.is_selected_for_drawing = true;
                }
            }
        }
        for (index, unit) in &mut present_units.iter_mut().enumerate() {
            if index != index_you_will_not_unselect {
                unit.is_selected_for_drawing = false;
                unit.active_action = Action::Idle;
            }
        }

        // drawing
        for unit in &mut present_units {
            unit_map.insert(unit.position, *unit);
        }
        draw_hex_grid(grid_start, hex_size, 3.0, &unit_map, &terrain_map);

        for mut unit in &mut present_units {
            // show potential movement path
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

            if unit.state == UnitState::Moving {
                if unit.position != unit.target_hex_if_moving.unwrap() {
                    find_path_and_move(unit.target_hex_if_moving.unwrap(), &terrain_map, &mut unit);
                }
            }
        }

        // movement
        for unit in &mut present_units {
            if is_mouse_button_pressed(MouseButton::Left) && unit.active_action == Action::MoveUnit
            {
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
        }

        // handle attacks
        let mut defender_index: Option<usize> = None;
        let mut attacker_index: Option<usize> = None;
        let mut attacker_target: Option<AxialCoord> = None;
        for (index, unit) in &mut present_units.iter().enumerate() {
            if unit.want_to_attack_tile != None {
                attacker_index = Some(index);
                attacker_target = unit.want_to_attack_tile;
            }
        }

        if attacker_target != None {
            defender_index = present_units
                .iter()
                .position(|unit| unit.position == attacker_target.unwrap());
        }
        if attacker_target != None && attacker_index != None && attacker_index != defender_index {
            let bigger_between_attack_index_and_defend_index: usize =
                attacker_index.unwrap().max(defender_index.unwrap());
            let (left_split, right_split) =
                present_units.split_at_mut(bigger_between_attack_index_and_defend_index);
            if bigger_between_attack_index_and_defend_index == attacker_index.unwrap() {
                handle_attack(
                    &mut right_split[0],
                    &mut left_split[defender_index.unwrap()],
                );
                present_units[attacker_index.unwrap()].want_to_attack_tile = None;
            } else {
                handle_attack(
                    &mut left_split[attacker_index.unwrap()],
                    &mut right_split[0],
                );
                present_units[attacker_index.unwrap()].want_to_attack_tile = None;
            }
        }

        // end turn (reset all MPs and stuff)
        if is_key_pressed(KeyCode::Space) {
            println!("turn done!");
            for unit in &mut present_units {
                unit.movement_points = unit.max_movement_points;
            }
            turns_done += 1;
        }

        // ending processing
        present_units.retain(|unit| unit.health > 0.0); // clear dead units
        for unit in &mut present_units {
            unit.want_to_attack_tile = None;
        }
        unit_map.clear();
        set_default_camera();

        // ui
        let movement_points_label = format!(
            "MP: {}",
            present_units[selected_unit_index.unwrap()].movement_points
        );
        let _movement_points_label_dimen = measure_text(&movement_points_label, None, 50, 1.0);

        let turn_label = format!("turn {}", turns_done);
        let _turn_label_dimen = measure_text(&turn_label, None, 50, 1.0);

        let health_label = format!(
            "health: {}",
            present_units[selected_unit_index.unwrap()].health.round()
        );
        let _health_label_dimen = measure_text(&health_label, None, 50, 1.0);

        draw_text(&movement_points_label, 400.0, 400.0, 50.0, WHITE);
        draw_text(&turn_label, 400.0, 300.0, 50.0, WHITE);
        draw_text(&health_label, 400.0, 200.0, 50.0, WHITE);

        next_frame().await
    }
}
