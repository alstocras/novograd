use crate::prelude::*;

pub fn draw_ui() {
    let width: f32 = screen_width();
    let height: f32 = 100.0;

    // base bottom rectangle
    draw_rectangle(
        0.0,
        screen_height() - height,
        width,
        height,
        Color::from_hex(0x24273a),
    )
}
