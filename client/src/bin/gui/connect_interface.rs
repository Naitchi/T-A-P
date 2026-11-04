use crate::drawing_utils::{draw_asset, draw_button};
use client::net::{init, send_command_to_serv};
use macroquad::prelude::*;
use shared::characters_enum::Characters;
use shared::const_def::*;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use crate::assets::character_coord;

async fn ask_for_name() -> Option<String> {
    let mut username = String::new();
    let mut error_message = String::new();
    loop {
        clear_background(BLACK);
        draw_text("T-A-P", 50.0, 80.0, 48.0, WHITE);
        draw_text("Enter your pseudo:", 50.0, 150.0, 28.0, WHITE);
        draw_rectangle_lines(50.0, 175.0, 350.0, 45.0, 2.0, WHITE);
        draw_text(&username, 60.0, 205.0, 25.0, YELLOW);
        draw_text(&error_message, 50.0, 260.0, 20.0, RED);
        draw_text("Enter: continue | Escape: quit", 50.0, 310.0, 20.0, GRAY);
        if is_key_pressed(KeyCode::Escape) {
            return None;
        }
        if is_key_pressed(KeyCode::Backspace) {
            username.pop();
        }
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && !c.is_whitespace() {
                username.push(c);
            }
        }
        if is_key_pressed(KeyCode::Enter) {
            let name = username.trim().to_string();
            if name.is_empty() {
                error_message = "Pseudo can't be empty.".to_string();
            } else {
                while is_key_down(KeyCode::Enter) {
                    next_frame().await;
                }

                return Some(name);
            }
        }
        next_frame().await;
    }
}

async fn ask_for_character() -> Option<Characters> {
    let character_path = "data/assets/player_assets.png";

    let char_enums = vec![
        Characters::CharPriest,
        Characters::CharGreenKnight,
        Characters::CharRedKnight,
        Characters::CharBlueKnight,
    ];

    let char_texture: Texture2D = load_texture(character_path).await.unwrap();
    char_texture.set_filter(FilterMode::Nearest);

    let tile_width = char_texture.width() / 7.0;
    let tile_height = char_texture.height() / 2.0;

    let zoom = 3.0;
    let spacing = 1.0;

    let display_width = tile_width * zoom;
    let display_height = tile_height * zoom;

    loop {
        clear_background(BLACK);

        draw_text("T-A-P", 50.0, 80.0, 48.0, WHITE);
        draw_text("Choose your character:", 50.0, 150.0, 28.0, WHITE);

        for (index, char_enum) in char_enums.iter().enumerate() {
            let x = 6.0;
            let y = 3.0 + index as f32 * (2.0 + spacing);

            draw_asset(
                tile_width,
                tile_height,
                &char_texture,
                (x, y),
                character_coord(char_enum),
                (false, false),
                0.0,
                zoom,
            );

            let pixel_x = y * tile_width * zoom + 50.0;
            let pixel_y = x * tile_height * zoom;
            if draw_button(pixel_x, pixel_y, 50.0, tile_height, "Choose", zoom) {
                return Some(char_enum.clone());
            }
        }

        next_frame().await;
    }
}

async fn show_connection_error(error: &str) -> bool {
    loop {
        clear_background(BLACK);
        draw_text("Connection to server failed", 50.0, 100.0, 30.0, RED);
        draw_text(error, 50.0, 150.0, 20.0, WHITE);
        draw_text("Escape: quit, Retry: Enter", 50.0, 220.0, 20.0, GRAY);
        if is_key_pressed(KeyCode::Escape) {
            return false;
        }
        if is_key_pressed(KeyCode::Enter) {
            return true;
        }

        next_frame().await;
    }
}

pub async fn connect() -> Option<(String, Characters, TcpStream, Receiver<String>)> {
    loop {
        match init("0.0.0.0:4242") {
            Ok((writer, event_box)) => {
                let player_name = ask_for_name().await?;
                let player_character = ask_for_character().await?;
                if let Err(error) = send_command_to_serv(
                    &mut Some(writer.try_clone().expect("Failed to clone stream")),
                    &format!("CONNECT {player_name}"),
                ) {
                    if !show_connection_error(&error).await {
                        return None;
                    }
                    continue;
                }
                match event_box.recv_timeout(Duration::from_secs(2)) {
                    Ok(response) => {
                        println!("{}", response.clone());
                        match response {
                            ref val if val == "OK connected" => response.clone(),
                            ref val if val == "ERR 201 NAME_IN_USE" => {
                                if !show_connection_error(&response.clone()).await {
                                    return None;
                                };
                                continue;
                            }
                            _ => {
                                eprintln!("Invalid server response");
                                continue;
                            }
                        };
                        return Some((player_name, player_character, writer, event_box));
                    }
                    Err(error) => {
                        if !show_connection_error("Server doesn't respond").await {
                            return None;
                        }
                    }
                }
            }
            Err(error) => {
                if !show_connection_error(&error).await {
                    return None;
                }
            }
        }
    }
}
