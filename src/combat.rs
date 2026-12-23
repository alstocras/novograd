use crate::types::*;
use fastrand::*;

pub fn handle_attack(attacker: &mut Unit, defender: &mut Unit) {
    if defender.health > 0.0 && attacker.health > 0.0 {
        if attacker.position.distance_to(defender.position) < 1 {
            defender.health -= attacker.attack_power;
            attacker.health -= defender.defence_power;
            attacker.movement_points -= 1.0;
            attacker.active_action = Action::Idle;
        }
    }
}
