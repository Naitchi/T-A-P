use crate::assets::is_a_door;
use crate::drawing_utils::draw_button;
use crate::fight_gui::*;
use crate::{game::Game, graphical_entity::GraphicEntity};
use macroquad::prelude::*;
use shared::const_def::*;
use shared::tiles_enum::*;
use std::any::Any;

impl Game {
    pub fn draw_interaction_menu_fight(&mut self) {
        let min_width = 18.0 * PIX_PER_CELL * self.zoom;
        let min_height = 20.0 * self.zoom;
        let max_width = screen_width();
        let max_height = screen_height();
        let background = Color::new(233.0 / 255.0, 219.0 / 255.0, 194.0 / 255.0, 0.9);
        let spacing = 10.0 * self.zoom;
        let right_margin = 20.0 * self.zoom;
        let available_width = max_width - min_width - right_margin;
        let available_height = max_height - min_height * 2.0;

        let rect_width = (available_width - spacing) / 2.0;
        let rect_height = (available_height - spacing) / 2.0;
        // Haut gauche
        draw_rectangle(min_width, min_height, rect_width, rect_height, background);
        self.fight_action_menu(
            min_width,
            min_height,
            rect_width,
            rect_height,
            self.target.clone(),
        );

        // // Haut droite
        // draw_rectangle(
        //     min_width + rect_width + spacing,
        //     min_height,
        //     rect_width,
        //     rect_height,
        //     background,
        // );
        // // self.fight_inventory_menu(
        // //     min_width + rect_width + spacing,
        // //     min_height,
        // //     rect_width,
        // //     rect_height,
        // // );

        // // Bas gauche
        // draw_rectangle(
        //     min_width,
        //     min_height + rect_height + spacing,
        //     rect_width,
        //     rect_height,
        //     background,
        // );
        // // self.fight_stats_menu(
        // //     min_width,
        // //     min_height + rect_height + spacing,
        // //     rect_width,
        // //     rect_height,
        // // );

        // // Bas droite
        // draw_rectangle(
        //     min_width + rect_width + spacing,
        //     min_height + rect_height + spacing,
        //     rect_width,
        //     rect_height,
        //     background,
        // );
        // // self.fight_logs_menu(
        // //     min_width + rect_width + spacing,
        // //     min_height + rect_height + spacing,
        // //     rect_width,
        // //     rect_height,
        // // )
    }

    pub fn draw_interaction_menu_dungon(&self) {
        for entity in self.entities.iter() {
            if self.dist(entity.pos, self.player.pos) <= 1.0 {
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
            x as f32 * PIX_PER_CELL * self.zoom + PIX_PER_CELL * self.zoom,
            y as f32 * PIX_PER_CELL * self.zoom,
            text_width,
            FONT_SIZE * self.zoom,
            text,
            self.zoom,
            DARKGRAY,
            GRAY,
            WHITE,
        ) {
            self.send_command(&format!("OPEN {:?}", (x, y)));
        }
    }

    fn draw_pnj_menu(&self, entity: &GraphicEntity) {
        let interactions = [
            ["Talk", "TALK"],
            ["Ask Quest", "QUEST"],
            ["Complete Quest", "QUEST COMPLETE"],
            ["Fight", "ATTACK"],
        ];
        for (index, interaction_infos) in interactions.iter().enumerate() {
            let interaction = interaction_infos[0];
            let text_width =
                measure_text(interaction, None, (FONT_SIZE * self.zoom) as u16, 1.0).width;
            if draw_button(
                entity.pos.0 * PIX_PER_CELL * self.zoom + PIX_PER_CELL * self.zoom,
                index as f32 * FONT_SIZE * self.zoom + entity.pos.1 * PIX_PER_CELL * self.zoom,
                text_width,
                FONT_SIZE * self.zoom,
                interaction,
                self.zoom,
                DARKGRAY,
                GRAY,
                WHITE,
            ) {
                self.send_command(&format!("{} {}", interaction_infos[1], entity.id));
            }
        }
    }
}
