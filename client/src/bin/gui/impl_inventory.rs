use crate::color_def::{
    BUTTON_COLOR, BUTTON_HOVER, RECT_BACKGROUND, TEXT_COLOR, TEXT_DIM,
};
use crate::drawing_utils::draw_button;
use crate::game::{InventoryCategory, InventoryGUI};
use crate::graphical_entity::GraphicEntity;
use macroquad::prelude::*;
use shared::const_def::*;
use shared::protocol::{ItemTypeView, ItemView};

fn fit_text(text: &str, max_width: f32, font_size: f32) -> String {
    let size = font_size as u16;
    if measure_text(text, None, size, 1.0).width <= max_width {
        return text.to_string();
    }
    let ellipsis = "...";
    let ellipsis_width = measure_text(ellipsis, None, size, 1.0).width;
    let mut result = String::new();
    for c in text.chars() {
        result.push(c);
        if measure_text(&result, None, size, 1.0).width + ellipsis_width > max_width {
            result.pop();
            break;
        }
    }
    result.push_str(ellipsis);
    result
}

fn draw_text_fit(text: &str, x: f32, y: f32, font_size: f32, color: Color, max_x: f32) -> f32 {
    let fitted = fit_text(text, (max_x - x).max(0.0), font_size);
    draw_text(&fitted, x, y, font_size, color);
    measure_text(&fitted, None, font_size as u16, 1.0).width
}

