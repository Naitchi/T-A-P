use crate::assets::*;
use crate::graphical_entity::GraphicEntity;
use macroquad::prelude::*;
use shared::const_def::*;
use shared::protocol::QuestsView;
use shared::struct_fight::Fight;
use shared::tiles_enum::Tile;
use std::time::Instant;

pub fn draw_asset(
    tw: f32,
    th: f32,
    asset: &Texture2D,
    pos_map: (f32, f32),
    pos_asset: (f32, f32),
    flip: (bool, bool),
    rotation: f32,
    zoom: f32,
) {
    let (row, col) = pos_map;
    let (x, y) = pos_asset;
    let (flipx, flipy) = flip;

    let draw_x = (col * tw * zoom).floor();
    let draw_y = (row * th * zoom).floor();

    let next_x = ((col + 1.0) * tw * zoom).ceil();
    let next_y = ((row + 1.0) * th * zoom).ceil();

    draw_texture_ex(
        asset,
        draw_x,
        draw_y,
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(x * tw, y * th, tw, th)),
            flip_x: flipx,
            flip_y: flipy,
            rotation,
            dest_size: Some(Vec2::new(next_x - draw_x + 1.0, next_y - draw_y + 1.0)),
            ..Default::default()
        },
    );
}

pub fn draw_dungeon(
    layer: &Vec<Vec<Vec<Tile>>>,
    texture: &Texture2D,
    tw: f32,
    th: f32,
    entities: &mut Vec<GraphicEntity>,
    player: &mut GraphicEntity,
    zoom: f32,
) {
    let mut not_printed: Vec<(usize, usize, f32, f32, f32, (bool, bool))> = vec![];
    let mut always_last: Vec<(usize, usize, f32, f32, f32, (bool, bool))> = vec![];
    let mut all_entities: Vec<&GraphicEntity> = Vec::new();
    for entity in entities.iter() {
        all_entities.push(entity);
    }
    all_entities.push(player);
    all_entities.sort_by(|a, b| a.pos.1.total_cmp(&b.pos.1));

    for (row, line) in layer.iter().enumerate() {
        for (col, cell) in line.iter().enumerate() {
            for tile in cell {
                if *tile == Tile::Empty {
                    continue;
                }
                let (rotation, flipx, flipy) = rotate_tile(tile);
                let (x, y, order) = tile_coord(tile);
                match order {
                    0.0 => {
                        draw_asset(
                            tw,
                            th,
                            texture,
                            (row as f32, col as f32),
                            (x, y),
                            (flipx, flipy),
                            rotation,
                            zoom,
                        );
                    }
                    1.0 => {
                        not_printed.push((row, col, x, y, rotation, (flipx, flipy)));
                    }

                    2.0 => {
                        always_last.push((row, col, x, y, rotation, (flipx, flipy)));
                    }
                    _ => {}
                }
            }
        }
    }
    for row in 0..layer.len() {
        for joueur in all_entities.iter() {
            let (px, py) = joueur.pos;
            if py.round() as usize == row {
                let text = joueur.name.clone();
                let text_width = measure_text(&text, None, (FONT_SIZE * zoom) as u16, 1.0).width;
                let text_x = px * tw * zoom + (tw * zoom - text_width) / 2.0;
                let text_y = py * th * zoom - 5.0;

                draw_text(&text, text_x, text_y, FONT_SIZE * zoom, WHITE);
                joueur.draw_entity(tw, th, (py, px), zoom);
            }
        }
        for (tile_row, col, x, y, rotation, flip) in not_printed.iter() {
            if *tile_row == row {
                draw_asset(
                    tw,
                    th,
                    texture,
                    (*tile_row as f32, *col as f32),
                    (*x, *y),
                    *flip,
                    *rotation,
                    zoom,
                );
            }
        }
    }
    for (row, col, x, y, rotation, flip) in always_last.iter() {
        draw_asset(
            tw,
            th,
            texture,
            (*row as f32, *col as f32),
            (*x, *y),
            *flip,
            *rotation,
            zoom,
        );
    }
}

