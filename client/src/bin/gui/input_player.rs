use crate::drawing_utils::*;
use crate::game::Game;
use macroquad::prelude::*;
use shared::const_def::*;
use std::time::Instant;

impl Game {
    pub fn key_player(&mut self) -> (Vec<(String, Instant)>, u8) {
        let mut running: u8 = CONTINUE;
        if self.player.is_chatting {
            if is_key_pressed(KeyCode::Enter) {
                if !self.current_message.is_empty() {
                    if self.current_message.starts_with('>') {
                        self.current_message.remove(0);
                    }
                    if !self.current_message.is_empty() {
                        self.send_command(&format!("CHAT {}", self.current_message));
                        // let text: String = format!("{}: {}", self.player.get_name(), self.current_message);
                        // self.chats.push((text, Instant::now()));
                    }
                    self.current_message.clear();
                }
                self.player.rev_chatting();
            } else if is_key_pressed(KeyCode::Backspace) {
                if self.current_message.len() > 1 {
                    self.current_message.pop();
                }
            } else if is_key_pressed(KeyCode::Escape) {
                self.current_message.clear();
                self.player.rev_chatting();
            } else {
                if let Some(c) = get_char_pressed() {
                    if !c.is_control() {
                        self.current_message.push(c);
                    }
                }
            }
            return (self.chats.clone(), running);
        }
        if is_key_pressed(KeyCode::Enter) {
            self.player.rev_chatting();
            self.current_message.push_str(">");
            while get_char_pressed().is_some() {}
        }
        if is_key_down(KeyCode::W) {
            self.move_room("N");
        }
        if is_key_down(KeyCode::A) {
            self.move_room("W");
        }
        if is_key_down(KeyCode::S) {
            self.move_room("S");
        }
        if is_key_down(KeyCode::D) {
            self.move_room("E");
        }
        if is_key_pressed(KeyCode::I) {
            self.player.rev_print_inventory()
        }
        if is_key_pressed(KeyCode::O) {
            self.send_command("OPEN");
        }
        if is_key_pressed(KeyCode::T) {
            self.send_command("TALK old_man");
        }
        if is_key_pressed(KeyCode::K) {
            println!("Player {} tries to fight against someone", self.player.name);
        }
        if is_key_pressed(KeyCode::G) {
            self.send_command("TAKE ale");
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.player.is_fighting {
                println!("player {} leaves the fight", self.player.name)
                // self.player.rev_combat();
                // running = LEAVE_COMBAT;
                // let x: String = format!("{} leaved the fight", self.player.get_name());
                // self.chats.push((x, Instant::now()))
            } else {
                running = QUIT;
            }
        }
        if self.player.print_inventory {
            self.chats.extend(draw_inventory(&mut self.player));
        }
        (self.chats.clone(), running)
    }
}
