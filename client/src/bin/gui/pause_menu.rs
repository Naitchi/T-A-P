use macroquad::{
    input::{is_key_pressed, KeyCode},
    text::{draw_text, measure_text},
    window::{screen_height, screen_width},
};
use shared::const_def::*;

use crate::{color_def::TEXT_COLOR, game::Game};

impl Game {
    pub fn draw_pause_menu(&self) -> u8 {
        let center_x = screen_width() / 2.0;
        let center_y = screen_height() / 2.0;

        self.draw_centered_text("PAUSE", center_x, center_y, FONT_SIZE + 10.0);

        let line_gap = 30.0 * self.zoom;
        let hints = ["[Entree / Echap]  Continuer", "[Q]  Quitter"];
        for (i, hint) in hints.iter().enumerate() {
            let y = center_y + line_gap * (i as f32 + 2.0);
            self.draw_centered_text(hint, center_x, y, FONT_SIZE);
        }

        if is_key_pressed(KeyCode::Q) {
            QUIT
        } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
            CONTINUE
        } else {
            BREAK
        }
    }

    fn draw_centered_text(&self, text: &str, x: f32, y: f32, base_size: f32) {
        let font_size = (base_size * self.zoom).round();
        let size = measure_text(text, None, font_size as u16, 1.0);
        draw_text(
            text,
            x - size.width / 2.0,
            y + size.height / 2.0,
            font_size,
            TEXT_COLOR,
        );
    }
}