pub fn draw_button(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    text: &str,
    zoom: f32,
    hovered_color: Color,
    button_color: Color,
    text_color: Color,
) -> bool {
    let (mouse_x, mouse_y) = mouse_position();
    let hovered = mouse_x >= x && mouse_x <= x + width && mouse_y >= y && mouse_y <= y + height;
    let color = if hovered { hovered_color } else { button_color };
    draw_rectangle(x, y, width, height, color);
    let font_size = (FONT_SIZE * zoom) as u16;
    let dimensions = measure_text(text, None, font_size, 1.0);
    draw_text(
        text,
        x + (width - dimensions.width) / 2.0,
        y + (height + dimensions.height) / 2.0,
        font_size as f32,
        text_color,
    );
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

pub fn draw_quests(quests: QuestsView, zoom: f32) {
    let max_height = screen_height();
    let max_width = screen_width();
    let panel_x = 5.0;
    let panel_y = 5.0;
    let panel_width = max_width / 2.0;
    let panel_height = max_height - 10.0;
    let background = Color::new(233.0 / 255.0, 219.0 / 255.0, 194.0 / 255.0, 0.9);
    draw_rectangle(panel_x, panel_y, panel_width, panel_height, background);
    let text_color = BLACK;
    let margin = 5.0 * zoom;
    let line_height = 5.0 * zoom;
    let mut y = panel_y + margin + line_height;
    draw_text(
        "Quetes",
        panel_x + margin,
        y,
        (FONT_SIZE + 10.0) * zoom,
        text_color,
    );
    y += line_height + 5.0 * zoom;
    for (index, quest) in quests.quests.iter().enumerate() {
        if y + line_height > panel_y + panel_height {
            break;
        }
        draw_text(
            format!("{}. {}", index + 1, quest.name),
            panel_x + margin,
            y,
            (FONT_SIZE + 5.0) * zoom,
            text_color,
        );
        y += line_height;
        draw_text(
            format!("From : {}", quest.giver),
            panel_x + margin + 10.0 * zoom,
            y,
            FONT_SIZE * zoom,
            DARKGRAY,
        );
        y += line_height;
        draw_text(
            format!("Description : {}", quest.description),
            panel_x + margin + 10.0 * zoom,
            y,
            FONT_SIZE * zoom,
            text_color,
        );
        y += line_height + 3.0 * zoom;
    }
}

pub fn draw_inventory(
    player: &mut GraphicEntity,
    zoom: f32,
    scroll_offset: &mut f32,
) -> (Vec<String>, f32) {
    let mut commands: Vec<String> = vec![];
    let inventory_tab = player.inventory.items.clone();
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
        let item_name = format!("Item: {}", item.name);
        let name_y = item_y + line_height;
        draw_text(
            &item_name,
            panel_x + margin,
            name_y,
            (FONT_SIZE + 5.0) * zoom,
            BLACK,
        );
        let text_width =
            measure_text(&item_name, None, ((FONT_SIZE + 5.0) * zoom) as u16, 1.0).width;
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
            "Drop",
            zoom,
            DARKGRAY,
            GRAY,
            WHITE,
        ) {
            commands.push(format!("DROP {}", item.id));
        }
        if draw_button(
            buttons_x + button_width + button_spacing,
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

        // Bouton EQUIP
        if draw_button(
            buttons_x + (button_width + button_spacing) * 2.0,
            button_y,
            button_width,
            button_height,
            "Equip",
            zoom,
            DARKGRAY,
            GRAY,
            WHITE,
        ) {
            commands.push(format!("EQUIP {}", item.id));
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
    }
    (commands, *scroll_offset)
}

pub fn draw_chat(sentences: &mut Vec<(String, Instant)>, current_message: String, zoom: f32) {
    let max_height: f32 = screen_height();
    if sentences.len() > 5 {
        sentences.remove(0);
    }
    let font_size = (10.0 * zoom) as u16;
    let line_height = 10.0 * zoom;
    if let Some((_last_msg, sendend)) = sentences.last() {
        if sendend.elapsed().as_secs() < 5 || !current_message.is_empty() {
            for (i, (text, _time)) in sentences.iter().rev().enumerate() {
                let y = max_height - 10.0 * zoom - (i + 1) as f32 * line_height;
                draw_text(text, 20.0 * zoom, y, font_size as f32, WHITE);
            }
        }
    }
    draw_text(
        &current_message,
        20.0 * zoom,
        max_height - 10.0 * zoom,
        font_size as f32,
        GRAY,
    );
}

pub fn draw_hud(
    player: &GraphicEntity,
    players_connected: u32,
    players_in_room: u32,
    zoom: f32,
    map_width: f32,
    map_height: f32,
) {
    let mut hp_string = None;
    if let Some(hp) = player.stats.get("hp") {
        if let Some(hp_max) = player.stats.get("hp_max") {
            hp_string = Some(format!("hp: {}/{}", hp, hp_max))
        }
    }
    let mut lines: Vec<String> = vec![
        format!("players connected: {}", players_connected),
        format!("players in room: {}", players_in_room),
        format!("player: {}", player.name),
        format!("room: {}", player.location),
    ];
    if let Some(string_hp) = hp_string {
        lines.push(string_hp);
    }
    let font_size = 7.0 * zoom;
    let line_height = font_size * 1.3;
    let margin = 5.0 * zoom;
    let padding = 3.0 * zoom;
    let text_width = lines
        .iter()
        .map(|line| measure_text(line, None, font_size as u16, 1.0).width)
        .fold(0.0_f32, f32::max);
    let panel_width = text_width + padding * 2.0;
    let panel_height = lines.len() as f32 * line_height + padding * 2.0;
    let panel_x = map_width + margin;
    let panel_y = (map_height - margin - panel_height)
        .min(screen_height() - margin - panel_height)
        .max(0.0);

    draw_rectangle(
        panel_x,
        panel_y,
        panel_width,
        panel_height,
        Color::new(0.0, 0.0, 0.0, 0.4),
    );

    for (i, line) in lines.iter().enumerate() {
        let baseline =
            panel_y + padding + (i as f32 + 1.0) * line_height - (line_height - font_size);
        draw_text(line, panel_x + padding, baseline, font_size, GRAY);
    }
}

fn draw_health_bar(x: f32, y: f32, width: f32, height: f32, hp: i32, max_hp: i32, zoom: f32) {
    let ratio = ((hp / max_hp) as f32).clamp(0.0, 1.0);
    draw_rectangle(x, y, width * zoom, height * zoom, DARKGRAY);
    let color = if ratio > 0.6 {
        GREEN
    } else if ratio > 0.3 {
        ORANGE
    } else {
        RED
    };
    draw_rectangle(x, y, width * zoom * ratio, height * zoom, color);
    draw_rectangle_lines(x, y, width * zoom, height * zoom, 1.0 * zoom, WHITE);
}

pub fn draw_fight_scene(
    fight: &Fight,
    tw: f32,
    th: f32,
    entities: &mut Vec<GraphicEntity>,
    player: &mut GraphicEntity,
    zoom: f32,
) {
    let title = "COMBAT";
    let title_size = measure_text(title, None, (30.0 * zoom) as u16, 1.0);
    draw_text(
        title,
        (20.0 * tw * zoom - title_size.width) / 2.0,
        2.0 * th * zoom,
        30.0 * zoom,
        WHITE,
    );
    for (i, fighter) in fight.blue.iter().enumerate() {
        let x = 5.0;
        let y = 5.0 + i as f32 * 2.0;

        if fighter.name == player.name {
            draw_health_bar(
                x * PIX_PER_CELL * zoom,
                (y * PIX_PER_CELL - 10.0) * zoom,
                tw,
                2.0 * zoom,
                player.stats["hp"],
                player.stats["hp_max"],
                zoom,
            );
            player.draw_entity(tw, th, (y, x), zoom);
            player.fight_pos = (x, y);
        } else if let Some(entity) = entities
            .iter_mut()
            .find(|entity| entity.name == fighter.name)
        {
            draw_health_bar(
                x * PIX_PER_CELL * zoom,
                (y * PIX_PER_CELL - 10.0) * zoom,
                tw,
                2.0 * zoom,
                entity.stats["hp"],
                entity.stats["hp_max"],
                zoom,
            );
            entity.draw_entity(tw, th, (y, x), zoom);
            entity.fight_pos = (x, y);
        }
    }
    for (i, fighter) in fight.red.iter().enumerate() {
        let x = 15.0;
        let y = 5.0 + i as f32 * 2.0;

        if fighter.name == player.name {
            draw_health_bar(
                x * PIX_PER_CELL * zoom,
                (y * PIX_PER_CELL - 10.0) * zoom,
                tw,
                2.0 * zoom,
                player.stats["hp"],
                player.stats["hp_max"],
                zoom,
            );
            player.draw_entity(tw, th, (y, x), zoom);
            player.fight_pos = (x, y);
        } else if let Some(entity) = entities
            .iter_mut()
            .find(|entity| entity.name == fighter.name)
        {
            draw_health_bar(
                x * PIX_PER_CELL * zoom,
                (y * PIX_PER_CELL - 10.0) * zoom,
                tw,
                2.0 * zoom,
                entity.stats["hp"],
                entity.stats["hp_max"],
                zoom,
            );
            entity.draw_entity(tw, th, (y, x), zoom);
            entity.fight_pos = (x, y);
        }
    }
}

pub fn draw_command_buttons(
    x: f32,
    y: f32,
    zoom: f32,
    target_opt: Option<String>,
    text: &str,
    command: &str,
) -> Option<String> {
    let mut command = command.to_string();
    if let Some(target) = target_opt {
        command = format!("{} {}", command, target);
    }
    let text_size = measure_text(text, None, (10.0 * zoom) as u16, 1.0);
    let hovered_color = DARKGRAY;
    let button_color = GRAY;
    let text_color = WHITE;
    if draw_button(
        x,
        y,
        text_size.width,
        text_size.height,
        text,
        zoom,
        hovered_color,
        button_color,
        text_color,
    ) {
        return Some(command);
    }
    None
}
