use crate::drawing_utils::draw_button;
use crate::graphical_entity::GraphicEntity;
use macroquad::prelude::*;
use shared::const_def::*;
use shared::protocol::{ItemTypeView, ItemView};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InventoryCategory {
    All,
    Consumable,
    Currency,
    Equipement,
    Special,
}

pub fn matches_category(item: &ItemView, category: InventoryCategory) -> bool {
    match category {
        InventoryCategory::All => true,
        InventoryCategory::Consumable => matches!(&item.item_type, ItemTypeView::Consumable(_)),
        InventoryCategory::Currency => matches!(&item.item_type, ItemTypeView::Currency(_)),
        InventoryCategory::Equipement => matches!(&item.item_type, ItemTypeView::Equipement(_)),
        InventoryCategory::Special => matches!(&item.item_type, ItemTypeView::Special(_)),
    }
}

fn handle_consummable(
    panel_x: f32,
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
    draw_text(
        &item_str,
        panel_x + margin,
        name_y,
        (FONT_SIZE + 5.0) * zoom,
        BLACK,
    );
    let text_width = measure_text(&item_str, None, ((FONT_SIZE + 5.0) * zoom) as u16, 1.0).width;
    let button_width = 35.0 * zoom;
    let button_height = 12.0 * zoom;
    let button_spacing = 3.0 * zoom;
    let buttons_x = panel_x + margin + text_width + 10.0 * zoom;
    let button_y = name_y - button_height;
    if draw_button(
        buttons_x,
        button_y,
        button_width,
        button_height,
        "Use",
        zoom,
        DARKGRAY,
        GRAY,
        WHITE,
    ) {
        commands.push(format!("USE {} {}", item.id, player.id));
    }
    if draw_button(
        buttons_x + button_width + button_spacing,
        button_y,
        button_width,
        button_height,
        "Drop",
        zoom,
        DARKGRAY,
        GRAY,
        WHITE,
    ) {
        commands.push(format!("DROP {}", item.id));
    }
    draw_text(
        format!("Description: {}", item.description),
        panel_x + margin + 10.0 * zoom,
        name_y + line_height,
        FONT_SIZE * zoom,
        DARKGRAY,
    );
    draw_text(
        format!("Cost: {}", item.cost),
        panel_x + margin + 10.0 * zoom,
        name_y + line_height * 2.0,
        FONT_SIZE * zoom,
        BLACK,
    );
    commands
}

fn handle_currency(
    panel_x: f32,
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
    draw_text(
        &item_str,
        panel_x + margin,
        name_y,
        (FONT_SIZE + 5.0) * zoom,
        BLACK,
    );
    let text_width = measure_text(&item_str, None, ((FONT_SIZE + 5.0) * zoom) as u16, 1.0).width;
    let button_width = 35.0 * zoom;
    let button_height = 12.0 * zoom;
    let buttons_x = panel_x + margin + text_width + 10.0 * zoom;
    let button_y = name_y - button_height;
    if draw_button(
        buttons_x,
        button_y,
        button_width,
        button_height,
        "Drop",
        zoom,
        DARKGRAY,
        GRAY,
        WHITE,
    ) {
        commands.push(format!("DROP {}", item.id));
    }

    // Description
    draw_text(
        format!("Description: {}", item.description),
        panel_x + margin + 10.0 * zoom,
        name_y + line_height,
        FONT_SIZE * zoom,
        DARKGRAY,
    );
    commands
}

fn handle_equipement(
    panel_x: f32,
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
    draw_text(
        &item_str,
        panel_x + margin,
        name_y,
        (FONT_SIZE + 5.0) * zoom,
        BLACK,
    );
    let text_width = measure_text(&item_str, None, ((FONT_SIZE + 5.0) * zoom) as u16, 1.0).width;
    let button_width = 35.0 * zoom;
    let button_height = 12.0 * zoom;
    let button_spacing = 3.0 * zoom;
    let buttons_x = panel_x + margin + text_width + 10.0 * zoom;
    let button_y = name_y - button_height;
    let mut text = "Equip";
    if equiped {
        text = "Unequip"
    } else {
        if draw_button(
            buttons_x + button_width + button_spacing,
            button_y,
            button_width,
            button_height,
            "Drop",
            zoom,
            DARKGRAY,
            GRAY,
            WHITE,
        ) {
            commands.push(format!("DROP {}", item.id));
        }
    }
    if draw_button(
        buttons_x,
        button_y,
        button_width,
        button_height,
        text,
        zoom,
        DARKGRAY,
        GRAY,
        WHITE,
    ) {
        commands.push(format!("USE {} {}", item.id, player.id));
    }

    // Description
    draw_text(
        format!("Description: {}", item.description),
        panel_x + margin + 10.0 * zoom,
        name_y + line_height,
        FONT_SIZE * zoom,
        DARKGRAY,
    );
    draw_text(
        format!("Cost: {}", item.cost),
        panel_x + margin + 10.0 * zoom,
        name_y + line_height * 2.0,
        FONT_SIZE * zoom,
        BLACK,
    );
    commands
}

