use crate::graphical_entity::GraphicEntity;
use shared::const_def::*;
use shared::tiles_enum::Tile;
use std::time::Instant;
use macroquad::prelude::*;
use crate::drawing_utils::*;


fn key_player(
    player: &mut GraphicEntity,
    current_message: &mut String,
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
    if is_key_pressed(KeyCode::Enter) {
        player.rev_chatting();
        current_message.push_str(">");
        while get_char_pressed().is_some() {}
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
    if is_key_pressed(KeyCode::Escape) {
        if player.is_fighting {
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
        chats.extend(draw_inventory(player));
    }
    (chats, running)
}


pub async fn run_gui(
    player: &mut GraphicEntity,
    chats: &mut Vec<(String, Instant)>,
    entities: &mut Vec<GraphicEntity>,
    mut map_objects: Vec<Vec<Vec<Tile>>>,
) -> (u8, (f32, f32)) {
    let texture: Texture2D = load_texture("data/assets/Dungeon_Tileset.png")
        .await
        .unwrap();
    texture.set_filter(FilterMode::Nearest);
    let mut current_message: String = "".to_string();
    let tile_width: f32 = texture.width() / NB_OF_CELL;
    let tile_height: f32 = texture.height() / NB_OF_CELL;
    loop {
        clear_background(BLACK);
        if player.is_fighting {
            draw_fight_scene(&fight, tile_width, tile_height, entities, player);
        } else {
            draw_dungeon(
                &map_objects,
                &texture,
                tile_width,
                tile_height,
                entities,
                player,
            );
        }
        let (message_in_loop, running) =
            key_player(player,  &mut current_message);
        chats.extend(message_in_loop);
        draw_chat(chats, current_message.clone());
        draw_hud(player);
        match running {
            QUIT => return (QUIT, player.pos),
            LEAVE_COMBAT => println!("Player ran away from combat")
            _ => {}
        }

        let (x, y) = player.pos;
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
