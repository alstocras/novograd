use macroquad::prelude::*;

pub fn handle_panning(camera: &mut Camera2D) {
    let mouse_change = mouse_delta_position();
    if is_mouse_button_down(MouseButton::Right) && mouse_change.length_squared() > 0.0 {
        camera.target.x -= mouse_change.x;
        camera.target.y -= mouse_change.y;
    }
}
