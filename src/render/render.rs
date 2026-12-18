use jiff::{Timestamp};

use crate::clock::clock::City;
use crate::render::font::{GLYPH_HEIGHT, draw_text, text_width};
use crate::render::image::{SCREEN_SIZE};

pub const MAX_CITIES: usize = 4;
pub const ROW_HEIGHT: usize = SCREEN_SIZE / MAX_CITIES;
pub const MARGIN: usize = 2;

const CITY_COLOURS: [[u8; 3]; 4] = [
    [0, 160, 255],    // blue
    [255, 160, 0],    // orange
    [0, 220, 120],    // green
    [255, 80, 160],   // pink
];

pub fn render_world_clock(cities: &[City], now: Timestamp) -> Result<Vec<u8>, String> {
    if cities.is_empty() {
        return Err("at least one city must be rendered".to_string());
    }

    if cities.len() > MAX_CITIES {
        return Err(format!(
            "at most {MAX_CITIES} cities fit on a {SCREEN_SIZE}x{SCREEN_SIZE} display"
        ));    
    }

    let mut pixels = vec![0u8; SCREEN_SIZE * SCREEN_SIZE * 3];

    for (index, city) in cities.iter().enumerate() {
        let row_y = index * ROW_HEIGHT;
        let text_y = row_y + (ROW_HEIGHT - GLYPH_HEIGHT) / 2;
        let local = city.local_time(now);
        let colour = CITY_COLOURS[index % CITY_COLOURS.len()];

        draw_text(&mut pixels, SCREEN_SIZE, SCREEN_SIZE, MARGIN, text_y, &city.code, colour, 1);

        let time_text = local.strftime("%H:%M").to_string();
        let time_x = SCREEN_SIZE - MARGIN - text_width(&time_text, 1);

        draw_text(&mut pixels, SCREEN_SIZE, SCREEN_SIZE, time_x, text_y, &time_text, colour, 1);
    }

    return Ok(pixels);
}