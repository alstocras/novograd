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
    object_map: &HashMap<TileOccupant, AxialCoord>,
) {
    let mut hex_centre: Vec2 = grid_start_pos;
    let mut y_offset: f32 = 0.0;

    let mut hexes_travelled_on_x: u32 = 0; // ensures we alternate offsets properly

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
                hex_size,
                hex_border,
                false,
                inner_colour,
                outer_colour,
            );
            hex_centre.y += (3.0_f32).sqrt() * hex_size + hex_border;
        }
        y_offset += y_offset;
        hex_centre.x += 1.5 * hex_size + hex_border;
        hexes_travelled_on_x += 1;
    }
    for (occupant, coordinate) in object_map.iter() {
        let draw_coordinate = AxialCoord::axial_to_pixel(coordinate, hex_size, grid_start_pos);
        match occupant {
            TileOccupant::Unit => draw_hexagon(
                draw_coordinate.x + grid_start_pos.x,
                draw_coordinate.y + grid_start_pos.y,
                hex_size,
                hex_border,
                false,
                RED,
                RED,
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AxialCoord {
    q: i32,
    r: i32,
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

    pub fn axial_to_pixel(axial: &AxialCoord, hex_size: f32, grid_start_pos: Vec2) -> Vec2 {
        let mut cart_x = 1.5 * axial.q as f32 - grid_start_pos.x;
        let mut cart_y = ((3.0_f32).sqrt() * axial.q as f32) / 2.0
            + (3.0_f32).sqrt() * axial.r as f32
            - grid_start_pos.y;

        // scaling
        cart_x *= hex_size;
        cart_y *= hex_size;

        Vec2::new(cart_x, cart_y)
    }

    pub fn pixel_to_axial(pixel: Vec2, hex_size: f32, grid_start_pos: Vec2) -> AxialCoord {
        // undo scaling
        let cart_x = pixel.x / hex_size + grid_start_pos.x;
        let cart_y = pixel.y / hex_size + grid_start_pos.y;

        // convert to hex
        let q = 2.0 / 3.0 * cart_x;
        let r = -1.0 / 3.0 * cart_x + (3.0_f32).sqrt() * cart_y;

        AxialCoord::round_and_make_axial_coordinate(q, r)
    }
}
