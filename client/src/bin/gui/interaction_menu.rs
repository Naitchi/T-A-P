use crate::assets::is_a_door;
use crate::color_def::{BUTTON_COLOR, BUTTON_HOVER, RECT_BACKGROUND, TEXT_COLOR, TEXT_DIM};
use crate::drawing_utils::draw_button;
use crate::game::InventoryCategory;
use crate::{game::Game, graphical_entity::GraphicEntity};
use macroquad::input::KeyCode;
use macroquad::prelude::*;
use shared::const_def::*;
use shared::protocol::ItemView;
use shared::struct_fight::Status::WAITING4START;

impl Game {
    pub fn fit_text(text: &str, font_size: f32, max_width: f32) -> String {
        if measure_text(text, None, font_size as u16, 1.0).width <= max_width {
            return text.to_string();
        }
        let mut chars: Vec<char> = text.chars().collect();
        while !chars.is_empty() {
            chars.pop();
            let candidate: String = chars.iter().collect::<String>() + "...";
            if measure_text(&candidate, None, font_size as u16, 1.0).width <= max_width {
                return candidate;
            }
        }
        String::new()
    }

    pub fn draw_interaction_menu_fight(&mut self) {
        let min_width = 12.0 * PIX_PER_CELL * self.zoom;
        let min_height = 20.0 * self.zoom;
        let max_width = screen_width();
        let max_height = screen_height();
        let spacing = 10.0 * self.zoom;
        let right_margin = 20.0 * self.zoom;
        let available_width = max_width - min_width - right_margin;
        let available_height = max_height - min_height * 2.0;

        let rect_width = (available_width - spacing) / 2.0;
        let rect_height = (available_height - spacing) / 2.0;
        draw_rectangle(
            min_width,
            min_height,
            rect_width,
            rect_height,
            RECT_BACKGROUND,
        );
        self.fight_action_menu(
            min_width,
            min_height,
            rect_width,
            rect_height,
            self.s_fight.target.clone(),
        );

        let Some(fight) = &self.s_fight.fight_scene.clone() else {
            return;
        };
        if fight.status == WAITING4START {
            return;
        }
        if self.s_fight.target.is_some() {
            draw_rectangle(
                min_width + rect_width + spacing,
                min_height,
                rect_width,
                rect_height,
                RECT_BACKGROUND,
            );
            self.fight_inventory_menu(
                min_width + rect_width + spacing,
                min_height,
                rect_width,
                rect_height / 2.0,
                InventoryCategory::Consumable,
            );
            self.fight_inventory_menu(
                min_width + rect_width + spacing,
                min_height + rect_height / 2.0,
                rect_width,
                rect_height / 2.0,
                InventoryCategory::Equipement,
            );
        } else {
            draw_rectangle(
                min_width + rect_width + spacing,
                min_height,
                rect_width,
                rect_height,
                RECT_BACKGROUND,
            );
            self.fight_inventory_menu(
                min_width + rect_width + spacing,
                min_height,
                rect_width,
                rect_height,
                InventoryCategory::Equipement,
            );
        }
        draw_rectangle(
            min_width,
            min_height + rect_height + spacing,
            rect_width,
            rect_height,
            RECT_BACKGROUND,
        );
        self.fight_stats_menu(min_width, min_height + rect_height + spacing, rect_width);

        draw_rectangle(
            min_width + rect_width + spacing,
            min_height + rect_height + spacing,
            rect_width,
            rect_height,
            RECT_BACKGROUND,
        );
        self.fight_logs_menu(
            min_width + rect_width + spacing,
            min_height + rect_height + spacing,
            rect_width,
            rect_height,
        )
    }

