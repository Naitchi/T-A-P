use crate::color_def::{BACKGROUND_COLOR, BUTTON_COLOR, BUTTON_HOVER, SELECTED_COLOR, TEXT_COLOR};
use crate::drawing_utils::{draw_asset, draw_button};
use client::net::{init, send_command_to_serv};
use macroquad::prelude::*;
use shared::characters_enum::Characters;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use crate::assets::character_coord;

async fn ask_for_name() -> Option<String> {
    let mut username = String::new();
    let mut error_message = String::new();
    let base_width = 1280.0;
    let base_height = 720.0;
    loop {
        let scale_x = screen_width() / base_width;
        let scale_y = screen_height() / base_height;
        let zoom = scale_x.min(scale_y);
        clear_background(BACKGROUND_COLOR);
        let title = "TAP";
        let title_size = 64.0 * zoom;
        let title_width = measure_text(title, None, title_size as u16, 1.0).width;
        draw_text(
            title,
            (screen_width() - title_width) / 2.0,
            100.0 * zoom,
            title_size,
            TEXT_COLOR,
        );
        let subtitle = "Enter your pseudo";
        let subtitle_size = 32.0 * zoom;
        let subtitle_width = measure_text(subtitle, None, subtitle_size as u16, 1.0).width;
        draw_text(
            subtitle,
            (screen_width() - subtitle_width) / 2.0,
            170.0 * zoom,
            subtitle_size,
            TEXT_COLOR,
        );
        let input_width = 400.0 * zoom;
        let input_height = 55.0 * zoom;

        let input_x = (screen_width() - input_width) / 2.0;
        let input_y = 260.0 * zoom;
        draw_rectangle(input_x, input_y, input_width, input_height, BUTTON_COLOR);
        draw_rectangle_lines(
            input_x,
            input_y,
            input_width,
            input_height,
            2.0 * zoom,
            SELECTED_COLOR,
        );
        let username_size = 28.0 * zoom;
        let username_dimensions = measure_text(&username, None, username_size as u16, 1.0);
        draw_text(
            &username,
            input_x + 15.0 * zoom,
            input_y + (input_height + username_dimensions.height) / 2.0,
            username_size,
            TEXT_COLOR,
        );
        if !error_message.is_empty() {
            let error_size = 20.0 * zoom;
            let error_width = measure_text(&error_message, None, error_size as u16, 1.0).width;
            draw_text(
                &error_message,
                (screen_width() - error_width) / 2.0,
                360.0 * zoom,
                error_size,
                RED,
            );
        }
        let instructions = "Enter: continue  |  Escape: quit";
        let instructions_size = 20.0 * zoom;
        let instructions_width =
            measure_text(instructions, None, instructions_size as u16, 1.0).width;
        draw_text(
            instructions,
            (screen_width() - instructions_width) / 2.0,
            440.0 * zoom,
            instructions_size,
            GRAY,
        );
        if is_key_pressed(KeyCode::Escape) {
            return None;
        }
        if is_key_pressed(KeyCode::Backspace) {
            username.pop();
            error_message.clear();
        }
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && !c.is_whitespace() {
                username.push(c);
                error_message.clear();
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

    let char_enums = [
        Characters::CharPriest,
        Characters::CharGreenKnight,
        Characters::CharRedKnight,
        Characters::CharBlueKnight,
    ];

    let char_texture: Texture2D = load_texture(character_path).await.unwrap();
    char_texture.set_filter(FilterMode::Nearest);

    let tile_width = char_texture.width() / 7.0;
    let tile_height = char_texture.height() / 2.0;

    let base_width = 1280.0;
    let base_height = 720.0;

    loop {
        let scale_x = screen_width() / base_width;
        let scale_y = screen_height() / base_height;
        let zoom = scale_x.min(scale_y) * 2.0;
        clear_background(BACKGROUND_COLOR);
        let title = "TAP";
        let title_size = 64.0 * zoom;
        let title_width = measure_text(title, None, title_size as u16, 1.0).width;
        draw_text(
            title,
            (screen_width() - title_width) / 2.0,
            100.0 * zoom,
            title_size,
            TEXT_COLOR,
        );
        let subtitle = "Choose your character";
        let subtitle_size = 32.0 * zoom;
        let subtitle_width = measure_text(subtitle, None, subtitle_size as u16, 1.0).width;
        draw_text(
            subtitle,
            (screen_width() - subtitle_width) / 2.0,
            170.0 * zoom,
            subtitle_size,
            TEXT_COLOR,
        );
        let sprite_zoom = 2.0 * zoom;
        let character_width = tile_width * sprite_zoom;
        let character_height = tile_height * sprite_zoom;
        let spacing = 40.0 * zoom;
        let total_width =
            char_enums.len() as f32 * character_width + (char_enums.len() - 1) as f32 * spacing;
        let start_x = (screen_width() - total_width) / 2.0;
        let character_y = 240.0 * zoom;
        for (index, char_enum) in char_enums.iter().enumerate() {
            let pixel_x = start_x + index as f32 * (character_width + spacing);
            let map_x = pixel_x / (tile_width * sprite_zoom);
            let map_y = character_y / (tile_height * sprite_zoom);
            draw_asset(
                tile_width,
                tile_height,
                &char_texture,
                (map_y, map_x),
                character_coord(char_enum),
                (false, false),
                0.0,
                sprite_zoom,
            );
            let button_text: &str = "Choose";
            let button_font_size = 15.0 * zoom;
            let text_width = measure_text(button_text, None, button_font_size as u16, 1.0).width;
            let button_width = text_width + 24.0 * zoom;
            let button_height = 40.0 * zoom;
            let button_x = pixel_x + (character_width - button_width) / 2.0;
            let button_y = character_y + character_height + 25.0 * zoom;
            if draw_button(
                button_x,
                button_y,
                button_width,
                button_height,
                button_text,
                zoom,
                BUTTON_HOVER,
                BUTTON_COLOR,
                TEXT_COLOR,
            ) {
                return Some(char_enum.clone());
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            return None;
        }
        next_frame().await;
    }
}

async fn show_connection_error(error: &str) -> bool {
    loop {
        clear_background(BACKGROUND_COLOR);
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
        // match init("192.168.122.1:4242") {
        match init("0.0.0.0:4242") {
            Ok((writer, event_box)) => {
                let player_name = ask_for_name().await?;
                let player_character = ask_for_character().await?;
                let character_json = serde_json::to_string(&player_character).unwrap();
                println!(
                    "{}",
                    &format!("CONNECT {player_name} {:?}", player_character)
                );
                if let Err(error) = send_command_to_serv(
                    &mut Some(writer.try_clone().expect("Failed to clone stream")),
                    &format!("CONNECT {player_name} {character_json}"),
                ) {
                    if !show_connection_error(&error).await {
                        return None;
                    }
                    continue;
                }
                match event_box.recv_timeout(Duration::from_secs(2)) {
                    Ok(response) => {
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
                    Err(_error) => {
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