impl InventoryGUI {
    #[allow(clippy::too_many_arguments)]
    fn handle_consummable(
        &self,
        panel_x: f32,
        max_x: f32,
        item_y: f32,
        line_height: f32,
        margin: f32,
        zoom: f32,
        quantity: u32,
        item: &ItemView,
        player: &GraphicEntity,
    ) -> Vec<String> {
        let mut commands = vec![];
        let item_str = format!("Item: {}, quantity: {}", item.name, quantity);
        let name_y = item_y + line_height;
        let button_width = 35.0 * zoom;
        let button_height = 12.0 * zoom;
        let button_spacing = 3.0 * zoom;
        let gap = 10.0 * zoom;
        let buttons_total = button_width * 2.0 + button_spacing;

        let text_x = panel_x + margin;
        let text_width = draw_text_fit(
            &item_str,
            text_x,
            name_y,
            (FONT_SIZE + 5.0) * zoom,
            TEXT_COLOR,
            max_x - buttons_total - gap,
        );
        let buttons_x = text_x + text_width + gap;
        let button_y = name_y - button_height;

        if draw_button(
            buttons_x,
            button_y,
            button_width,
            button_height,
            "Use",
            zoom,
            BUTTON_HOVER,
            BUTTON_COLOR,
            TEXT_COLOR,
        ) {
            commands.push(format!("USE CONSUM {} {}", item.id, player.name));
        }
        if draw_button(
            buttons_x + button_width + button_spacing,
            button_y,
            button_width,
            button_height,
            "Drop",
            zoom,
            BUTTON_HOVER,
            BUTTON_COLOR,
            TEXT_COLOR,
        ) {
            commands.push(format!("DROP {}", item.id));
        }

        draw_text_fit(
            &format!("Description: {}", item.description),
            panel_x + margin + 10.0 * zoom,
            name_y + line_height,
            FONT_SIZE * zoom,
            TEXT_DIM,
            max_x,
        );
        draw_text_fit(
            &format!("Cost: {}", item.cost),
            panel_x + margin + 10.0 * zoom,
            name_y + line_height * 2.0,
            FONT_SIZE * zoom,
            TEXT_DIM,
            max_x,
        );
        commands
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_currency(
        &self,
        panel_x: f32,
        max_x: f32,
        item_y: f32,
        line_height: f32,
        margin: f32,
        zoom: f32,
        quantity: u32,
        item: &ItemView,
    ) -> Vec<String> {
        let mut commands = vec![];
        let item_str = format!("Item: {}, quantity: {}", item.name, quantity);
        let name_y = item_y + line_height;
        let button_width = 35.0 * zoom;
        let button_height = 12.0 * zoom;
        let gap = 10.0 * zoom;

        let text_x = panel_x + margin;
        let text_width = draw_text_fit(
            &item_str,
            text_x,
            name_y,
            (FONT_SIZE + 5.0) * zoom,
            TEXT_COLOR,
            max_x - button_width - gap,
        );
        let buttons_x = text_x + text_width + gap;
        let button_y = name_y - button_height;

        if draw_button(
            buttons_x,
            button_y,
            button_width,
            button_height,
            "Drop",
            zoom,
            BUTTON_HOVER,
            BUTTON_COLOR,
            TEXT_COLOR,
        ) {
            commands.push(format!("DROP {}", item.id));
        }

        draw_text_fit(
            &format!("Description: {}", item.description),
            panel_x + margin + 10.0 * zoom,
            name_y + line_height,
            FONT_SIZE * zoom,
            TEXT_DIM,
            max_x,
        );
        commands
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_equipement(
        &self,
        panel_x: f32,
        max_x: f32,
        item_y: f32,
        line_height: f32,
        margin: f32,
        zoom: f32,
        item: &ItemView,
        player: &GraphicEntity,
        equiped: bool,
    ) -> Vec<String> {
        let mut commands = vec![];
        let item_str = format!("Item: {}", item.name);
        let name_y = item_y + line_height;
        let button_width = 35.0 * zoom;
        let button_height = 12.0 * zoom;
        let button_spacing = 3.0 * zoom;
        let gap = 10.0 * zoom;
        let buttons_total = if equiped {
            button_width
        } else {
            button_width * 2.0 + button_spacing
        };

        let text_x = panel_x + margin;
        let text_width = draw_text_fit(
            &item_str,
            text_x,
            name_y,
            (FONT_SIZE + 5.0) * zoom,
            TEXT_COLOR,
            max_x - buttons_total - gap,
        );
        let buttons_x = text_x + text_width + gap;
        let button_y = name_y - button_height;

        let mut text = "Equip";
        if equiped {
            text = "Unequip";
        } else if draw_button(
            buttons_x + button_width + button_spacing,
            button_y,
            button_width,
            button_height,
            "Drop",
            zoom,
            BUTTON_HOVER,
            BUTTON_COLOR,
            TEXT_COLOR,
        ) {
            commands.push(format!("DROP {}", item.id));
        }
        if draw_button(
            buttons_x,
            button_y,
            button_width,
            button_height,
            text,
            zoom,
            BUTTON_HOVER,
            BUTTON_COLOR,
            TEXT_COLOR,
        ) {
            commands.push(format!("USE EQUIP {} {}", item.id, player.name));
        }

        draw_text_fit(
            &format!("Description: {}", item.description),
            panel_x + margin + 10.0 * zoom,
            name_y + line_height,
            FONT_SIZE * zoom,
            TEXT_DIM,
            max_x,
        );
        draw_text_fit(
            &format!("Cost: {}", item.cost),
            panel_x + margin + 10.0 * zoom,
            name_y + line_height * 2.0,
            FONT_SIZE * zoom,
            TEXT_DIM,
            max_x,
        );
        commands
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_special_item(
        &self,
        panel_x: f32,
        max_x: f32,
        item_y: f32,
        line_height: f32,
        margin: f32,
        zoom: f32,
        item: &ItemView,
        quest: &Vec<String>,
    ) -> Vec<String> {
        let commands = vec![];
        let name_y = item_y + line_height;

        draw_text_fit(
            &format!("Quest Item: {}", item.name),
            panel_x + margin,
            name_y,
            (FONT_SIZE + 5.0) * zoom,
            TEXT_COLOR,
            max_x,
        );
        draw_text_fit(
            &format!("Description: {}", item.description),
            panel_x + margin + 10.0 * zoom,
            name_y + line_height,
            FONT_SIZE * zoom,
            TEXT_DIM,
            max_x,
        );
        draw_text_fit(
            &format!("Quest: {:#?}", quest),
            panel_x + margin + 10.0 * zoom,
            name_y + line_height * 2.0,
            FONT_SIZE * zoom,
            TEXT_DIM,
            max_x,
        );
        commands
    }

    fn draw_inventory(
        &mut self,
        player: &mut GraphicEntity,
        zoom: f32,
        display_infos: (f32, f32, f32, f32, f32, f32, f32),
    ) -> Vec<String> {
        let mut commands: Vec<String> = vec![];
        let inventory_tab: Vec<ItemView> = player
            .inventory
            .items
            .iter()
            .filter(|item| InventoryCategory::matches_category(item, self.category))
            .cloned()
            .collect();
        let (panel_x, panel_y, panel_width, panel_height, margin, line_height, header_y) =
            display_infos;
        let content_top = header_y + line_height + 10.0 * zoom;
        let content_bottom = panel_y + panel_height - margin;
        let content_height = content_bottom - content_top;
        let item_height = line_height * 4.0;
        let visible_count = (content_height / item_height).floor() as usize;
        let max_scroll = inventory_tab.len().saturating_sub(visible_count) as f32 * item_height;
        let (mouse_x, mouse_y) = mouse_position();
        let mouse_inside = mouse_x >= panel_x
            && mouse_x <= panel_x + panel_width
            && mouse_y >= panel_y
            && mouse_y <= panel_y + panel_height;
        let (_, wheel_y) = mouse_wheel();
        if mouse_inside {
            self.inventory_scroll -= wheel_y * item_height;
        }
        self.inventory_scroll = (self.inventory_scroll).clamp(0.0, max_scroll);

        for (index, item) in inventory_tab.iter().enumerate() {
            let item_y = content_top + index as f32 * item_height - self.inventory_scroll;
            if item_y < content_top || item_y + item_height > content_bottom {
                continue;
            }
            let max_x = panel_x + panel_width - margin;
            let new_commands = match &item.item_type {
                ItemTypeView::Consumable(consumable) => self.handle_consummable(
                    panel_x,
                    max_x,
                    item_y,
                    line_height,
                    margin,
                    zoom,
                    consumable.amont,
                    item,
                    player,
                ),
                ItemTypeView::Currency(currency) => self.handle_currency(
                    panel_x,
                    max_x,
                    item_y,
                    line_height,
                    margin,
                    zoom,
                    currency.amont,
                    item,
                ),
                ItemTypeView::Equipement(equipement) => self.handle_equipement(
                    panel_x,
                    max_x,
                    item_y,
                    line_height,
                    margin,
                    zoom,
                    item,
                    player,
                    equipement.equiped,
                ),
                ItemTypeView::Special(special) => self.handle_special_item(
                    panel_x,
                    max_x,
                    item_y,
                    line_height,
                    margin,
                    zoom,
                    item,
                    &special.quest_id,
                ),
            };
            commands.extend(new_commands);
        }
        commands
    }

    pub fn handle_inventory(&mut self, player: &mut GraphicEntity, zoom: f32) -> Vec<String> {
        let max_height = screen_height();
        let max_width = screen_width();
        let panel_x = 5.0;
        let panel_y = 5.0;
        let panel_width = max_width;
        let panel_height = max_height - 10.0;
        draw_rectangle(panel_x, panel_y, panel_width, panel_height, RECT_BACKGROUND);
        let margin = 2.0 * zoom;
        let line_height = 10.0 * zoom;
        let header_y = panel_y + margin + line_height;
        draw_text(
            "Inventory",
            panel_x + margin,
            header_y,
            (FONT_SIZE + 10.0) * zoom,
            TEXT_COLOR,
        );
        let categories = [
            (InventoryCategory::All, "All"),
            (InventoryCategory::Consumable, "Consumables"),
            (InventoryCategory::Equipement, "Equipment"),
            (InventoryCategory::Currency, "Currency"),
            (InventoryCategory::Special, "Special"),
        ];
        let button_y = header_y + 10.0 * zoom;
        let button_height = 15.0 * zoom;
        let button_spacing = 3.0 * zoom;
        let button_width = 60.0 * zoom;
        for (index, (cat, label)) in categories.iter().enumerate() {
            let button_x = panel_x + margin + index as f32 * (button_width + button_spacing);
            let selected_color = if self.category == *cat {
                BUTTON_HOVER
            } else {
                BUTTON_COLOR
            };
            let ellipsis_width = 30.0 * zoom;
            let is_last = index == categories.len() - 1;
            let reserved = if is_last { 0.0 } else { ellipsis_width };
            if button_x + button_width + reserved > panel_x + panel_width - margin {
                draw_text(
                    "[...]",
                    button_x,
                    button_y + button_height * 0.7,
                    (FONT_SIZE + 10.0) * zoom,
                    TEXT_DIM,
                );
                break;
            }
            if draw_button(
                button_x,
                button_y,
                button_width,
                button_height,
                label,
                zoom,
                BUTTON_HOVER,
                selected_color,
                TEXT_COLOR,
            )
                && self.category != *cat {
                    self.category = *cat;
                    self.inventory_scroll = 0.0;
                }
        }
        let display_infos: (f32, f32, f32, f32, f32, f32, f32) = (
            panel_x,
            panel_y,
            panel_width,
            panel_height,
            margin,
            line_height,
            header_y + button_height,
        );
        self.draw_inventory(player, zoom, display_infos)
    }
}
