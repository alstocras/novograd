use crate::types::*;
use macroquad::prelude::*;
use std::collections::*;

// little wrapper function to draw the entire grid
pub fn draw_hex_grid(
    grid_start_pos: Vec2,
    grid_end_pos: Vec2,
    hex_size: f32,
    hex_border: f32,
    inner_colour: Color,
    outer_colour: Color,
    object_map: &HashMap<AxialCoord, TileOccupant>,
    terrain_map: &HashMap<AxialCoord, i32>,
) {
    let mut hex_centre: Vec2 = grid_start_pos;
    let mut y_offset: f32 = 0.0;

    let mut hexes_travelled_on_x: u32 = 0; // ensures we alternate offsets properly

    // actual grid
    while hex_centre.x < grid_end_pos.x {
        hex_centre.y = grid_start_pos.y;

        while hex_centre.y < grid_end_pos.y {
            if hexes_travelled_on_x % 2 != 0 {
                y_offset = (hex_size * (3.0_f32).sqrt()) / 2.0;
            } else {
                y_offset = 0.0;
            }

            draw_hexagon(
                hex_centre.x,
                hex_centre.y + y_offset,
                hex_size - hex_border,
                hex_border,
                false,
                inner_colour,
                GREEN,
            );
            hex_centre.y += (3.0_f32).sqrt() * hex_size;
        }
        hex_centre.x += 1.5 * hex_size;
        hexes_travelled_on_x += 1;
    }

    // terrain
    for (coordinate, terrain_cost) in terrain_map.iter() {
        let draw_coordinate = AxialCoord::axial_to_pixel(coordinate, hex_size);
        const secret_fake_i32_max: i32 = i16::MAX as i32;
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
            &secret_fake_i32_max => draw_hexagon(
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
    for (coordinate, occupant) in object_map.iter() {
        let draw_coordinate = AxialCoord::axial_to_pixel(coordinate, hex_size);
        match occupant {
            TileOccupant::Unit => draw_hexagon(
                draw_coordinate.x + grid_start_pos.x,
                draw_coordinate.y + grid_start_pos.y,
                hex_size - hex_border,
                0.0,
                false,
                WHITE,
                RED,
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
        let mut s: i32 = rounded_s as i32;

        // get changes
        let diff_q = (rounded_q - unrounded_q).abs();
        let diff_r = (rounded_r - unrounded_r).abs();
        let diff_s = (rounded_s - unrounded_s).abs();

        // find largest change
        if diff_q > diff_r && diff_q > diff_s {
            q = -r - s;
        } else if diff_r > diff_s {
            r = -q - s;
        } else {
            s = -q - r;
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
}
