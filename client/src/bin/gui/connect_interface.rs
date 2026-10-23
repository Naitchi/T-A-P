use client::net::{init, send_command_to_serv};
use macroquad::prelude::*;
use std::net::TcpStream;
use std::sync::mpsc::Receiver;
use std::time::Duration;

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

pub async fn connect() -> Option<(String, TcpStream, Receiver<String>)> {
    loop {
        match init("0.0.0.0:4242") {
            Ok((writer, event_box)) => {
                let player_name = ask_for_name().await?;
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
                        let json: serde_json::Value = match serde_json::from_str(&response) {
                            Ok(json) => json,
                            Err(_) => {
                                eprintln!("Réponse serveur invalide");
                                continue;
                            }
                        };
                        if json.get("Err").is_some() {
                            let error =
                                json["Err"].as_str().unwrap_or("Pseudo refused").to_string();
                            if !show_connection_error(&error).await {
                                return None;
                            }

                            continue;
                        }

                        return Some((player_name, writer, event_box));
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
