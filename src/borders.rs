use crate::prelude::*;

pub fn calculate_city_borders(
    cities: &[City],
    control_map: &mut HashMap<AxialCoord, Allegiance>,
    hex_size: f32,
) {
    let neighbour_vectors: [AxialCoord; 6] = [
        AxialCoord::new(0, -1),
        AxialCoord::new(1, -1),
        AxialCoord::new(1, 0),
        AxialCoord::new(0, 1),
        AxialCoord::new(-1, 1),
        AxialCoord::new(-1, 0),
    ];
    let corner_directions: [Vec2; 6] = [
        vec2(1.0, 0.0),
        vec2(0.5, 0.866),
        vec2(-0.5, 0.866),
        vec2(-1.0, 0.0),
        vec2(-0.5, -0.866),
        vec2(0.5, -0.866),
    ];
    for city in cities {
        let centre: AxialCoord = city.location;
        control_map.insert(centre, Allegiance::Player);
        for (index, neighbour_vector) in neighbour_vectors.iter().enumerate() {
            let neighbour =
                AxialCoord::new(centre.q + neighbour_vector.q, centre.r + neighbour_vector.r);
            control_map.insert(neighbour, Allegiance::Player);
        }
    }
    for (coordinate, allegiance) in control_map.iter() {
        for (index, neighbour_vector) in neighbour_vectors.iter().enumerate() {
            let neighbour = AxialCoord::new(
                coordinate.q + neighbour_vector.q,
                coordinate.r + neighbour_vector.r,
            );

            if Some(allegiance) != control_map.get(&neighbour) {
                let centre: AxialCoord = *coordinate;
                let draw_point_a =
                    centre.axial_to_pixel(hex_size) + corner_directions[index] * hex_size;
                let draw_point_b =
                    centre.axial_to_pixel(hex_size) + corner_directions[(index + 1) % 6] * hex_size;
                draw_line(
                    draw_point_a.x,
                    draw_point_a.y,
                    draw_point_b.x,
                    draw_point_b.y,
                    3.0,
                    RED,
                );
            }
        }
    }
}
