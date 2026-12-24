use crate::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct City {
    pub location: AxialCoord,
    pub size: usize,
}

pub fn handle_city_selection(city_map: &mut Vec<City>, hex_size: f32, camera: &Camera2D) {
    let clicked_hex =
        AxialCoord::pixel_to_axial(camera.screen_to_world(mouse_position().into()), hex_size);
    for city in city_map.iter_mut() {
        if city.location == clicked_hex {
            println!("city stats: {:#?}", city);
        }
    }
}
