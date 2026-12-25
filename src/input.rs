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
    if is_key_pressed(KeyCode::B) {
        if *selected_unit_index != None {
            let unit_in_question = present_units[selected_unit_index.unwrap()];
            if unit_in_question.type_of_unit == UnitType::CityFounder
                && unit_in_question.movement_points == unit_in_question.max_movement_points
            {
                let city_name = format!(
                    "{:?}град",
                    present_units[selected_unit_index.unwrap()].position
                );
                cities.push(City {
                    name: String::from(city_name),
                    location: present_units[selected_unit_index.unwrap()].position,
                    size: 1,
                    worklist: Vec::new(),
                    is_selected: false,
                    produced_prod_points: 0.0,
                });
                present_units.remove(selected_unit_index.unwrap());
                *selected_unit_index = Some(selected_unit_index.unwrap() - 1);
            }
        }
    }

    // select city
    if is_mouse_button_pressed(MouseButton::Left) {
        handle_city_selection(cities, hex_size, camera, selected_city_index);
    }

    // add worklists to cities
    if is_key_pressed(KeyCode::A) && *selected_city_index != None {
        add_to_worklist(&mut cities[selected_city_index.unwrap()]);
    }
}
