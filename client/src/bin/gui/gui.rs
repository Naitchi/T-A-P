use macroquad::prelude::*;

use crate::pnj_behavs::pnj_behaviour;
use shared::assets::*;
use shared::const_def::*;
use shared::fight::Fight;
use shared::player::Entity;
use std::time::Instant;

fn draw_asset(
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
    draw_texture_ex(
        asset,
        col as f32 * tw * zoom,
        row as f32 * th * zoom,
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(x * tw, y * th, tw, th)),
            flip_x: flipx,
            flip_y: flipy,
            rotation,
            dest_size: Some(Vec2::new(tw * zoom, th * zoom)),
            ..Default::default()
        },
    );
}

fn draw_dungeon(
    layer: &Vec<Vec<Vec<Tile>>>,
    texture: &Texture2D,
    tw: f32,
    th: f32,
    entities: &mut Vec<(Entity, (Texture2D, (f32, f32)))>,
    player: &mut Entity,
    player_asset: Texture2D,
    asset_coord: (f32, f32),
) {
    let mut not_printed: Vec<(usize, usize, f32, f32, f32, (bool, bool))> = vec![];
    let mut always_last: Vec<(usize, usize, f32, f32, f32, (bool, bool))> = vec![];
    let mut all_entities: Vec<(&Entity, (Texture2D, (f32, f32)))> = Vec::new();

    all_entities.push((player, (player_asset.clone(), asset_coord)));

    for (entity, asset) in entities.iter() {
        all_entities.push((entity, asset.clone()));
    }
    for (row, line) in layer.iter().enumerate() {
        for (col, cell) in line.iter().enumerate() {
            for tile in cell {
                if *tile == Tile::Empty {
                    continue;
                }
                let (rotation, flipx, flipy) = Tile::rotate_tile(tile);
                let (x, y, _z, order) = tile.coord();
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
                            ZOOM,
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
        for (joueur, (asset, coord)) in all_entities.iter() {
            let (px, py) = joueur.get_coord();
            if py.round() as usize == row {
                let text = joueur.get_name();
                let text_width = measure_text(&text, None, FONT_SIZE as u16, 1.0).width;
                let text_x = px * tw * ZOOM + (tw * ZOOM - text_width) / 2.0;
                let text_y = py * th * ZOOM - 5.0;

                draw_text(&text, text_x, text_y, FONT_SIZE as f32, WHITE);
                draw_asset(
                    tw,
                    th,
                    asset,
                    (py, px),
                    *coord,
                    (joueur.get_flip(), false),
                    0.0,
                    ZOOM,
                );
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
                    ZOOM,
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
            ZOOM,
        );
    }
}

fn draw_button(x: f32, y: f32, width: f32, height: f32, text: &str) -> bool {
    let (mouse_x, mouse_y) = mouse_position();

    let hovered: bool =
        mouse_x >= x && mouse_x <= x + width && mouse_y >= y && mouse_y <= y + height;
    let color: Color = if hovered { DARKGRAY } else { GRAY };

    draw_rectangle(x, y, width, height, color);
    let dimensions: TextDimensions = measure_text(text, None, FONT_SIZE as u16, 1.0);

    draw_text(
        text,
        x + (width - dimensions.width) / 2.0,
        y + (height + dimensions.height) / 2.0,
        FONT_SIZE as f32,
        WHITE,
    );
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn can_moove(player: &mut Entity, map: &Vec<Vec<Vec<Tile>>>, movement: &str) -> bool {
    let deplacement: (f32, f32) = match movement {
        "N" => (0.0, -0.1),
        "S" => (0.0, 0.1),
        "E" => (0.1, 0.0),
        "W" => (-0.1, 0.0),
        _ => (0.0, 0.0),
    };
    let (x, y) = player.get_coord();
    let (x1, y1) = deplacement;
    let new_col: usize = ((x + x1).round()) as usize;
    let new_line: usize = ((y + y1).round()) as usize;
    for tile in map[new_line][new_col].iter() {
        let (_, _, info, _) = tile.coord();
        if info == 0.0 {
            return false;
        }
    }
    return true;
}

fn draw_inventory(
    player: &mut Entity,
    map_objects: &mut Vec<Vec<Vec<Tile>>>,
) -> Vec<(String, Instant)> {
    let (x, y) = player.get_coord();
    let mut chat: Vec<(String, Instant)> = vec![];
    let inventory_tab: Vec<(String, u32, u32)> = player.get_inventory();
    let text_x: f32 = (x + 1.0) * PIX_PER_CELL * ZOOM;
    for (index, (name, qtt, cost)) in inventory_tab.iter().enumerate() {
        let text: String = format!("{} x{} - {}$", name, qtt, cost);
        let item_y: f32 = index as f32 * FONT_SIZE + y * PIX_PER_CELL * ZOOM + 10.0;
        draw_text(&text, text_x, item_y, FONT_SIZE, WHITE);
        let text_width = measure_text(&text, None, FONT_SIZE as u16, 1.0).width;
        if draw_button(
            text_x + text_width + 10.0,
            item_y - 50.0 / 3.0,
            50.0,
            FONT_SIZE,
            "DROP",
        ) {
            let dropped: String = player.drop_inventory(name.to_string());
            let tile: Tile = Tile::get_tile_from_object(name);
            map_objects[y.round() as usize][x.round() as usize].push(tile);
            let text: String = format!("{} dropped 1x{}", player.get_name(), dropped);
            chat.push((text, Instant::now()))
        }
        if draw_button(
            text_x + text_width + 60.0,
            item_y - 50.0 / 3.0,
            50.0,
            FONT_SIZE,
            "USE",
        ) {
            chat.push((player.use_items(name), Instant::now()))
        }
    }
    chat
}

fn activate_around(player: &mut Entity, map_objects: &mut Vec<Vec<Vec<Tile>>>) {
    let (px, py) = player.get_coord();
    let x: isize = px.round() as isize;
    let y: isize = py.round() as isize;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx: isize = x + dx;
            let ny: isize = y + dy;
            if nx < 0 || ny < 0 {
                continue;
            }
            let nx: usize = nx as usize;
            let ny: usize = ny as usize;
            if ny >= map_objects.len() || nx >= map_objects[ny].len() {
                continue;
            }
            for (_index, tile) in map_objects[ny][nx].iter_mut().enumerate() {
                let new_tile: Tile = Tile::activate_tile(&tile);
                if new_tile != Tile::Void {
                    *tile = new_tile
                }
            }
        }
    }
}

fn grab_object(
    player: &mut Entity,
    map_objects: &mut Vec<Vec<Vec<Tile>>>,
) -> Vec<(String, Instant)> {
    let (px, py) = player.get_coord();
    let x: usize = px.round() as usize;
    let y: usize = py.round() as usize;
    let mut destroy: Vec<(usize, usize, usize)> = vec![];
    let mut chat: Vec<(String, Instant)> = vec![];

    for (index, tile) in map_objects[y][x].iter().enumerate() {
        let item: String = tile.get_object();
        if !item.is_empty() {
            let text: String = format!("{} grabbed the item {}", player.get_name(), item);
            chat.push((text, Instant::now()));
            player.add_inventory(10, item.to_string());
            destroy.push((y, x, index));
            break;
        }
    }
    for (y, x, index) in destroy.into_iter().rev() {
        map_objects[y][x].remove(index);
    }
    chat
}

fn interact_with_others(
    player: &mut Entity,
    entities: &mut [(Entity, (Texture2D, (f32, f32)))],
    interaction: u8,
    fight: &mut Fight,
) -> Vec<(String, Instant)> {
    let (x, y) = player.get_coord();
    let mut chats: Vec<(String, Instant)> = vec![];
    for (entity, _) in entities.iter_mut() {
        let (ex, ey) = entity.get_coord();
        let dx: f32 = x - ex;
        let dy: f32 = y - ey;
        let dist: f32 = (dx * dx + dy * dy).sqrt();
        if dist <= 2.0 {
            if interaction == TALK {
                let text: String = pnj_behaviour(entity, player);
                chats.push((text, Instant::now()));
            } else if interaction == ATTACK && !player.is_fighting() {
                player.rev_combat();
                fight.add_in_team(player.get_name(), 1);
                fight.add_in_team(entity.get_name(), 2);
                let text: String = format!(
                    "{}: starts a fight against {}",
                    player.get_name(),
                    entity.get_name()
                );
                chats.push((text, Instant::now()));
            } else if interaction == ATTACK && player.is_fighting() {
                fight.add_in_team(entity.get_name(), 2);
                let text: String = format!(
                    "{} Joined the fight agains {}",
                    entity.get_name(),
                    player.get_name()
                );
                chats.push((text, Instant::now()));
            }
        }
    }
    return chats;
}

fn draw_chat(sentences: &mut Vec<(String, Instant)>, current_message: String) {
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

fn key_player(
    player: &mut Entity,
    map: &mut Vec<Vec<Vec<Tile>>>,
    entities: &mut [(Entity, (Texture2D, (f32, f32)))],
    current_message: &mut String,
    fight: &mut Fight,
) -> (Vec<(String, Instant)>, u8) {
    let mut chats: Vec<(String, Instant)> = vec![];
    let mut running: u8 = CONTINUE;
    if player.get_chatting() {
        if is_key_pressed(KeyCode::Enter) {
            if !current_message.is_empty() {
                if current_message.starts_with('>') {
                    current_message.remove(0);
                }
                if !current_message.is_empty() {
                    let text: String = format!("{}: {}", player.get_name(), current_message);
                    chats.push((text, Instant::now()));
                }
                current_message.clear();
            }
            player.rev_chatting();
        } else if is_key_pressed(KeyCode::Backspace) {
            if current_message.len() > 1 {
                current_message.pop();
            }
        } else if is_key_pressed(KeyCode::Escape) {
            current_message.clear();
            player.rev_chatting();
        } else {
            if let Some(c) = get_char_pressed() {
                if !c.is_control() {
                    current_message.push(c);
                }
            }
        }
        return (chats, running);
    }
    if is_key_down(KeyCode::W) {
        if can_moove(player, map, "N") {
            player.moove("N")
        }
    }
    if is_key_down(KeyCode::A) {
        if can_moove(player, map, "W") {
            player.moove("W")
        }
    }
    if is_key_down(KeyCode::S) {
        if can_moove(player, map, "S") {
            player.moove("S")
        }
    }
    if is_key_down(KeyCode::D) {
        if can_moove(player, map, "E") {
            player.moove("E")
        }
    }
    if is_key_pressed(KeyCode::I) {
        player.rev_print_inventory()
    }
    if is_key_pressed(KeyCode::O) {
        activate_around(player, map);
    }
    if is_key_pressed(KeyCode::T) {
        chats.extend(interact_with_others(player, entities, TALK, fight));
    }
    if is_key_pressed(KeyCode::K) {
        chats.extend(interact_with_others(player, entities, ATTACK, fight));
    }
    if is_key_pressed(KeyCode::G) {
        chats.extend(grab_object(player, map));
    }
    if is_key_pressed(KeyCode::Enter) {
        player.rev_chatting();
        current_message.push_str(">");
        while get_char_pressed().is_some() {}
    }
    if is_key_pressed(KeyCode::Escape) {
        if player.is_fighting() {
            player.rev_combat();
            running = LEAVE_COMBAT;
            let x: String = format!("{} leaved the fight", player.get_name());
            chats.push((x, Instant::now()))
        } else {
            running = QUIT;
        }
    }
    if player.can_print_inventory() {
        chats.extend(draw_inventory(player, map));
    }
    (chats, running)
}

fn draw_hud(player: &Entity) {
    let name: String = player.get_name();
    let hp: i32 = player.get_hp();
    let hp_max: i32 = player.get_hp_max();
    let (x, y) = player.get_coord();
    let max_height: f32 = screen_height();
    let max_width: f32 = screen_width();
    let mut text: String = format!("player: {}", name);
    draw_text(&text, max_width - 400.0, max_height - 90.0, 30.0, GRAY);
    text = format!("hp: {}/{}", hp, hp_max);
    draw_text(&text, max_width - 400.0, max_height - 60.0, 30.0, GRAY);
    text = format!(
        "room: {} (x: {}, y: {})",
        player.get_location(),
        x.round(),
        y.round()
    );
    draw_text(&text, max_width - 400.0, max_height - 30.0, 30.0, GRAY);
}

fn get_entity_asset(
    entity_name: &String,
    entities: &Vec<(Entity, (Texture2D, (f32, f32)))>,
) -> Option<(Texture2D, (f32, f32))> {
    for (entity, asset) in entities.iter() {
        if entity.get_name() == *entity_name {
            return Some(asset.clone());
        }
    }
    None
}

fn draw_fight_scene(
    fight: &Fight,
    tw: f32,
    th: f32,
    entities: &mut Vec<(Entity, (Texture2D, (f32, f32)))>,
    player: &mut Entity,
    player_asset: Texture2D,
    asset_coord: (f32, f32),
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
    for (i, team_one_player) in fight.get_team(1).iter().enumerate() {
        if *team_one_player == player.get_name() {
            draw_asset(
                tw,
                th,
                &player_asset,
                (9.0 + i as f32, 5.0),
                asset_coord,
                (false, false),
                0.0,
                ZOOM + 3.0,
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
                    ZOOM + 3.0,
                );
            }
        }
    }
    for (i, team_two_player) in fight.get_team(2).iter().enumerate() {
        if *team_two_player == player.get_name() {
            draw_asset(
                tw,
                th,
                &player_asset,
                (9.0 + i as f32, 20.0),
                asset_coord,
                (false, false),
                0.0,
                ZOOM + 3.0,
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
                    ZOOM + 3.0,
                );
            }
        }
    }
}

pub async fn run_gui(
    player_infos: (&mut Entity, (Texture2D, (f32, f32))),
    chats: &mut Vec<(String, Instant)>,
    entities: &mut Vec<(Entity, (Texture2D, (f32, f32)))>,
    mut map_objects: Vec<Vec<Vec<Tile>>>,
) -> (u8, (f32, f32)) {
    let texture: Texture2D = load_texture("data/assets/Dungeon_Tileset.png").await.unwrap();
    texture.set_filter(FilterMode::Nearest);
    let mut current_message: String = "".to_string();
    let tile_width: f32 = texture.width() / NB_OF_CELL;
    let tile_height: f32 = texture.height() / NB_OF_CELL;
    let (player, (player_asset, asset_coord)) = player_infos;
    let mut fight: Fight = Fight::new_fight();
    loop {
        clear_background(BLACK);
        if player.is_fighting() {
            draw_fight_scene(
                &fight,
                tile_width,
                tile_height,
                entities,
                player,
                player_asset.clone(),
                asset_coord,
            );
        } else {
            draw_dungeon(
                &map_objects,
                &texture,
                tile_width,
                tile_height,
                entities,
                player,
                player_asset.clone(),
                asset_coord,
            );
        }
        let (message_in_loop, running) = key_player(
            player,
            &mut map_objects,
            entities,
            &mut current_message,
            &mut fight,
        );
        chats.extend(message_in_loop);
        draw_chat(chats, current_message.clone());
        draw_hud(player);
        match running {
            QUIT => return (QUIT, player.get_coord()),
            LEAVE_COMBAT => fight = Fight::new_fight(),
            _ => {}
        }

        let (x, y) = player.get_coord();
        if x < 0.0 {
            return (WEST, (x, y));
        }
        if y < 0.0 {
            return (NORTH, (x, y));
        }
        if x > (map_objects[0].len() - 1) as f32 {
            return (EAST, (x, y));
        }
        if y > (map_objects.len() - 1) as f32 {
            return (SOUTH, (x, y));
        }
        next_frame().await;
    }
}
