use crate::hex_utils::*;
use macroquad::prelude::*;
use std::collections::*;

const PRIME_1: u64 = 196613;
const PRIME_2: u64 = 393241;
const PRIME_3: u64 = 786433;

pub fn fill_terrain_procedurally(terrain_map: &mut HashMap<AxialCoord, i32>, seed: u64) {
    let mut heights_map: HashMap<AxialCoord, i32> = HashMap::new();
    for (coordinate, _height) in terrain_map.iter() {
        let position_hash: u64 = ((coordinate.q as u64).wrapping_mul(PRIME_1))
            ^ ((coordinate.r as u64).wrapping_mul(PRIME_2))
            ^ (seed.wrapping_mul(PRIME_3));
        let predicted_height: i32 = (position_hash % 3) as i32;
        heights_map.insert(*coordinate, predicted_height);
    }
    for (coord, height) in heights_map.iter() {
        println!("coordinate: {:?}, height: {}", coord, height);
        terrain_map.insert(*coord, *height);
    }
}
