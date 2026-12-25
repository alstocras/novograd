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
mod ui;
mod units;
use prelude::*;

#[macroquad::main("Novograd")]
async fn main() {
    // maps
    let mut unit_map: HashMap<AxialCoord, Unit> = HashMap::new();
    let mut terrain_map: HashMap<AxialCoord, i32> = HashMap::new();

    // cities
    let mut cities_on_map: Vec<City> = Vec::new();
    let mut selected_city_index: Option<usize> = None;

    // unit related stuff
    let mut index_you_will_not_unselect: usize = 0;
    let mut present_units: Vec<Unit> = vec![
        Unit {
            position: AxialCoord::new(0, 0),
            movement_points: 5.0,
            allegiance: Allegiance::Player,
            type_of_unit: UnitType::BigArmourDefender,
            ..Default::default()
        },
        Unit {
            position: AxialCoord::new(0, 1),
            movement_points: 5.0,
            allegiance: Allegiance::Player,
            type_of_unit: UnitType::LightFastAttacker,
            ..Default::default()
        },
        Unit {
            position: AxialCoord::new(0, 2),
            movement_points: 5.0,
            allegiance: Allegiance::Player,
            type_of_unit: UnitType::CityFounder,
            ..Default::default()
        },
        Unit {
            position: AxialCoord::new(1, 0),
            movement_points: 5.0,
            allegiance: Allegiance::Enemy,
            type_of_unit: UnitType::LightFastAttacker,
            ..Default::default()
        },
    ];
    let mut selected_unit_index: Option<usize> = None;

    // modify units
    for unit in &mut present_units {
        unit.init_unit_based_on_type();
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
    let mut prev_turn: u64 = turns_done;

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
            &mut selected_city_index,
            &mut turns_done,
            &mut cities_on_map,
            hex_size,
            &camera,
        );
        handle_unit_selection(
            &mut present_units,
            &mut selected_unit_index,
            &mut pathfinding_checked_hexes,
            &camera,
            &mut index_you_will_not_unselect,
            hex_size,
        );
        handle_city_deselection(&mut cities_on_map, &mut selected_city_index);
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
        if prev_turn < turns_done {
            update_worklists(&mut cities_on_map, &mut present_units);
            prev_turn = turns_done;
        }
        end_drawing(&mut present_units, &mut unit_map);

        // ui
        // draw_ui();
        let active_unit = present_units[selected_unit_index.unwrap()];
        let movement_points_label = format!("MP: {}", active_unit.movement_points);
        let turn_label = format!("turn {}", turns_done);
        let health_label = format!("health: {}", active_unit.health.round());
        let type_label = format!("{:?}", active_unit.type_of_unit);

        draw_text(&movement_points_label, 400.0, 400.0, 50.0, WHITE);
        draw_text(&turn_label, 400.0, 350.0, 50.0, WHITE);
        draw_text(&health_label, 400.0, 300.0, 50.0, WHITE);
        draw_text(&type_label, 400.0, 250.0, 50.0, WHITE);

        next_frame().await
    }
}
