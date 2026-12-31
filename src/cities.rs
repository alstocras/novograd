use crate::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct City {
    pub name: String,
    pub location: AxialCoord,
    pub size: usize,
    pub worklist: Vec<Unit>,
    pub is_selected: bool,
    pub produced_prod_points: f32,
}

pub fn handle_city_selection(
    present_cities: &mut [City],
    hex_size: f32,
    camera: &Camera2D,
    selected_city_index: &mut Option<usize>,
) {
    let clicked_hex =
        AxialCoord::pixel_to_axial(camera.screen_to_world(mouse_position().into()), hex_size);
    for (index, city) in present_cities.iter_mut().enumerate() {
        if city.location == clicked_hex {
            println!("city stats: {:#?}", city);
            *selected_city_index = Some(index);
            city.is_selected = true;
        }
    }
}

pub fn handle_city_deselection(
    present_cities: &mut [City],
    selected_city_index: &mut Option<usize>,
) {
    for (index, city) in present_cities.iter_mut().enumerate() {
        if let Some(selected_city_index_unwrapped) = *selected_city_index
            && index != selected_city_index_unwrapped
        {
            city.is_selected = false;
        }
    }
}

pub fn force_deselect_city(present_cities: &mut [City], selected_city_index: &mut Option<usize>) {
    present_cities[selected_city_index.unwrap()].is_selected = false;
}

pub fn add_to_worklist(city: &mut City, type_of_unit: UnitType) {
    let mut inserted_unit: Unit = Unit {
        position: city.location,
        type_of_unit,
        ..Default::default()
    };
    inserted_unit.init_unit_based_on_type();
    city.worklist.push(inserted_unit);
}

pub fn update_worklists(present_cities: &mut Vec<City>, units: &mut Vec<Unit>) {
    for city in present_cities {
        if !city.worklist.is_empty() && city.produced_prod_points >= city.worklist[0].build_cost {
            units.push(city.worklist[0]);
            city.produced_prod_points -= city.worklist[0].build_cost;
            city.worklist.remove(0);
        } else {
            city.produced_prod_points += 1.0;
        }
    }
}

pub fn build_city(
    present_units: &mut Vec<Unit>,
    selected_unit_index: &mut Option<usize>,
    present_cities: &mut Vec<City>,
) {
    let unit_in_question = present_units[selected_unit_index.unwrap()];
    if unit_in_question.type_of_unit == UnitType::CityFounder
        && unit_in_question.movement_points == unit_in_question.max_movement_points
    {
        let city_name = format!(
            "{:?}град",
            present_units[selected_unit_index.unwrap()].position
        );
        present_cities.push(City {
            name: city_name,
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
