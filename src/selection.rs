use crate::prelude::*;

pub fn handle_unit_selection(
    present_units: &mut Vec<Unit>,
    selected_unit_index: &mut Option<usize>,
    pathfinding_checked_hexes: &mut HashMap<AxialCoord, Vec<AxialCoord>>,
    camera: &Camera2D,
    index_you_will_not_unselect: &mut usize,
    hex_size: f32,
) {
    // select all the units that can be automatically moved
    for (index, unit) in present_units.iter_mut().enumerate() {
        if *selected_unit_index == None
            && unit.state == UnitState::Idle
            && unit.allegiance == Allegiance::Player
        {
            *selected_unit_index = Some(index);
            unit.is_selected_for_drawing = true;
            pathfinding_checked_hexes.clear();
        }
    }

    // manual selection
    for (index, unit) in present_units.iter_mut().enumerate() {
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse_pos_unprojected = camera.screen_to_world(mouse_position().into());
            if AxialCoord::pixel_to_axial(
                Vec2::new(mouse_pos_unprojected.x, mouse_pos_unprojected.y),
                hex_size,
            ) == unit.position
                && unit.allegiance == Allegiance::Player
            {
                unit.active_action = Action::Selected;
                *selected_unit_index = Some(index);
                pathfinding_checked_hexes.clear();
                *index_you_will_not_unselect = index;
                unit.is_selected_for_drawing = true;
            }
        }
    }
    for (index, unit) in &mut present_units.iter_mut().enumerate() {
        if index != *index_you_will_not_unselect {
            unit.is_selected_for_drawing = false;
            unit.active_action = Action::Idle;
        }
    }
}
