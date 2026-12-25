use crate::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct City {
    pub name: String,
    pub location: AxialCoord,
    pub size: usize,
    pub worklist: Vec<Unit>,
    pub is_selected: bool,
}

pub fn handle_city_selection(
    city_map: &mut Vec<City>,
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

pub fn update_worklist(city: &mut City) {
    city.worklist.push(Unit {
        ..Default::default()
    });
}
