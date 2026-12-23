use crate::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Idle,
    MoveUnit,
    Selected,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub position: AxialCoord,
    pub movement_points: f32,
    pub state: UnitState,
    pub target_hex_if_moving: Option<AxialCoord>,
    pub active_action: Action,
    pub health: f32,
    pub allegiance: Allegiance,
    pub attack_power: f32,
    pub defence_power: f32,
    pub want_to_attack_tile: Option<AxialCoord>,
    pub is_selected_for_drawing: bool,
    pub type_of_unit: UnitType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitState {
    Idle,
    Moving,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Allegiance {
    Player,
    Enemy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitType {
    CityFounder,
    BigArmourDefender,
    LightFastAttacker,
}