    pub fn fight_stats_menu(&mut self, min_width: f32, min_height: f32, rect_width: f32) {
        let zoom = self.zoom;
        let font_size = 8.0 * zoom;
        let line_height = font_size * 1.4;
        let margin = 3.0 * zoom;

        let title = Self::fit_text("STATS", font_size, rect_width);
        let title_size = measure_text(&title, None, (10.0 * zoom) as u16, 1.0);
        draw_text(
            title,
            min_width + (rect_width - title_size.width) / 2.0,
            min_height + title_size.height,
            10.0 * zoom,
            TEXT_COLOR,
        );
        let Some(player) = self.s_entities.player() else {
            return;
        };
        let stats = player.stats.clone();
        let mut y = min_height + title_size.height + margin + line_height;

        if let (Some(hp), Some(hp_max)) = (stats.get("hp"), stats.get("hp_max")) {
            let format = format!("hp: {}/{}", hp, hp_max);
            let text = Self::fit_text(&format, font_size, rect_width);
            draw_text(&text, min_width + margin, y, font_size, TEXT_DIM);
            y += margin + line_height
        }
        if let Some(defense) = stats.get("defense") {
            let format = format!("defense: {}", defense);
            let text = Self::fit_text(&format, font_size, rect_width);
            draw_text(&text, min_width + margin, y, font_size, TEXT_DIM);
            y += margin + line_height
        }
        if let Some(attack) = stats.get("attack") {
            let format = format!("attack: {}", attack);
            let text = Self::fit_text(&format, font_size, rect_width);
            draw_text(&text, min_width + margin, y, font_size, TEXT_DIM);
            y += margin + line_height
        }
        if let Some(speed) = stats.get("speed") {
            let format = format!("speed: {}", speed);
            let text = Self::fit_text(&format, font_size, rect_width);
            draw_text(&text, min_width + margin, y, font_size, TEXT_DIM);
        }
    }

    pub fn fight_logs_menu(
        &self,
        min_width: f32,
        min_height: f32,
        rect_width: f32,
        rect_height: f32,
    ) {
        let zoom = self.zoom;
        let font_size = 4.0 * zoom;
        let line_height = font_size * 1.4;
        let margin = 3.0 * zoom;

        let title = Self::fit_text("LOGS", font_size, rect_width);
        let title_size = measure_text(&title, None, (10.0 * zoom) as u16, 1.0);
        draw_text(
            title,
            min_width + (rect_width - title_size.width) / 2.0,
            min_height + title_size.height,
            10.0 * zoom,
            TEXT_COLOR,
        );

        let content_top = min_height + title_size.height + margin;
        let content_bottom = min_height + rect_height - margin;
        let max_lines = ((content_bottom - content_top) / line_height).floor() as usize;
        let max_text_width = rect_width - margin * 2.0;

        let logs = &self.s_fight.fight_logs;
        let start = logs.len().saturating_sub(max_lines);
        for (i, log) in logs[start..].iter().enumerate() {
            let y = content_top + (i as f32 + 1.0) * line_height;
            let text = Self::fit_text(log, font_size, max_text_width);
            draw_text(&text, min_width + margin, y, font_size, TEXT_DIM);
        }
    }

    pub fn draw_interaction_menu_dungon(&self) {
        let Some(player) = self.s_entities.player() else {
            return;
        };
        for entity in self.s_entities.entities.iter() {
            if self.dist(entity.pos, player.pos) <= 1.0 {
                if self
                    .s_entities
                    .players
                    .iter()
                    .any(|p| String::from(p.id) == entity.id)
                {
                    if entity.name != self.s_entities.player_name {
                        self.draw_player_menu(entity);
                    }
                    continue;
                } else {
                    self.draw_pnj_menu(entity);
                }
            }
        }
        let mut placed: Vec<Rect> = Vec::new();
        for item in self.s_world.items.iter() {
            if self.dist(player.pos, item.pos) <= 1.0 {
                self.draw_item_menu(item, &mut placed);
            }
        }
        let (x, y) = player.pos;
        let (mx, my) = (x.round() as usize, y.round() as usize);
        for y in my.saturating_sub(1)..=(my + 1) {
            if y >= self.s_world.map_objects.len() {
                continue;
            }
            for x in mx.saturating_sub(1)..=(mx + 1) {
                if x >= self.s_world.map_objects[0].len() {
                    continue;
                }
                for tile in self.s_world.map_objects[y][x].iter() {
                    if is_a_door(tile) {
                        self.draw_door_menu(x, y);
                    }
                }
            }
        }
    }

    fn draw_door_menu(&self, x: usize, y: usize) {
        let text = "Open [O]";
        let mut is_chatting = false;
        if let Some(player) = self.s_entities.player() {
            is_chatting = player.is_chatting
        }
        let text_width = measure_text(text, None, (FONT_SIZE * self.zoom) as u16, 1.0).width;
        if draw_button(
            (
                x as f32 * PIX_PER_CELL * self.zoom + PIX_PER_CELL * self.zoom,
                y as f32 * PIX_PER_CELL * self.zoom,
                text_width,
                FONT_SIZE * self.zoom,
                self.zoom,
            ),
            text,
            BUTTON_HOVER,
            BUTTON_COLOR,
            TEXT_COLOR,
            self.draw_interaction_button,
        ) || (is_key_pressed(KeyCode::O) && !is_chatting)
        {
            self.send_command(&format!("OPEN {} {}", x, y));
        }
    }

