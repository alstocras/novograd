use crate::prelude::*;

pub fn handle_player_input(
    present_units: &mut Vec<Unit>,
    selected_unit_index: &mut Option<usize>,
    selected_city_index: &mut Option<usize>,
    turns_done: &mut u64,
    cities: &mut Vec<City>,
    hex_size: f32,
    camera: &Camera2D,
) {
    // state handler
    if is_key_pressed(KeyCode::G) {
        present_units[selected_unit_index.unwrap()].active_action = Action::MoveUnit;
    } else if is_key_pressed(KeyCode::Escape) {
        present_units[selected_unit_index.unwrap()].active_action = Action::Idle;
        present_units[selected_unit_index.unwrap()].is_selected_for_drawing = false;
    }
    // end turn (reset all MPs and stuff)
    if is_key_pressed(KeyCode::Space) {
        println!("turn done!");
        for unit in present_units.iter_mut() {
            unit.movement_points = unit.max_movement_points;
        }
        *turns_done += 1;
    }

    // build city
    if is_key_pressed(KeyCode::B) && selected_unit_index.is_some() {
        build_city(present_units, selected_unit_index, cities);
    }

    if is_mouse_button_pressed(MouseButton::Left) {
        handle_city_selection(cities, hex_size, camera, selected_city_index);
    }

    if is_key_pressed(KeyCode::A) && selected_city_index.is_some() {
        add_to_worklist(&mut cities[selected_city_index.unwrap()]);
    }
}
