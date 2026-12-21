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
        let draw_coordinate = AxialCoord::axial_to_pixel(coordinate, hex_size);
        println!("coord to draw: {:?}", draw_coordinate);
        match occupant {
            TileOccupant::Player => draw_hexagon(
                draw_coordinate.x,
                draw_coordinate.y,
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
    q: u32,
    r: u32,
}

impl AxialCoord {
    pub fn new(q: u32, r: u32) -> Self {
        Self { q, r }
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
}
