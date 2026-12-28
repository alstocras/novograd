use crate::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Action {
    #[default]
    Idle,
    MoveUnit,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Unit {
    pub position: AxialCoord,
    pub movement_points: f32,
    pub max_movement_points: f32,
    pub state: UnitState,
    pub target_hex_if_moving: Option<AxialCoord>,
    pub active_action: Action,
    pub health: f32,
    pub allegiance: Allegiance,
    pub attack_power: f32,
    pub defence_power: f32,
    pub want_to_attack_tile: Option<AxialCoord>,
    pub is_selected: bool,
    pub type_of_unit: UnitType,
    pub build_cost: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum UnitState {
    #[default]
    Idle,
    Moving,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Allegiance {
    #[default]
    Player,
    Enemy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum UnitType {
    #[default]
    CityFounder,
    BigArmourDefender,
    LightFastAttacker,
}

pub fn make_unit_move(present_units: &mut [Unit], selected_unit_index: &Option<usize>) {
    present_units[selected_unit_index.unwrap()].active_action = Action::MoveUnit;
}

pub fn handle_unit_selection(
    present_units: &mut [Unit],
    hex_size: f32,
    camera: &Camera2D,
    selected_unit_index: &mut Option<usize>,
) {
    let clicked_hex: AxialCoord =
        AxialCoord::pixel_to_axial(camera.screen_to_world(mouse_position().into()), hex_size);
    for (index, unit) in present_units.iter_mut().enumerate() {
        if unit.position == clicked_hex
            && unit.allegiance == Allegiance::Player
            && unit.active_action == Action::Idle
        {
            unit.is_selected = true;
            *selected_unit_index = Some(index);
            println!("selecting {:?}", unit);
        }
    }
}

pub fn handle_unit_deselection(
    present_units: &mut [Unit],
    selected_unit_index: &mut Option<usize>,
) {
    for (index, unit) in present_units.iter_mut().enumerate() {
        if let Some(selected_unit_index_unwrapped) = selected_unit_index
            && *selected_unit_index_unwrapped != index
        {
            unit.is_selected = false;
            *selected_unit_index = None;
        }
    }
}

pub fn sync_index_and_bool(units: &mut [Unit], selected_unit_index: &mut Option<usize>) {
    for (index, unit) in units.iter().enumerate() {
        if unit.is_selected {
            *selected_unit_index = Some(index);
        }
    }
}

pub fn update_unit_map(units: &mut [Unit], unit_map: &mut HashMap<AxialCoord, Unit>) {
    for unit in units {
        unit_map.insert(unit.position, *unit);
    }
}

pub fn force_deselect_unit(units: &mut [Unit], selected_unit_index: &mut Option<usize>) {
    units[selected_unit_index.unwrap()].is_selected = false;
    units[selected_unit_index.unwrap()].active_action = Action::Idle;
    *selected_unit_index = None;
}

impl Unit {
    pub fn init_unit_based_on_type(&mut self) {
        let attack_power: f32;
        let defence_power: f32;
        let health: f32;
        let max_movement_points: f32;
        let build_cost: f32;

        match self.type_of_unit {
            UnitType::CityFounder => {
                attack_power = 0.0;
                defence_power = 1.0;
                health = 20.0;
                max_movement_points = 2.0;
                build_cost = 15.0;
            }
            UnitType::BigArmourDefender => {
                attack_power = 1.0;
                defence_power = 10.0;
                health = 30.0;
                max_movement_points = 1.0;
                build_cost = 30.0;
            }
            UnitType::LightFastAttacker => {
                attack_power = 10.0;
                defence_power = 1.0;
                health = 15.0;
                max_movement_points = 5.0;
                build_cost = 10.0;
            }
        };
        self.movement_points = max_movement_points;
        self.max_movement_points = max_movement_points;
        self.health = health;
        self.attack_power = attack_power;
        self.defence_power = defence_power;
        self.build_cost = build_cost;
    }
}
