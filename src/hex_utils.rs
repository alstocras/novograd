use crate::prelude::*;

// little wrapper function to draw the entire grid
pub fn draw_hex_grid(
    grid_start_pos: Vec2,
    hex_size: f32,
    hex_border: f32,
    unit_map: &HashMap<AxialCoord, Unit>,
    terrain_map: &HashMap<AxialCoord, i32>,
    city_list: &[City],
) {
    // terrain
    for (coordinate, terrain_cost) in terrain_map.iter() {
        let draw_coordinate = AxialCoord::axial_to_pixel(coordinate, hex_size);
        const SECRET_FAKE_I32_MAX: i32 = i16::MAX as i32;
        match terrain_cost {
            2 => draw_hexagon(
                // mountains
                draw_coordinate.x + grid_start_pos.x,
                draw_coordinate.y + grid_start_pos.y,
                hex_size - hex_border,
                0.0,
                false,
                WHITE,
                GRAY,
            ),
            &SECRET_FAKE_I32_MAX => draw_hexagon(
                // water
                draw_coordinate.x + grid_start_pos.x,
                draw_coordinate.y + grid_start_pos.y,
                hex_size - hex_border,
                0.0,
                false,
                WHITE,
                BLUE,
            ),
            _ => draw_hexagon(
                // everything else (plains)
                draw_coordinate.x + grid_start_pos.x,
                draw_coordinate.y + grid_start_pos.y,
                hex_size - hex_border,
                0.0,
                false,
                WHITE,
                GREEN,
            ),
        }
    }
    // units, etc
    for (coordinate, occupant) in unit_map.iter() {
        let colour_to_draw: Color;

        let draw_coordinate = AxialCoord::axial_to_pixel(coordinate, hex_size);
        if occupant.allegiance == Allegiance::Player {
            match occupant.type_of_unit {
                UnitType::CityFounder => colour_to_draw = RED,
                UnitType::LightFastAttacker => colour_to_draw = PURPLE,
                UnitType::BigArmourDefender => colour_to_draw = DARKPURPLE,
            }
        } else if occupant.allegiance == Allegiance::Enemy {
            colour_to_draw = YELLOW;
        } else {
            colour_to_draw = WHITE;
        }
        let border_width: f32 = if occupant.is_selected_for_drawing {
            hex_border
        } else {
            0.0
        };
        draw_hexagon(
            draw_coordinate.x + grid_start_pos.x,
            draw_coordinate.y + grid_start_pos.y,
            hex_size - hex_border,
            border_width,
            false,
            WHITE,
            colour_to_draw,
        );
    }

    // cities
    for city in city_list.iter() {
        let border_width: f32 = if city.is_selected { hex_border } else { 0.0 };
        let draw_coord = AxialCoord::axial_to_pixel(&city.location, hex_size);
        let name = &city.name;
        let name_dimen = measure_text(name, None, 20, 1.0);
        draw_hexagon(
            draw_coord.x + grid_start_pos.x,
            draw_coord.y + grid_start_pos.y,
            hex_size - hex_border,
            border_width,
            false,
            WHITE,
            RED,
        );
        draw_text(
            name,
            draw_coord.x + grid_start_pos.x - name_dimen.width / 2.0,
            draw_coord.y + grid_start_pos.y + name_dimen.height / 2.0,
            20.0,
            WHITE,
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct AxialCoord {
    pub q: i32,
    pub r: i32,
}

impl AxialCoord {
    pub fn new(q: i32, r: i32) -> Self {
        Self { q, r }
    }

    pub fn round_and_make_axial_coordinate(unrounded_q: f32, unrounded_r: f32) -> AxialCoord {
        // calculate s
        let unrounded_s = -unrounded_q - unrounded_r;

        // normal rounding
        let rounded_s = unrounded_s.round();
        let rounded_q = unrounded_q.round();
        let rounded_r = unrounded_r.round();

        // prep final variables
        let mut q: i32 = rounded_q as i32;
        let mut r: i32 = rounded_r as i32;
        let s: i32 = rounded_s as i32;

        // get changes
        let diff_q = (rounded_q - unrounded_q).abs();
        let diff_r = (rounded_r - unrounded_r).abs();
        let diff_s = (rounded_s - unrounded_s).abs();

        // find largest change
        if diff_q > diff_r && diff_q > diff_s {
            q = -r - s;
        } else if diff_r > diff_s {
            r = -q - s;
        }

        AxialCoord { q, r }
    }

    pub fn axial_to_pixel(axial: &AxialCoord, hex_size: f32) -> Vec2 {
        let mut cart_x = 1.5 * axial.q as f32;
        let mut cart_y =
            ((3.0_f32).sqrt() * axial.q as f32) / 2.0 + (3.0_f32).sqrt() * axial.r as f32;

        // scaling
        cart_x *= hex_size;
        cart_y *= hex_size;

        Vec2::new(cart_x, cart_y)
    }

    pub fn pixel_to_axial(pixel: Vec2, hex_size: f32) -> AxialCoord {
        // undo scaling
        let cart_x = pixel.x / hex_size;
        let cart_y = pixel.y / hex_size;

        // convert to hex
        let q = 2.0 / 3.0 * cart_x;
        let r = -1.0 / 3.0 * cart_x + ((3.0_f32).sqrt() / 3.0) * cart_y;

        AxialCoord::round_and_make_axial_coordinate(q, r)
    }

    pub fn distance_to(self, other_hex: AxialCoord) -> i32 {
        ((other_hex.q - self.q).abs()
            + (other_hex.r - self.r)
            + (other_hex.q + other_hex.r - self.q - self.r))
            / 2
    }
}

pub fn drawer_wrapper(
    present_units: &mut [Unit],
    unit_map: &mut HashMap<AxialCoord, Unit>,
    grid_start: Vec2,
    hex_size: f32,
    terrain_map: &HashMap<AxialCoord, i32>,
    cities_on_map: &[City],
) {
    // drawing
    for unit in present_units.iter() {
        unit_map.insert(unit.position, *unit);
    }
    draw_hex_grid(
        grid_start,
        hex_size,
        3.0,
        unit_map,
        terrain_map,
        cities_on_map,
    );
}
