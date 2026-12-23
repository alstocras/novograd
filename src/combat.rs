use crate::types::*;
use fastrand::*;
use macroquad::prelude::*;

pub fn handle_attack(attacker: &mut Unit, defender: &mut Unit) {
    while attacker.health != 0.0 || defender.health != 0.0 {
        attacker.health -= defender.defence_power * f32();
        defender.health -= attacker.attack_power * f32();
    }
}
