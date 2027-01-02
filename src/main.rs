mod borders;
mod camera;
mod cities;
mod combat;
mod drawing;
mod helper_utils;
mod input;
mod movement;
mod pathfinding;
mod prelude;
mod terrain_gen;
mod ui;
mod units;
use prelude::*;

#[macroquad::main("Novograd")]
async fn main() {
    // maps
    let mut unit_map: HashMap<AxialCoord, Unit> = HashMap::new();
    let mut terrain_map: HashMap<AxialCoord, i32> = HashMap::new();
    let mut control_map: HashMap<AxialCoord, Allegiance> = HashMap::new();

    // cities
    let mut present_cities: Vec<City> = Vec::new();
    let mut selected_city_index: Option<usize> = None;

    // unit related stuff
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
    let mut minimum_zoom_to_sphere = 0.326902;

    // building the map
    fill_terrain_procedurally(&mut terrain_map, 18710318);

    // hex related inits
    let hex_size: f32 = 40.0;
    let hex_border: f32 = 2.0;

    // pathfinding related inits
    let mut pathfinding_checked_hexes: HashMap<AxialCoord, Vec<AxialCoord>> = HashMap::new();

    // game related inits
    let mut turns_done: u64 = 0;
    let mut prev_turn: u64 = turns_done;

    // ui related
    let colour_palette: Palette = Palette::MACCHIATO;

    loop {
        camera_handler_wrapper(&mut camera_position, &mut camera_zoom, &mut camera);
        set_camera(&camera);

        calculate_city_borders(&present_cities, &mut control_map, hex_size);
        update_unit_map(&mut present_units, &mut unit_map);
        handle_player_input(
            &mut present_units,
            &mut selected_unit_index,
            &mut selected_city_index,
            &mut turns_done,
            &mut present_cities,
            hex_size,
            &camera,
        );
        handle_city_deselection(&mut present_cities, &mut selected_city_index);
        handle_unit_deselection(&mut present_units, &mut selected_unit_index);

        if prev_turn < turns_done {
            update_worklists(&mut present_cities, &mut present_units);
            prev_turn = turns_done;
        }

        draw_terrain(hex_size, hex_border, &terrain_map);
        draw_units(hex_size, hex_border, &present_units);
        draw_cities(hex_size, hex_border, &present_cities);
        if camera_zoom <= minimum_zoom_to_sphere {
            draw_zoomed_out_borders(hex_size, hex_border, &control_map);
        } else {
            draw_borders(hex_size, hex_border, &control_map);
        }
        handle_movement(
            &mut present_units,
            &camera,
            &mut pathfinding_checked_hexes,
            hex_size,
            &unit_map,
            &terrain_map,
        );
        attack_handler_wrapper(&mut present_units);
        end_drawing(&mut present_units, &mut unit_map);
        sync_index_and_bool(&mut present_units, &mut selected_unit_index);

        // ui
        draw_main_ui(turns_done, &colour_palette);
        draw_unit_ui(&selected_unit_index, &present_units, &colour_palette);

        next_frame().await
    }
}
