use crate::assets::*;
use crate::graphical_entity::GraphicEntity;
use macroquad::prelude::*;
use shared::const_def::*;
use shared::protocol::{InventoryView, ItemView, QuestsView};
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

    all_entities.push(player);

    for entity in entities.iter() {
        all_entities.push(entity);
    }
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

                draw_text(&text, text_x, text_y, FONT_SIZE * zoom as f32, WHITE);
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

pub fn draw_button(x: f32, y: f32, width: f32, height: f32, text: &str, zoom: f32) -> bool {
    let (mouse_x, mouse_y) = mouse_position();

    let hovered = mouse_x >= x && mouse_x <= x + width && mouse_y >= y && mouse_y <= y + height;

    let color = if hovered { DARKGRAY } else { GRAY };

    draw_rectangle(x, y, width, height, color);

    let font_size = (FONT_SIZE * zoom) as u16;
    let dimensions = measure_text(text, None, font_size, 1.0);

    draw_text(
        text,
        x + (width - dimensions.width) / 2.0,
        y + (height + dimensions.height) / 2.0,
        font_size as f32,
        WHITE,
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
            &format!("{}. {}", index + 1, quest.name),
            panel_x + margin,
            y,
            (FONT_SIZE + 5.0) * zoom,
            text_color,
        );
        y += line_height;
        draw_text(
            &format!("From : {}", quest.giver),
            panel_x + margin + 10.0 * zoom,
            y,
            FONT_SIZE * zoom,
            DARKGRAY,
        );
        y += line_height;
        draw_text(
            &format!("Description : {}", quest.description),
            panel_x + margin + 10.0 * zoom,
            y,
            FONT_SIZE * zoom,
            text_color,
        );
        y += line_height + 3.0 * zoom;
    }
}

pub fn draw_inventory(player: &mut GraphicEntity, zoom: f32) -> Vec<String> {
    let (x, y) = player.pos;
    let mut commands: Vec<String> = vec![];
    let inventory_tab: Vec<ItemView> = player.inventory.items.clone();
    let text_x: f32 = (x + 1.0) * PIX_PER_CELL * zoom;
    for (index, item) in inventory_tab.iter().enumerate() {
        let text: String = format!("{} - {}$", item.name, item.cost);
        let item_y: f32 = index as f32 * FONT_SIZE * zoom + y * PIX_PER_CELL * zoom + 10.0;
        draw_text(&text, text_x, item_y, FONT_SIZE * zoom, WHITE);
        let text_width = measure_text(&text, None, (FONT_SIZE * zoom) as u16, 1.0).width;
        if draw_button(
            text_x + text_width + 10.0,
            item_y - 50.0 / 3.0,
            50.0,
            FONT_SIZE * zoom,
            "DROP",
            zoom,
        ) {
            println!("player dropped {}", player.name);
            commands.push(format!("DROP {}", item.id));
        }
        if draw_button(
            text_x + text_width + 60.0,
            item_y - 50.0 / 3.0,
            50.0,
            FONT_SIZE * zoom,
            "USE",
            zoom,
        ) {
            println!("Player {} use {}", player.name, item.name);
            commands.push(format!("USE {}", item.id));
        }
    }
    commands
}

pub fn draw_chat(sentences: &mut Vec<(String, Instant)>, current_message: String) {
    let max_height: f32 = screen_height();
    if sentences.len() > 5 {
        sentences.remove(0);
    }
    if let Some((_last_msg, sendend)) = sentences.last() {
        if sendend.elapsed().as_secs() < 5 || !current_message.is_empty() {
            for (i, (text, _time)) in sentences.iter().rev().enumerate() {
                let y: f32 = max_height - (i + 1) as f32 * 40.0;
                let text_width: f32 = measure_text(text, None, 30, 1.0).width;
                draw_rectangle(
                    15.0,
                    y - 25.0,
                    text_width + 10.0,
                    40.0,
                    Color::new(0.0, 0.0, 0.0, 0.4),
                );
                draw_text(text, 20.0, y, 30.0, WHITE);
            }
        }
    }
    draw_text(&current_message, 20.0, max_height - 10.0, 30.0, GRAY);
}

pub fn draw_hud(player: &GraphicEntity) {
    let name: String = player.name.clone();
    let hp: i32 = player.hp;
    let hp_max: i32 = player.hp_max;
    let (x, y) = player.pos;
    let max_height: f32 = screen_height();
    let max_width: f32 = screen_width();
    let mut text: String = format!("player: {}", name);
    draw_text(&text, max_width - 400.0, max_height - 90.0, 30.0, GRAY);
    text = format!("hp: {}/{}", hp, hp_max);
    draw_text(&text, max_width - 400.0, max_height - 60.0, 30.0, GRAY);
    text = format!(
        "room: {} (x: {}, y: {})",
        player.location,
        x.round(),
        y.round()
    );
    draw_text(&text, max_width - 400.0, max_height - 30.0, 30.0, GRAY);
}

fn get_entity_asset(
    entity_name: &String,
    entities: &Vec<GraphicEntity>,
) -> Option<(Texture2D, (f32, f32))> {
    for entity in entities.iter() {
        if entity.name == *entity_name {
            return Some((entity.asset.clone(), entity.asset_coord));
        }
    }
    None
}

pub fn draw_fight_scene(
    fight: Vec<Vec<String>>,
    tw: f32,
    th: f32,
    entities: &mut Vec<GraphicEntity>,
    player: &mut GraphicEntity,
    zoom: f32,
) {
    let size = 800.0;
    let scene_x = size - 20.0;
    let scene_y = 20.0;

    let title = "COMBAT";
    let title_size = measure_text(title, None, 30, 1.0);
    draw_text(
        title,
        scene_x + (size - title_size.width) / 2.0,
        scene_y + 35.0,
        30.0,
        WHITE,
    );
    for (i, team_one_player) in fight[0].iter().enumerate() {
        if *team_one_player == player.name {
            draw_asset(
                tw,
                th,
                &player.asset,
                (9.0 + i as f32, 5.0),
                player.asset_coord,
                (false, false),
                0.0,
                zoom + 3.0,
            );
        } else {
            if let Some((entity_asset, asset_coord)) = get_entity_asset(team_one_player, entities) {
                draw_asset(
                    tw,
                    th,
                    &entity_asset,
                    (9.0 + i as f32, 5.0),
                    asset_coord,
                    (false, false),
                    0.0,
                    zoom + 3.0,
                );
            }
        }
    }
    for (i, team_two_player) in fight[1].iter().enumerate() {
        if *team_two_player == player.name {
            draw_asset(
                tw,
                th,
                &player.asset,
                (9.0 + i as f32, 20.0),
                player.asset_coord,
                (false, false),
                0.0,
                zoom + 3.0,
            );
        } else {
            if let Some((entity_asset, asset_coord)) = get_entity_asset(team_two_player, entities) {
                draw_asset(
                    tw,
                    th,
                    &entity_asset,
                    (9.0 + i as f32, 20.0),
                    asset_coord,
                    (true, false),
                    0.0,
                    zoom + 3.0,
                );
            }
        }
    }
}
