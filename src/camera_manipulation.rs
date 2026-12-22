use macroquad::prelude::*;

pub fn handle_panning(camera_position: &mut Vec2, camera: &Camera2D) {
    let mouse_change = mouse_delta_position();
    if is_mouse_button_down(MouseButton::Middle) && mouse_change.length_squared() > 0.0 {
        camera_position.x += mouse_change.x / camera.zoom.x;
        camera_position.y += mouse_change.y / camera.zoom.y;
    }
}

pub fn handle_zooming(camera_zoom: &mut f32, camera_position: &mut Vec2, camera: &mut Camera2D) {
    let (_wheel_x, wheel_y) = mouse_wheel();
    let mut old_zoom: f32 = *camera_zoom;
    let mouse_pos_screen: Vec2 = Vec2::from(mouse_position());

    if wheel_y != 0.0 {
        let step = wheel_y.clamp(-1.0, 1.0);
        *camera_zoom *= (1.15_f32).powf(step);
        *camera_position += mouse_pos_screen * (1.0 / old_zoom - 1.0 / *camera_zoom);
    }
}
