use macroquad::{
    input::{is_key_down, KeyCode},
    text::{draw_text, measure_text},
    window::{screen_height, screen_width},
};
use shared::const_def::{CONTINUE, QUIT};

use crate::{color_def::TEXT_COLOR, game::Game};

impl Game {
    pub fn draw_loading_screen(&mut self, tick: i32) -> u8 {
        let x = self.nb_dots;
        if tick == 0 {
            self.nb_dots = (x + 1) % 4;
        }
        let dots = ".".repeat(self.nb_dots as usize);
        let text = format!("LOADING{}", dots);
        let font_size = 40.0;
        let text_size = measure_text(&text, None, font_size as u16, 1.0);
        let reference = "LOADING...";
        let reference_size = measure_text(reference, None, font_size as u16, 1.0);
        draw_text(
            &text,
            screen_width() / 2.0 - reference_size.width / 2.0,
            screen_height() / 2.0 + text_size.height / 2.0,
            font_size,
            TEXT_COLOR,
        );
        if is_key_down(KeyCode::Escape) {
            return QUIT;
        }
        CONTINUE
    }
}
