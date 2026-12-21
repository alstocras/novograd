use crate::hex_utils::*;
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TileOccupant {
    Unit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Idle,
    MoveUnit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub position: AxialCoord,
    pub movement_points: f32,
    pub state: UnitState,
    pub target_hex_if_moving: Option<AxialCoord>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitState {
    Idle,
    Moving,
}