    fn draw_item_menu(&self, item: &ItemView, placed: &mut Vec<Rect>) {
        let (x, y) = item.pos;
        let text = format!("Take {} [G]", item.name);
        let mut is_chatting = false;
        if let Some(player) = self.s_entities.player() {
            is_chatting = player.is_chatting
        }
        let font_size = FONT_SIZE * self.zoom;
        let width = measure_text(&text, None, font_size as u16, 1.0).width;
        let height = font_size;
        let gap = 2.0 * self.zoom;
        let button_x = x * PIX_PER_CELL * self.zoom + PIX_PER_CELL * self.zoom;
        let mut button_y = y * PIX_PER_CELL * self.zoom + height;
        loop {
            let candidate = Rect::new(button_x, button_y, width, height + gap);
            match placed.iter().find(|r| r.overlaps(&candidate)) {
                Some(r) => button_y = r.y + r.h + gap,
                None => break,
            }
        }
        placed.push(Rect::new(button_x, button_y, width, height));
        if draw_button(
            (button_x, button_y, width, height, self.zoom),
            &text,
            BUTTON_HOVER,
            BUTTON_HOVER,
            TEXT_COLOR,
            self.draw_interaction_button,
        ) || (is_key_pressed(KeyCode::G) && !is_chatting)
        {
            self.send_command(&format!("TAKE {}", item.id));
        }
    }

    fn draw_player_menu(&self, entity: &GraphicEntity) {
        const INTERACTIONS: [(&str, &str, KeyCode); 3] = [
            ("Attack Join [J]", "ATTACK JOIN", KeyCode::J),
            ("Invite in group [H]", "GROUP INVITE", KeyCode::H),
            ("Join Group [G]", "GROUP JOIN", KeyCode::G),
        ];
        for (index, interaction_infos) in INTERACTIONS.iter().enumerate() {
            let interaction = interaction_infos.0;
            let text_width =
                measure_text(interaction, None, (FONT_SIZE * self.zoom) as u16, 1.0).width;
            if draw_button(
                (
                    entity.pos.0 * PIX_PER_CELL * self.zoom + PIX_PER_CELL * self.zoom,
                    index as f32 * FONT_SIZE * self.zoom + entity.pos.1 * PIX_PER_CELL * self.zoom,
                    text_width,
                    FONT_SIZE * self.zoom,
                    self.zoom,
                ),
                interaction,
                BUTTON_HOVER,
                BUTTON_COLOR,
                TEXT_COLOR,
                self.draw_interaction_button,
            ) || is_key_pressed(interaction_infos.2)
            {
                self.send_command(&format!("{} {}", interaction_infos.1, entity.name));
            }
        }
    }

    fn draw_pnj_menu(&self, entity: &GraphicEntity) {
        const INTERACTIONS: [(&str, &str, KeyCode); 3] = [
            ("Talk [T]", "TALK", KeyCode::T),
            ("Quest [Q]", "QUEST", KeyCode::Q),
            ("Fight [K]", "ATTACK", KeyCode::K),
        ];
        let mut is_chatting = false;
        if let Some(player) = self.s_entities.player() {
            is_chatting = player.is_chatting
        }
        for (index, interaction_infos) in INTERACTIONS.iter().enumerate() {
            let interaction = interaction_infos.0;
            let text_width =
                measure_text(interaction, None, (FONT_SIZE * self.zoom) as u16, 1.0).width;
            if draw_button(
                (
                    entity.pos.0 * PIX_PER_CELL * self.zoom + PIX_PER_CELL * self.zoom,
                    index as f32 * FONT_SIZE * self.zoom + entity.pos.1 * PIX_PER_CELL * self.zoom,
                    text_width,
                    FONT_SIZE * self.zoom,
                    self.zoom,
                ),
                interaction,
                BUTTON_HOVER,
                BUTTON_COLOR,
                TEXT_COLOR,
                self.draw_interaction_button,
            ) || (is_key_pressed(interaction_infos.2) && !is_chatting)
            {
                self.send_command(&format!("{} {}", interaction_infos.1, entity.id));
            }
        }
    }
}
