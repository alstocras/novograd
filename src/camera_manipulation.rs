use macroquad::prelude::*;

pub fn handle_panning(camera_position: &mut Vec2, camera: &Camera2D) {
    let mouse_change = mouse_delta_position();
    if is_mouse_button_down(MouseButton::Middle) && mouse_change.length_squared() > 0.0 {
        camera_position.x += mouse_change.x / camera.zoom.x;
        camera_position.y += mouse_change.y / camera.zoom.y;
    }
}
