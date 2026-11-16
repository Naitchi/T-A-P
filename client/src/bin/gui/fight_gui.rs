use crate::{drawing_utils::*, game::Game};
use macroquad::prelude::*;
use shared::const_def::*;
use shared::struct_fight::Fight;
use shared::struct_fight::Status::{RUNNING, WAITING4START};

impl Game {
    fn select_entity_fight(&mut self) {
        let Some(fight) = &self.fight_scene else {
            return;
        };
        let select_color = Color::new(2.0, 0.5, 0.5, 0.5);
        let transparancy = Color::new(0.78, 0.78, 0.78, 0.00);
        for (i, fighter) in fight.blue.iter().enumerate() {
            if fighter.name == self.player.name {
                let (x, y) = self.player.fight_pos;
                if draw_button(
                    x * PIX_PER_CELL * self.zoom,
                    y * PIX_PER_CELL * self.zoom,
                    PIX_PER_CELL * self.zoom,
                    PIX_PER_CELL * self.zoom,
                    "",
                    self.zoom,
                    select_color,
                    transparancy,
                    transparancy,
                ) {
                    self.target = Some(self.player.id.clone());
                }
            } else if let Some(entity) = self
                .entities
                .iter()
                .find(|entity| entity.name == fighter.name)
            {
                let (x, y) = entity.fight_pos;
                if draw_button(
                    x * PIX_PER_CELL * self.zoom,
                    y * PIX_PER_CELL * self.zoom,
                    PIX_PER_CELL * self.zoom,
                    PIX_PER_CELL * self.zoom,
                    "",
                    self.zoom,
                    select_color,
                    transparancy,
                    transparancy,
                ) {
                    self.target = Some(entity.id.clone());
                }
            }
        }
        for (i, fighter) in fight.red.iter().enumerate() {
            if fighter.name == self.player.name {
                let (x, y) = self.player.fight_pos;
                if draw_button(
                    x * PIX_PER_CELL * self.zoom,
                    y * PIX_PER_CELL * self.zoom,
                    PIX_PER_CELL * self.zoom,
                    PIX_PER_CELL * self.zoom,
                    "",
                    self.zoom,
                    select_color,
                    transparancy,
                    transparancy,
                ) {
                    self.target = Some(self.player.id.clone());
                }
            } else if let Some(entity) = self
                .entities
                .iter()
                .find(|entity| entity.name == fighter.name)
            {
                let (x, y) = entity.fight_pos;
                if draw_button(
                    x * PIX_PER_CELL * self.zoom,
                    y * PIX_PER_CELL * self.zoom,
                    PIX_PER_CELL * self.zoom,
                    PIX_PER_CELL * self.zoom,
                    "",
                    self.zoom,
                    select_color,
                    transparancy,
                    transparancy,
                ) {
                    self.target = Some(entity.id.clone());
                }
            }
        }
    }

    pub fn fight_action_menu(
        &mut self,
        min_width: f32,
        min_height: f32,
        rect_width: f32,
        rect_height: f32,
        target_opt: Option<String>,
    ) {
        let Some(fight) = &self.fight_scene.clone() else {
            return;
        };
        if let Some(player_turn) = fight.player_turn.clone() {
            if player_turn == self.player.id.clone() {
                self.select_entity_fight();
            };
        }
        let title = "ACTIONS";
        let title_size = measure_text(title, None, (10.0 * self.zoom) as u16, 1.0);
        draw_text(
            title,
            min_width + (rect_width - title_size.width) / 2.0,
            min_height + title_size.height,
            10.0 * self.zoom,
            WHITE,
        );
        let y = min_height + title_size.height;
        if fight.status == WAITING4START {
            if let Some(command) =
                draw_command_buttons(min_width, y, self.zoom, None, "Ready", "ATTACK READY")
            {
                self.send_command(&command);
            }
        } else if let Some(player_turn) = fight.player_turn.clone() {
            if self.player.id == player_turn {
                if let Some(target) = target_opt {
                    if let Some(command) = draw_command_buttons(
                        min_width,
                        y,
                        self.zoom,
                        Some(target),
                        "Attack",
                        "ATTACK",
                    ) {
                        self.send_command(&command);
                    }
                } else if fight.status == RUNNING {
                    let text = "Select a target";
                    let text_size = measure_text(text, None, (10.0 * self.zoom) as u16, 1.0);
                    draw_text(
                        text,
                        min_width + (rect_width - text_size.width) / 2.0,
                        y + text_size.height,
                        10.0 * self.zoom,
                        WHITE,
                    );
                }
            } else {
                let text = &format!("{}'s turn", player_turn);
                let text_size = measure_text(text, None, (10.0 * self.zoom) as u16, 1.0);
                draw_text(
                    text,
                    min_width + (rect_width - text_size.width) / 2.0,
                    y + text_size.height,
                    10.0 * self.zoom,
                    WHITE,
                );
            }
        };
    }
}
