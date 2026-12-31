use crate::prelude::*;

pub struct Palette {
    pub base: Color,
    pub text: Color,
}

impl Palette {
    pub const MACCHIATO: Self = Self {
        base: Color::from_hex(0x24273a),
        text: Color::from_hex(0xcad3f5),
    };
}

pub fn draw_unit_ui(selected_unit_index: &Option<usize>, present_units: &[Unit], theme: &Palette) {
    if let Some(index_unwrapped) = selected_unit_index {
        let active_unit = present_units[*index_unwrapped];

        let movement_points_label = format!("MP: {}", active_unit.movement_points);
        let mp_dimensions = measure_text(&movement_points_label, None, 40, 1.0);

        let health_label = format!("HP: {}", active_unit.health.round());
        let hp_dimensions = measure_text(&health_label, None, 40, 1.0);

        let type_label = format!("{:?}", active_unit.type_of_unit);
        let tl_dimensions = measure_text(&type_label, None, 40, 1.0);

        let bg_width: f32 = screen_width();
        let bg_height: f32 = mp_dimensions.height * 2.0;

        // base bottom rectangle
        draw_rectangle(
            0.0,
            screen_height() - bg_height,
            bg_width,
            bg_height,
            theme.base,
        );

        // unit-related info
        draw_text(
            &movement_points_label,
            10.0,
            screen_height() - bg_height + mp_dimensions.height + 10.0,
            40.0,
            theme.text,
        );
        draw_text(
            &health_label,
            bg_width / 3.0 - hp_dimensions.width / 2.0,
            screen_height() - bg_height + hp_dimensions.height + 10.0,
            40.0,
            theme.text,
        );
        draw_text(
            &type_label,
            bg_width - tl_dimensions.width - 10.0,
            screen_height() - bg_height + tl_dimensions.height,
            40.0,
            theme.text,
        );
    }
}

pub fn draw_main_ui(turns_done: u64, theme: &Palette) {
    let turns_label = format!("T{}", turns_done);
    let turns_dimen = measure_text(&turns_label, None, 60, 1.0);

    // main sidebar
    draw_rectangle(
        0.0,
        0.0,
        turns_dimen.width + 20.0,
        screen_height(),
        theme.base,
    );

    // actual info
    draw_text(
        &turns_label,
        10.0,
        10.0 + turns_dimen.height,
        60.0,
        theme.text,
    );
}

pub fn draw_city_ui(present_cities: &[City], selected_city_index: &Option<usize>) {
    if let Some(city_index) = selected_city_index {}
}
