use crate::color_def::{BUTTON_COLOR, BUTTON_HOVER, RECT_BACKGROUND, TEXT_COLOR, TEXT_DIM};
use crate::game::InventoryCategory;
use crate::{drawing_utils::*, game::Game};
use macroquad::prelude::*;
use shared::const_def::*;
use shared::protocol::{ItemTypeView, ItemView};
use shared::struct_fight::Status::{RUNNING, WAITING4START};

impl Game {
    fn select_entity_fight(&mut self) {
        let Some(fight) = &self.s_fight.fight_scene else {
            return;
        };
        let select_color = Color::new(2.0, 0.5, 0.5, 0.5);
        let transparancy = Color::new(0.78, 0.78, 0.78, 0.00);
        for (_i, fighter) in fight.blue.iter().enumerate() {
            if fighter.name == self.s_entities.player_name {
                let Some(player) = self.s_entities.player() else {
                    return;
                };
                let (x, y) = player.fight_pos;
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
                    self.s_fight.target = Some(player.id.clone());
                }
            } else if let Some(entity) = self
                .s_entities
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
                    self.s_fight.target = Some(entity.id.clone());
                }
            }
        }
        for (_i, fighter) in fight.red.iter().enumerate() {
            if fighter.name == self.s_entities.player_name {
                let Some(player) = self.s_entities.player() else {
                    return;
                };
                let (x, y) = player.fight_pos;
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
                    self.s_fight.target = Some(player.id.clone());
                }
            } else if let Some(entity) = self
                .s_entities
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
                    self.s_fight.target = Some(entity.id.clone());
                }
            }
        }
    }

    pub fn fight_action_menu(
        &mut self,
        min_width: f32,
        min_height: f32,
        rect_width: f32,
        _rect_height: f32,
        target_opt: Option<String>,
    ) {
        let Some(fight) = &self.s_fight.fight_scene.clone() else {
            return;
        };
        if let Some(player_turn) = fight.player_turn.clone() {
            let Some(player) = self.s_entities.player() else {
                return;
            };
            if player_turn == player.id.clone() {
                self.select_entity_fight();
            };
        }
        let zoom = self.zoom;
        let font_size = 10.0 * zoom;
        let spacing = 3.0 * zoom;
        let title = Self::fit_text("ACTIONS", font_size, rect_width);
        let title_size = measure_text(&title, None, font_size as u16, 1.0);
        draw_text(
            title,
            min_width + (rect_width - title_size.width) / 2.0,
            min_height + title_size.height,
            font_size,
            TEXT_COLOR,
        );
        let y = min_height + title_size.height;
        if fight.status == WAITING4START {
            if let Some(command) =
                draw_command_buttons(min_width, y, zoom, None, "Ready", "ATTACK READY")
            {
                self.send_command(&command);
            }
        } else if let Some(player_turn) = fight.player_turn.clone() {
            let Some(player) = self.s_entities.player() else {
                return;
            };
            if player.id == player_turn {
                let mut next_y = y + spacing;

                if let Some(target) = target_opt {
                    let target_name = if target == player.id {
                        player.name.clone()
                    } else {
                        self.s_entities
                            .entities
                            .iter()
                            .find(|entity| entity.id == target)
                            .map(|entity| entity.name.clone())
                            .unwrap_or_else(|| target.clone())
                    };
                    let text = format!("target: {}", target_name);
                    let text_size = measure_text(&text, None, font_size as u16, 1.0);
                    draw_text(
                        &text,
                        min_width + (rect_width - text_size.width) / 2.0,
                        next_y + text_size.height,
                        font_size,
                        TEXT_COLOR,
                    );
                    next_y += text_size.height + spacing;
                    if let Some(command) = draw_command_buttons(
                        min_width,
                        next_y,
                        zoom,
                        Some(&target),
                        "Attack",
                        "ATTACK TARGET",
                    ) {
                        self.send_fight_command(&command);
                    }
                    next_y += measure_text("Attack", None, font_size as u16, 1.0).height + spacing;
                } else if fight.status == RUNNING {
                    let text = Self::fit_text("Select a target", font_size, rect_width);
                    let text_size = measure_text(&text, None, font_size as u16, 1.0);
                    draw_text(
                        text,
                        min_width + (rect_width - text_size.width) / 2.0,
                        next_y + text_size.height,
                        font_size,
                        TEXT_COLOR,
                    );
                    next_y += text_size.height + spacing;
                }
                if let Some(command) =
                    draw_command_buttons(min_width, next_y, zoom, None, "Flee", "ATTACK FLEE")
                {
                    self.send_fight_command(&command);
                }
            } else {
                let text = format!("{}'s turn", player_turn);
                let text_size = measure_text(&text, None, font_size as u16, 1.0);
                draw_text(
                    &text,
                    min_width + (rect_width - text_size.width) / 2.0,
                    y + text_size.height,
                    font_size,
                    TEXT_COLOR,
                );
            }
        };
    }

    pub fn fight_inventory_menu(
        &mut self,
        min_width: f32,
        min_height: f32,
        rect_width: f32,
        rect_height: f32,
        category: InventoryCategory,
    ) {
        let Some(player) = self.s_entities.player() else {
            return;
        };
        let inventory_tab_category: Vec<ItemView> = player
            .inventory
            .items
            .iter()
            .filter(|item| InventoryCategory::matches_category(item, category))
            .cloned()
            .collect();
        let inventory_tab: Vec<ItemView> = player
            .inventory
            .items
            .iter()
            .filter(|item| {
                InventoryCategory::matches_category(item, InventoryCategory::Consumable)
                    || InventoryCategory::matches_category(item, InventoryCategory::Equipement)
            })
            .cloned()
            .collect();
        let zoom = self.zoom;
        let margin = 2.0 * zoom;
        let spacing = 3.0 * zoom;
        let mut scroll = self.s_fight.fight_consumable_scroll;
        let mut title = Self::fit_text("INVENTORY", 10.0 * zoom, rect_width);
        if category == InventoryCategory::Consumable {
            title = Self::fit_text("CONSUMABLE ITEMS", 10.0 * zoom, rect_width);
        }
        if category == InventoryCategory::Equipement {
            title = Self::fit_text("EQUIPEMENTS", 10.0 * zoom, rect_width);
            scroll = self.s_fight.fight_equipement_scroll
        }
        let title_size = measure_text(&title, None, (10.0 * zoom) as u16, 1.0);
        draw_text(
            title,
            min_width + (rect_width - title_size.width) / 2.0,
            min_height + title_size.height,
            10.0 * zoom,
            TEXT_COLOR,
        );
        let content_top = min_height + title_size.height + 5.0 * zoom;
        let content_bottom = min_height + rect_height - margin;
        let content_height = content_bottom - content_top;
        let button_x = min_width + margin;
        let button_width = rect_width - margin * 2.0;
        let button_height = 15.0 * zoom;
        let row_height = button_height + spacing;
        let action_width = 40.0 * zoom;

        let total_height = inventory_tab_category.len() as f32 * row_height - spacing;
        let max_scroll = (total_height - content_height).max(0.0);
        let (mouse_x, mouse_y) = mouse_position();
        let mouse_inside = mouse_x >= min_width
            && mouse_x <= min_width + rect_width
            && mouse_y >= min_height
            && mouse_y <= min_height + rect_height;
        if mouse_inside {
            let (_, wheel_y) = mouse_wheel();
            scroll -= wheel_y.signum() * wheel_y.abs().min(1.0) * row_height;
        }
        scroll = scroll.clamp(0.0, max_scroll);
        let mut command_to_send: Option<String> = None;
        for (index, item) in inventory_tab_category.iter().enumerate() {
            let button_y = content_top + index as f32 * row_height - scroll;
            if button_y < content_top || button_y + button_height > content_bottom {
                continue;
            }
            let is_selected =
                self.s_fight.selected_fight_item.as_deref() == Some(String::from(item.id).as_str());
            let (hovered_color, button_color, text_color) = if is_selected {
                (ORANGE, GOLD, TEXT_DIM)
            } else {
                (BUTTON_HOVER, BUTTON_COLOR, TEXT_DIM)
            };
            let label = match &item.item_type {
                ItemTypeView::Consumable(c) => format!("{} x{}", item.name, c.amont),
                _ => item.name.clone(),
            };
            let name_width = if is_selected {
                button_width - action_width - spacing
            } else {
                button_width
            };
            if draw_button(
                button_x,
                button_y,
                name_width,
                button_height,
                &label,
                zoom,
                hovered_color,
                button_color,
                text_color,
            ) {
                self.s_fight.selected_fight_item = if is_selected {
                    None
                } else {
                    Some(String::from(item.id.clone()))
                };
            }
            if is_selected {
                if InventoryCategory::matches_category(item, InventoryCategory::Consumable) {
                    if draw_button(
                        button_x + name_width + spacing,
                        button_y,
                        action_width,
                        button_height,
                        "Use",
                        zoom,
                        BUTTON_HOVER,
                        BUTTON_COLOR,
                        TEXT_COLOR,
                    ) {
                        if let Some(target) = self.s_fight.target.clone() {
                            self.s_fight.selected_fight_item = None;
                            command_to_send = Some(format!("USE {} {}", item.id, target));
                        }
                    }
                }
                if let ItemTypeView::Equipement(equipement) = &item.item_type {
                    let text;
                    if equipement.equiped {
                        text = "Unequip";
                    } else {
                        text = "Equip";
                    }
                    if draw_button(
                        button_x + name_width + spacing,
                        button_y,
                        action_width,
                        button_height,
                        text,
                        zoom,
                        BUTTON_HOVER,
                        BUTTON_COLOR,
                        TEXT_COLOR,
                    ) {
                        self.s_fight.selected_fight_item = None;
                        command_to_send = Some(format!("USE {} {}", item.id, player.id))
                    }
                }
            }
        }
        if max_scroll > 0.0 {
            let bar_x = min_width + rect_width - 2.0 * zoom;
            let bar_height = content_height * (content_height / total_height);
            let bar_y = content_top + (content_height - bar_height) * (scroll / max_scroll);
            draw_rectangle(bar_x, bar_y, 1.5 * zoom, bar_height, RECT_BACKGROUND);
            //COLOR
        }
        if let Some(selected) = &self.s_fight.selected_fight_item {
            if !inventory_tab
                .iter()
                .any(|item| String::from(item.id).as_str() == selected)
            {
                self.s_fight.selected_fight_item = None;
            }
        }
        if let Some(command) = command_to_send {
            self.send_fight_command(&command);
        }
        scroll = scroll.clamp(0.0, max_scroll);
        match category {
            InventoryCategory::Equipement => self.s_fight.fight_equipement_scroll = scroll,
            _ => self.s_fight.fight_consumable_scroll = scroll,
        }
    }

    fn send_fight_command(&mut self, command: &str) {
        self.s_fight.target = None;
        self.send_command(command)
    }
}