fn handle_special_item(
    panel_x: f32,
    item_y: f32,
    line_height: f32,
    margin: f32,
    zoom: f32,
    item: &ItemView,
    quest: &str,
) -> Vec<String> {
    let commands = vec![];
    let item_str = format!("Quest Item: {}", item.name);
    let name_y = item_y + line_height;
    draw_text(
        &item_str,
        panel_x + margin,
        name_y,
        (FONT_SIZE + 5.0) * zoom,
        BLACK,
    );
    draw_text(
        format!("Description: {}", item.description),
        panel_x + margin + 10.0 * zoom,
        name_y + line_height,
        FONT_SIZE * zoom,
        DARKGRAY,
    );
    draw_text(
        format!("Quest: {}", quest),
        panel_x + margin + 10.0 * zoom,
        name_y + line_height * 2.0,
        FONT_SIZE * zoom,
        BLACK,
    );
    commands
}

fn draw_inventory(
    player: &mut GraphicEntity,
    zoom: f32,
    scroll_offset: &mut f32,
    category: InventoryCategory,
    display_infos: (f32, f32, f32, f32, f32, f32, f32),
) -> (Vec<String>, f32, InventoryCategory) {
    let mut commands: Vec<String> = vec![];
    let inventory_tab: Vec<ItemView> = player
        .inventory
        .items
        .iter()
        .filter(|item| matches_category(item, category))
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
        *scroll_offset -= wheel_y * item_height;
    }
    *scroll_offset = (*scroll_offset).clamp(0.0, max_scroll);

    for (index, item) in inventory_tab.iter().enumerate() {
        let item_y = content_top + index as f32 * item_height - *scroll_offset;
        if item_y < content_top || item_y + item_height > content_bottom {
            continue;
        }
        let new_commands = match &item.item_type {
            ItemTypeView::Consumable(consumable) => handle_consummable(
                panel_x,
                item_y,
                line_height,
                margin,
                zoom,
                consumable.amont,
                item,
                player,
            ),
            ItemTypeView::Currency(currency) => handle_currency(
                panel_x,
                item_y,
                line_height,
                margin,
                zoom,
                currency.amont,
                item,
            ),
            ItemTypeView::Equipement(equipement) => handle_equipement(
                panel_x,
                item_y,
                line_height,
                margin,
                zoom,
                item,
                player,
                equipement.equiped,
            ),
            ItemTypeView::Special(special) => handle_special_item(
                panel_x,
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
    (commands, *scroll_offset, category)
}

pub fn handle_inventory(
    player: &mut GraphicEntity,
    zoom: f32,
    scroll_offset: &mut f32,
    category: &mut InventoryCategory,
) -> (Vec<String>, f32, InventoryCategory) {
    let max_height = screen_height();
    let max_width = screen_width();
    let panel_x = 5.0;
    let panel_y = 5.0;
    let panel_width = max_width / 2.0;
    let panel_height = max_height - 10.0;
    let background = Color::new(233.0 / 255.0, 219.0 / 255.0, 194.0 / 255.0, 0.9);
    draw_rectangle(panel_x, panel_y, panel_width, panel_height, background);
    let margin = 2.0 * zoom;
    let line_height = 10.0 * zoom;
    let header_y = panel_y + margin + line_height;
    draw_text(
        "Inventory",
        panel_x + margin,
        header_y,
        (FONT_SIZE + 10.0) * zoom,
        BLACK,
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
        let selected_color = if *category == *cat { GRAY } else { DARKGRAY };
        let ellipsis_width = 30.0 * zoom;
        let is_last = index == categories.len() - 1;
        let reserved = if is_last { 0.0 } else { ellipsis_width };
        if button_x + button_width + reserved > panel_x + panel_width - margin {
            draw_text(
                "[...]",
                button_x,
                button_y + button_height * 0.7,
                (FONT_SIZE + 10.0) * zoom,
                BLACK,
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
            GRAY,
            selected_color,
            WHITE,
        ) {
            if *category != *cat {
                *category = *cat;
                *scroll_offset = 0.0;
            }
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
    draw_inventory(player, zoom, scroll_offset, *category, display_infos)
}
