use macroquad::{
    input::{is_key_pressed, KeyCode},
    text::{draw_text, measure_text},
    window::{screen_height, screen_width},
};
use shared::const_def::*;

use crate::{
    color_def::{BUTTON_COLOR, BUTTON_HOVER, TEXT_COLOR},
    drawing_utils::draw_button,
    game::Game,
};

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
        const INTERACTIONS: [(&str, &str, KeyCode); 2] = [
            ("Create Group [C]", "GROUP CREATE", KeyCode::C),
            ("Leave Group [L]", "GROUP LEAVE", KeyCode::L),
        ];

        let font_size = (FONT_SIZE * self.zoom) as u16;
        let spacing = 10.0 * self.zoom;
        let padding = 6.0 * self.zoom; // marge horizontale autour du texte

        // Largeur de chaque bouton (texte + marges)
        let widths: Vec<f32> = INTERACTIONS
            .iter()
            .map(|(text, _, _)| measure_text(text, None, font_size, 1.0).width + padding * 2.0)
            .collect();

        // Largeur totale de la rangée, espacements compris
        let total_width: f32 =
            widths.iter().sum::<f32>() + spacing * (INTERACTIONS.len() - 1) as f32;

        let mut x = center_x - total_width / 2.0;
        let y = center_y + line_gap / 2.0;
        let button_height = 2.0 * FONT_SIZE * self.zoom;

        for ((text, command, keycode), width) in INTERACTIONS.iter().zip(widths.iter()) {
            if draw_button(
                (x, y, *width, button_height, self.zoom),
                text,
                BUTTON_HOVER,
                BUTTON_COLOR,
                TEXT_COLOR,
                true,
            ) || is_key_pressed(*keycode)
            {
                self.send_command(command);
            }
            x += width + spacing;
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
