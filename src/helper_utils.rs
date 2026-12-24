use crate::prelude::*;

pub fn end_game_drawing_segment(
    present_units: &mut Vec<Unit>,
    unit_map: &mut HashMap<AxialCoord, Unit>,
) {
    present_units.retain(|unit| unit.health > 0.0); // clear dead units
    for unit in present_units.iter_mut() {
        unit.want_to_attack_tile = None;
    }
    unit_map.clear();
    set_default_camera();
}
