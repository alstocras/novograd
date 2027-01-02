use crate::prelude::*;

pub fn calculate_city_borders(
    cities: &[City],
    control_map: &mut HashMap<AxialCoord, Allegiance>,
    hex_size: f32,
) {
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
    for city in cities {
        let centre: AxialCoord = city.location;
        control_map.insert(centre, Allegiance::Player);
        for (index, neighbour_vector) in neighbour_vectors.iter().enumerate() {
            let neighbour =
                AxialCoord::new(centre.q + neighbour_vector.q, centre.r + neighbour_vector.r);
            control_map.insert(neighbour, Allegiance::Player);
        }
    }
}
