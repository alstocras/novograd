use crate::prelude::*;

pub fn end_drawing(present_units: &mut Vec<Unit>, unit_map: &mut HashMap<AxialCoord, Unit>) {
    present_units.retain(|unit| unit.health > 0.0); // clear dead units
    for unit in present_units.iter_mut() {
        unit.want_to_attack_tile = None;
    }
    unit_map.clear();
    set_default_camera();
}

pub fn end_turn(present_units: &mut [Unit], turns_done: &mut u64) {
    println!("turn done!");
    for unit in present_units.iter_mut() {
        unit.movement_points = unit.max_movement_points;
    }
    *turns_done += 1;
}
