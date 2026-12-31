use crate::prelude::*;

pub fn handle_player_input(
    present_units: &mut Vec<Unit>,
    selected_unit_index: &mut Option<usize>,
    selected_city_index: &mut Option<usize>,
    turns_done: &mut u64,
    present_cities: &mut Vec<City>,
    hex_size: f32,
    camera: &Camera2D,
) {
    let is_unit_selected: bool = selected_unit_index.is_some();
    let is_city_selected: bool = selected_city_index.is_some();

    if is_unit_selected {
        if is_key_pressed(KeyCode::G) {
            make_unit_move(present_units, selected_unit_index);
        } else if is_key_pressed(KeyCode::Escape) {
            force_deselect_unit(present_units, selected_unit_index);
        }
    }

    if is_city_selected && is_key_pressed(KeyCode::Escape) {
        force_deselect_city(present_cities, selected_city_index);
    }

    if is_key_pressed(KeyCode::Space) {
        end_turn(present_units, turns_done);
    }

    if is_key_pressed(KeyCode::B) && selected_unit_index.is_some() {
        build_city(present_units, selected_unit_index, present_cities);
    }

    if is_mouse_button_pressed(MouseButton::Left) {
        handle_city_selection(present_cities, hex_size, camera, selected_city_index);
        handle_unit_selection(present_units, hex_size, camera, selected_unit_index);
    }

    if is_key_pressed(KeyCode::C) && selected_city_index.is_some() {
        add_to_worklist(
            &mut present_cities[selected_city_index.unwrap()],
            UnitType::CityFounder,
        );
    }

    if is_key_pressed(KeyCode::A) && selected_city_index.is_some() {
        add_to_worklist(
            &mut present_cities[selected_city_index.unwrap()],
            UnitType::BigArmourDefender,
        );
    }

    if is_key_pressed(KeyCode::L) && selected_city_index.is_some() {
        add_to_worklist(
            &mut present_cities[selected_city_index.unwrap()],
            UnitType::LightFastAttacker,
        );
    }
}
