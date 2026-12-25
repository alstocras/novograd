use crate::prelude::*;

pub fn handle_attack(attacker: &mut Unit, defender: &mut Unit) {
    if defender.health > 0.0
        && attacker.health > 0.0
        && attacker.position.distance_to(defender.position) <= 1
    {
        defender.health -= attacker.attack_power * f32();
        attacker.health -= defender.defence_power * f32();
        attacker.movement_points -= 1.0;
        attacker.active_action = Action::Idle;
        println!("defender health: {}", defender.health)
    }
}

pub fn attack_handler_wrapper(present_units: &mut [Unit]) {
    let mut defender_index: Option<usize> = None;
    let mut attacker_index: Option<usize> = None;
    let mut attacker_target: Option<AxialCoord> = None;
    for (index, unit) in present_units.iter_mut().enumerate() {
        if unit.want_to_attack_tile.is_some() {
            attacker_index = Some(index);
            attacker_target = unit.want_to_attack_tile;
        }
    }

    if attacker_target.is_some() {
        defender_index = present_units
            .iter()
            .position(|unit| unit.position == attacker_target.unwrap());
    }
    if attacker_target.is_some()
        && let Some(attacker_index_actual) = attacker_index
        && attacker_index != defender_index
    {
        let bigger_between_attack_index_and_defend_index: usize =
            attacker_index_actual.max(defender_index.unwrap());
        let (left_split, right_split) =
            present_units.split_at_mut(bigger_between_attack_index_and_defend_index);
        if bigger_between_attack_index_and_defend_index == attacker_index.unwrap() {
            handle_attack(
                &mut right_split[0],
                &mut left_split[defender_index.unwrap()],
            );
            present_units[attacker_index.unwrap()].want_to_attack_tile = None;
        } else {
            handle_attack(
                &mut left_split[attacker_index.unwrap()],
                &mut right_split[0],
            );
            present_units[attacker_index.unwrap()].want_to_attack_tile = None;
        }
    }
}
