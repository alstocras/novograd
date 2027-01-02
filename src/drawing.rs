use crate::prelude::*;

pub fn draw_terrain(hex_size: f32, hex_border: f32, terrain_map: &HashMap<AxialCoord, i32>) {
    for (coordinate, terrain_cost) in terrain_map.iter() {
        let draw_coordinate = coordinate.axial_to_pixel(hex_size);
        const SECRET_FAKE_I32_MAX: i32 = i16::MAX as i32;
        let colour_of_terrain: Color = match terrain_cost {
            2 => GRAY,
            &SECRET_FAKE_I32_MAX => BLUE,
            _ => GREEN,
        };
        draw_hexagon(
            draw_coordinate.x,
            draw_coordinate.y,
            hex_size - hex_border,
            0.0,
            false,
            WHITE,
            colour_of_terrain,
        );
    }
}

pub fn draw_zoomed_out_borders(
    hex_size: f32,
    hex_border: f32,
    control_map: &HashMap<AxialCoord, Allegiance>,
) {
    for (coordinate, allegiance) in control_map.iter() {
        let draw_coordinate = coordinate.axial_to_pixel(hex_size);
        let fill_colour: Color = match allegiance {
            Allegiance::Player => RED,
            Allegiance::Enemy => YELLOW,
        };
        draw_hexagon(
            draw_coordinate.x,
            draw_coordinate.y,
            hex_size - hex_border,
            0.0,
            false,
            WHITE,
            fill_colour,
        );
    }
}
pub fn draw_borders(hex_size: f32, hex_border: f32, control_map: &HashMap<AxialCoord, Allegiance>) {
    let neighbour_vectors: [AxialCoord; 6] = [
        AxialCoord::new(1, 0),
        AxialCoord::new(0, 1),
        AxialCoord::new(-1, 1),
        AxialCoord::new(-1, 0),
        AxialCoord::new(0, -1),
        AxialCoord::new(1, -1),
    ];
    let corner_directions: [Vec2; 6] = [
        vec2(1.0, 0.0),
        vec2(0.5, 0.866),
        vec2(-0.5, 0.866),
        vec2(-1.0, 0.0),
        vec2(-0.5, -0.866),
        vec2(0.5, -0.866),
    ];
    for (coordinate, allegiance) in control_map.iter() {
        for (index, neighbour_vector) in neighbour_vectors.iter().enumerate() {
            let neighbour = AxialCoord::new(
                coordinate.q + neighbour_vector.q,
                coordinate.r + neighbour_vector.r,
            );

            if Some(allegiance) != control_map.get(&neighbour) {
                let centre: AxialCoord = *coordinate;
                let inset_size = hex_size;
                let draw_point_a =
                    centre.axial_to_pixel(hex_size) + corner_directions[index] * inset_size;
                let draw_point_b = centre.axial_to_pixel(hex_size)
                    + corner_directions[(index + 1) % 6] * inset_size;
                draw_line(
                    draw_point_a.x,
                    draw_point_a.y,
                    draw_point_b.x,
                    draw_point_b.y,
                    4.0,
                    RED,
                );
                draw_circle(draw_point_a.x, draw_point_a.y, 2.0, RED);
            }
        }
    }
}

pub fn draw_units(hex_size: f32, hex_border: f32, units: &[Unit]) {
    for unit in units {
        let draw_position: Vec2 = unit.position.axial_to_pixel(hex_size);
        let colour_to_draw: Color = {
            match unit.allegiance {
                Allegiance::Player => match unit.type_of_unit {
                    UnitType::BigArmourDefender => DARKPURPLE,
                    UnitType::LightFastAttacker => PURPLE,
                    UnitType::CityFounder => RED,
                },
                Allegiance::Enemy => YELLOW,
            }
        };
        let border_width: f32 = if unit.is_selected { hex_border } else { 0.0 };
        draw_hexagon(
            draw_position.x,
            draw_position.y,
            hex_size - hex_border,
            border_width,
            false,
            WHITE,
            colour_to_draw,
        );
    }
}

pub fn draw_cities(hex_size: f32, hex_border: f32, cities: &[City]) {
    for city in cities {
        let border_width: f32 = if city.is_selected { hex_border } else { 0.0 };
        let draw_coord = city.location.axial_to_pixel(hex_size);
        let name = &city.name;
        let name_dimen = measure_text(name, None, 20, 1.0);
        draw_hexagon(
            draw_coord.x,
            draw_coord.y,
            hex_size - hex_border,
            border_width,
            false,
            WHITE,
            RED,
        );
        draw_text(
            name,
            draw_coord.x - name_dimen.width / 2.0,
            draw_coord.y + name_dimen.height / 2.0,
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

    pub fn axial_to_pixel(&self, hex_size: f32) -> Vec2 {
        let mut cart_x = 1.5 * self.q as f32;
        let mut cart_y =
            ((3.0_f32).sqrt() * self.q as f32) / 2.0 + (3.0_f32).sqrt() * self.r as f32;

        // scaling
        cart_x *= hex_size;
        cart_y *= hex_size;

        vec2(cart_x, cart_y)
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
