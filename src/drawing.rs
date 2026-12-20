use macroquad::prelude::*;

// little wrapper function to draw the entire grid
pub fn draw_hex_grid(
    grid_start_pos: Vec2,
    grid_end_pos: Vec2,
    hex_size: f32,
    hex_border: f32,
    are_hexes_vertical: bool,
    inner_colour: Color,
    outer_colour: Color,
) {
    let mut hex_centre = grid_start_pos;
    while (hex_centre.x < grid_end_pos.x) || (hex_centre.y < grid_end_pos.y) {
        draw_hexagon(
            hex_centre.x,
            hex_centre.y,
            hex_size,
            hex_border,
            are_hexes_vertical,
            inner_colour,
            outer_colour,
        );
        if are_hexes_vertical == true {
            hex_centre.x += (3.0_f32).sqrt() * hex_size;
            hex_centre.y += 1.5 * hex_size;
        } else {
            hex_centre.x += 1.5 * hex_size;
            hex_centre.y += (3.0_f32).sqrt() * hex_size;
        }
    }
}
