use crate::hex_utils::*;
use macroquad::prelude::*;
use std::collections::*;

// hardcoded primes for hashing (from planetmath.org/goodhashtableprimes)
const PRIME_1: u64 = 196613;
const PRIME_2: u64 = 393241;
const PRIME_3: u64 = 786433;

pub fn fill_terrain_procedurally(terrain_map: &mut HashMap<AxialCoord, i32>, seed: u64) {
    for q in -10..=10 {
        for r in -10..=10 {
            if ((-q - r) as i32).abs() <= 10 {
                let mut position_hash: u64 = ((q as u64).wrapping_mul(PRIME_1))
                    ^ ((r as u64).wrapping_mul(PRIME_2))
                    ^ (seed.wrapping_mul(PRIME_3));
                position_hash ^= position_hash >> 16;
                let predicted_height: i32 = (position_hash % 5) as i32;
                if predicted_height == 2 {
                    terrain_map.insert(AxialCoord::new(q, r), 2);
                } else if predicted_height == 0 {
                    terrain_map.insert(AxialCoord::new(q, r), i16::MAX as i32);
                } else {
                    terrain_map.insert(AxialCoord::new(q, r), 1);
                }
            }
        }
    }
}
