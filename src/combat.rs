use crate::types::*;
use fastrand::*;

pub fn handle_attack(attacker: &mut Unit, defender: &mut Unit) {
    if defender.health > 0.0 && attacker.health > 0.0 {
        if attacker.position.distance_to(defender.position) < 1 {
            defender.health -= attacker.attack_power * f32();
            attacker.health -= defender.defence_power * f32();
            attacker.active_action = Action::Idle;
        }
    }
}
