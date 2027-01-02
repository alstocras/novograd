use crate::prelude::*;

pub fn calculate_city_borders(cities: &[City], control_map: &mut HashMap<AxialCoord, Allegiance>) {
    let neighbour_vectors: [AxialCoord; 6] = [
        AxialCoord::new(1, 0),
        AxialCoord::new(0, 1),
        AxialCoord::new(-1, 1),
        AxialCoord::new(-1, 0),
        AxialCoord::new(0, -1),
        AxialCoord::new(1, -1),
    ];
    for city in cities {
        let centre: AxialCoord = city.location;
        control_map.insert(centre, Allegiance::Player);
        for neighbour_vector in neighbour_vectors.iter() {
            let neighbour =
                AxialCoord::new(centre.q + neighbour_vector.q, centre.r + neighbour_vector.r);
            control_map.insert(neighbour, Allegiance::Player);
        }
    }
}
