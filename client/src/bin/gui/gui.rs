use crate::assets::*;
use crate::const_def::*;

use macroquad::prelude::*;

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
    entities: &mut Vec<GraphicEntity>,
    player: &mut GraphicEntity,
    player_asset: Texture2D,
    asset_coord: (f32, f32),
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
        for joueur in all_entities.iter() {
            let (px, py) = joueur.pos;
            if py.round() as usize == row {
                let text = joueur.name;
                let text_width = measure_text(&text, None, FONT_SIZE as u16, 1.0).width;
                let text_x = px * tw * ZOOM + (tw * ZOOM - text_width) / 2.0;
                let text_y = py * th * ZOOM - 5.0;

                draw_text(&text, text_x, text_y, FONT_SIZE as f32, WHITE);
                draw_asset(
                    tw,
                    th,
                    joueur.asset,
                    (py, px),
                    joueur.asset_cord,
                    (joueur.flip, false),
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

fn draw_inventory(
    player: &mut GraphicEntity,
    map_objects: &mut Vec<Vec<Vec<Tile>>>,
) -> Vec<(String, Instant)> {
    let (x, y) = player.pos;
    let mut chat: Vec<(String, Instant)> = vec![];
    let inventory_tab: Vec<(String, u32, u32)> = player.inventory;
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
            println!("player dropped {}", player.name);
            // let dropped: String = player.drop_inventory(name.to_string());
            // let tile: Tile = Tile::get_tile_from_object(name);
            // map_objects[y.round() as usize][x.round() as usize].push(tile);
            // let text: String = format!("{} dropped 1x{}", player.get_name(), dropped);
            // chat.push((text, Instant::now()))
        }
        if draw_button(
            text_x + text_width + 60.0,
            item_y - 50.0 / 3.0,
            50.0,
            FONT_SIZE,
            "USE",
        ) {
            println!("Player {} use {}", player.name, name)
            // chat.push((player.use_items(name), Instant::now()))
        }
    }
    chat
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
    player: &mut GraphicEntity,
    map: &mut Vec<Vec<Vec<Tile>>>,
    entities: &mut [(GraphicEntity, (Texture2D, (f32, f32)))],
    current_message: &mut String,
    fight: &mut Fight,
) -> (Vec<(String, Instant)>, u8) {
    let mut chats: Vec<(String, Instant)> = vec![];
    let mut running: u8 = CONTINUE;
    if player.is_chatting {
        if is_key_pressed(KeyCode::Enter) {
            if !current_message.is_empty() {
                if current_message.starts_with('>') {
                    current_message.remove(0);
                }
                if !current_message.is_empty() {
                    println!(
                        "player {} sends the message: {}",
                        player.name, current_message
                    )
                    // let text: String = format!("{}: {}", player.get_name(), current_message);
                    // chats.push((text, Instant::now()));
                }
                current_message.clear();
            }
            player.rev_chatting();
        } else if is_key_pressed(KeyCode::Backspace) {
            if current_message.chars() > 1 {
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
        println!("Player {} try to move N", player.name)
    }
    if is_key_down(KeyCode::A) {
        println!("Player {} try to move W", player.name)
    }
    if is_key_down(KeyCode::S) {
        println!("Player {} try to move S", player.name)
    }
    if is_key_down(KeyCode::D) {
        println!("Player {} try to move E", player.name)
    }
    if is_key_pressed(KeyCode::I) {
        player.rev_print_inventory()
    }
    if is_key_pressed(KeyCode::O) {
        println!("Player {} tries to grab an object", player.name);
    }
    if is_key_pressed(KeyCode::T) {
        println!("Player {} tries to talk to someone", player.name);
    }
    if is_key_pressed(KeyCode::K) {
        println!("Player {} tries to fight against someone", player.name);
    }
    if is_key_pressed(KeyCode::G) {
        println!("Player {} tries to grab an object", player.name);
    }
    if is_key_pressed(KeyCode::Enter) {
        player.rev_chatting();
        current_message.push_str(">");
        while get_char_pressed().is_some() {}
    }
    if is_key_pressed(KeyCode::Escape) {
        if player.is_fighting() {
            println!("player {} leaves the fight", player.name)
            // player.rev_combat();
            // running = LEAVE_COMBAT;
            // let x: String = format!("{} leaved the fight", player.get_name());
            // chats.push((x, Instant::now()))
        } else {
            running = QUIT;
        }
    }
    if player.print_inventory {
        chats.extend(draw_inventory(player, map));
    }
    (chats, running)
}

fn draw_hud(player: &GraphicEntity) {
    let name: String = player.name;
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
            return Some((entity.asset, entity.asset_coord));
        }
    }
    None
}

fn draw_fight_scene(
    fight: &Fight,
    tw: f32,
    th: f32,
    entities: &mut Vec<GraphicEntity>,
    player: &mut GraphicEntity,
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
        if *team_one_player == player.name {
            draw_asset(
                tw,
                th,
                player.asset,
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
        if *team_two_player == player.name {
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
    player_infos: (&mut GraphicEntity, (Texture2D, (f32, f32))),
    chats: &mut Vec<(String, Instant)>,
    entities: &mut Vec<(GraphicEntity, (Texture2D, (f32, f32)))>,
    mut map_objects: Vec<Vec<Vec<Tile>>>,
) -> (u8, (f32, f32)) {
    let texture: Texture2D = load_texture("data/assets/Dungeon_Tileset.png")
        .await
        .unwrap();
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
