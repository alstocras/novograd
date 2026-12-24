use crate::prelude::*;

pub fn handle_player_input(
    present_units: &mut Vec<Unit>,
    selected_unit_index: &mut Option<usize>,
    turns_done: &mut u64,
    cities: &mut Vec<City>,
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
                cities.push(City {
                    location: present_units[selected_unit_index.unwrap()].position,
                    size: 1,
                });
                present_units.remove(selected_unit_index.unwrap());
                let new_unit_in_question = present_units[selected_unit_index.unwrap()];
                if new_unit_in_question.allegiance == Allegiance::Enemy {
                    *selected_unit_index = Some(selected_unit_index.unwrap() - 1);
                }
            }
        }
    }
}
