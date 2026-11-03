use std::any::Any;

use crate::assets::is_a_door;
use crate::drawing_utils::draw_button;
use crate::{game::Game, graphical_entity::GraphicEntity};
use macroquad::prelude::*;
use shared::const_def::*;
use shared::tiles_enum::*;

impl Game {
    pub fn draw_interaction_menu(&self) {
        for entity in self.entities.iter() {
            if self.dist(entity.pos, self.player.pos) <= 1.0 {
                let rev = entity.pos.0 - self.player.pos.0;
                self.draw_pnj_menu(entity);
            }
        }
        let (x, y) = self.player.pos;
        let (mx, my) = (x.round() as usize, y.round() as usize);
        for y in my.saturating_sub(1)..=(my + 1) {
            if y >= self.map_objects.len() {
                continue;
            }
            for x in mx.saturating_sub(1)..=(mx + 1) {
                if x >= self.map_objects[0].len() {
                    continue;
                }
                for tile in self.map_objects[y][x].iter() {
                    if is_a_door(&tile) {
                        self.draw_door_menu(x, y);
                    }
                }
            }
        }
    }

    fn draw_door_menu(&self, x: usize, y: usize) {
        let text = "Open";
        let text_width = measure_text(text, None, (FONT_SIZE * self.zoom) as u16, 1.0).width;
        if draw_button(
            x as f32 * PIX_PER_CELL * self.zoom + 10.0 * self.zoom,
            y as f32 * PIX_PER_CELL * self.zoom,
            text_width,
            FONT_SIZE * self.zoom,
            text,
            self.zoom,
        ) {
            self.send_command(&format!("OPEN {:?}", (x, y)));
        }
    }

    fn draw_pnj_menu(&self, entity: &GraphicEntity) {
        let interactions = [
            ["Talk", "TALK"],
            ["Ask Quest", "QUEST"],
            ["Complete Quest", "QUEST COMPLETE"],
            ["Fight", "FIGHT"],
        ];
        for (index, interaction_infos) in interactions.iter().enumerate() {
            let interaction = interaction_infos[0];
            let text_width =
                measure_text(interaction, None, (FONT_SIZE * self.zoom) as u16, 1.0).width;
            if draw_button(
                entity.pos.0 * PIX_PER_CELL * self.zoom + 10.0 * self.zoom,
                index as f32 * FONT_SIZE * self.zoom + entity.pos.1 * PIX_PER_CELL * self.zoom,
                text_width,
                FONT_SIZE * self.zoom,
                interaction,
                self.zoom,
            ) {
                self.send_command(&format!("{} {}", interaction_infos[1], entity.name));
            }
        }
    }
}
