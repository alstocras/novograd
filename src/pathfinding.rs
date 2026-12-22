use crate::hex_utils::*;
use crate::types::*;
use macroquad::prelude::*;
use std::collections::*;

pub fn find_path_and_move(
    end_coord: AxialCoord,
    terrain: &HashMap<AxialCoord, i32>,
    unit_to_move: &mut Unit,
) {
    let mut dist_and_coord_cost_map: HashMap<AxialCoord, i32> = HashMap::new();
    let neighbour_vectors: [AxialCoord; 6] = [
        AxialCoord::new(0, -1),
        AxialCoord::new(1, -1),
        AxialCoord::new(1, 0),
        AxialCoord::new(0, 1),
        AxialCoord::new(-1, 1),
        AxialCoord::new(-1, 0),
    ];
    for neighbour_vector in neighbour_vectors {
        let neighbour = AxialCoord::new(
            unit_to_move.position.q + neighbour_vector.q,
            unit_to_move.position.r + neighbour_vector.r,
        );

        if terrain.contains_key(&neighbour) {
            // calculate the s part (from the axials)
            let neighbour_s = -neighbour.q - neighbour.r;
            let target_s = -end_coord.q - end_coord.r;

            // get diffs (distance)
            let q_diff = (end_coord.q - neighbour.q).abs();
            let r_diff = (end_coord.r - neighbour.r).abs();
            let s_diff = (target_s - neighbour_s).abs();

            // score calc
            let largest_diff = q_diff.max(r_diff).max(s_diff);
            let tile_cost = terrain.get(&neighbour);
            let score: i32;
            if tile_cost != None {
                score = largest_diff + tile_cost.unwrap();
            } else {
                score = largest_diff + 1;
            }
            dist_and_coord_cost_map.insert(neighbour, score);
        }
    }
    let mut best_score: i32 = i32::MAX;
    let mut best_tile: AxialCoord = AxialCoord::new(0, 0);
    for (tile, cost) in dist_and_coord_cost_map.iter() {
        if cost < &best_score {
            best_score = *cost;
            best_tile = *tile;
        }
    }
    if unit_to_move.movement_points > 0.0 {
        unit_to_move.position = best_tile;
        if terrain.get(&best_tile) != None {
            unit_to_move.movement_points -= *terrain.get(&best_tile).unwrap() as f32;
        } else {
            unit_to_move.movement_points -= 1.0;
        }
    } else {
        println!("cannot move!");
    }
}

pub fn find_path_dry_run(
    end_coord: AxialCoord,
    terrain: &HashMap<AxialCoord, i32>,
    unit_to_move: &mut Unit,
    paths_checked: &mut HashMap<AxialCoord, Vec<AxialCoord>>,
) -> Vec<AxialCoord> {
    let mut current_tile: AxialCoord = unit_to_move.position;
    let mut dist_and_coord_cost_map: HashMap<AxialCoord, i32> = HashMap::new();
    let neighbour_vectors: [AxialCoord; 6] = [
        AxialCoord::new(0, -1),
        AxialCoord::new(1, -1),
        AxialCoord::new(1, 0),
        AxialCoord::new(0, 1),
        AxialCoord::new(-1, 1),
        AxialCoord::new(-1, 0),
    ];
    let mut tiles_to_step_through: Vec<AxialCoord> = Vec::new();
    tiles_to_step_through.push(current_tile);
    let mut checks_done: u128 = 0;
    if paths_checked.contains_key(&end_coord) {
        return paths_checked.get(&end_coord).unwrap().clone().clone();
    } else {
        while current_tile != end_coord {
            for neighbour_vector in neighbour_vectors {
                let neighbour = AxialCoord::new(
                    current_tile.q + neighbour_vector.q,
                    current_tile.r + neighbour_vector.r,
                );

                if terrain.contains_key(&neighbour) {
                    // calculate the s part (from the axials)
                    let neighbour_s = -neighbour.q - neighbour.r;
                    let target_s = -end_coord.q - end_coord.r;

                    // get diffs (distance)
                    let q_diff = (end_coord.q - neighbour.q).abs();
                    let r_diff = (end_coord.r - neighbour.r).abs();
                    let s_diff = (target_s - neighbour_s).abs();

                    // score calc
                    let largest_diff = q_diff.max(r_diff).max(s_diff);
                    let tile_cost = terrain.get(&neighbour);
                    let score: i32;
                    if tile_cost != None {
                        score = largest_diff + tile_cost.unwrap();
                    } else {
                        score = largest_diff + 1;
                    }
                    dist_and_coord_cost_map.insert(neighbour, score);
                }
            }
            let mut best_score: i32 = i32::MAX;
            let mut best_tile: AxialCoord = AxialCoord::new(0, 0);
            for (tile, cost) in dist_and_coord_cost_map.iter() {
                if cost < &best_score {
                    best_score = *cost;
                    best_tile = *tile;
                }
            }
            if checks_done > 200 {
                break;
            }
            tiles_to_step_through.push(best_tile);
            current_tile = best_tile;
            checks_done += 1;
        }
        paths_checked.insert(end_coord, tiles_to_step_through.clone());
        tiles_to_step_through
    }
}
