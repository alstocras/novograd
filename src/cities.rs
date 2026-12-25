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
    city_map: &mut [City],
    hex_size: f32,
    camera: &Camera2D,
    selected_city_index: &mut Option<usize>,
) {
    let clicked_hex =
        AxialCoord::pixel_to_axial(camera.screen_to_world(mouse_position().into()), hex_size);
    for (index, city) in city_map.iter_mut().enumerate() {
        if city.location == clicked_hex {
            println!("city stats: {:#?}", city);
            *selected_city_index = Some(index);
            city.is_selected = true;
        }
    }
}

pub fn handle_city_deselection(city_map: &mut [City], selected_city_index: &mut Option<usize>) {
    for (index, city) in city_map.iter_mut().enumerate() {
        if let Some(selected_city_index_unwrapped) = *selected_city_index
            && index != selected_city_index_unwrapped
        {
            city.is_selected = false;
        }
    }
}

pub fn add_to_worklist(city: &mut City) {
    let mut inserted_unit: Unit = Unit {
        position: city.location,
        type_of_unit: UnitType::CityFounder,
        ..Default::default()
    };
    inserted_unit.init_unit_based_on_type();
    city.worklist.push(inserted_unit);
}

pub fn update_worklists(cities: &mut Vec<City>, units: &mut Vec<Unit>) {
    for city in cities {
        if !city.worklist.is_empty() && city.produced_prod_points >= city.worklist[0].build_cost {
            units.push(city.worklist[0]);
            city.produced_prod_points -= city.worklist[0].build_cost;
            city.worklist.remove(0);
        } else {
            city.produced_prod_points += 1.0;
        }
    }
}
