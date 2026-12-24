mod camera_manipulation;
mod cities;
mod combat;
mod helper_utils;
mod hex_utils;
mod input;
mod movement;
mod pathfinding;
mod prelude;
mod selection;
mod terrain_gen;
mod units;
use prelude::*;

// TODO: clean this mess of a main.rs up

#[macroquad::main("Novograd")]
async fn main() {
    // maps
    let mut unit_map: HashMap<AxialCoord, Unit> = HashMap::new();
    let mut terrain_map: HashMap<AxialCoord, i32> = HashMap::new();

    // cities
    let mut cities_on_map: Vec<City> = Vec::new();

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
    let mut camera: Camera2D = Camera2D::default();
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
        camera_handler_wrapper(&mut camera_position, &mut camera_zoom, &mut camera);
        set_camera(&camera);
        drawer_wrapper(
            &mut present_units,
            &mut unit_map,
            grid_start,
            hex_size,
            &terrain_map,
            &cities_on_map,
        );
        handle_player_input(
            &mut present_units,
            &mut selected_unit_index,
            &mut turns_done,
            &mut cities_on_map,
        );
        handle_unit_selection(
            &mut present_units,
            &mut selected_unit_index,
            &mut pathfinding_checked_hexes,
            &camera,
            &mut index_you_will_not_unselect,
            hex_size,
        );
        handle_movement(
            &mut present_units,
            &camera,
            &mut pathfinding_checked_hexes,
            hex_size,
            &unit_map,
            &terrain_map,
            &grid_start,
        );
        attack_handler_wrapper(&mut present_units);
        end_game_drawing_segment(&mut present_units, &mut unit_map);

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
