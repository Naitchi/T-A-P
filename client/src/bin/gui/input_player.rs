use crate::drawing_utils::*;
use crate::game::Game;
use macroquad::prelude::*;
use shared::const_def::*;
use std::time::Instant;

impl Game {
    pub fn dist(&self, pos1: (f32, f32), pos2: (f32, f32)) -> f32 {
        let (x1, y1) = pos1;
        let (x2, y2) = pos2;
        ((x1 - x2).powi(2) + (y1 - y2).powi(2)).sqrt()
    }

    pub fn send_message(&mut self, message: String) {
        let (command, message_rest) = if let Some(rest) = message.strip_prefix("/JOIN") {
            ("GROUP JOIN", rest)
        } else if let Some(rest) = message.strip_prefix("/LEAVE") {
            ("GROUP LEAVE", rest)
        } else if let Some(rest) = message.strip_prefix("/GROUP CREATE") {
            ("GROUP CREATE", rest)
        } else if let Some(rest) = message.strip_prefix("/INVITE") {
            ("GROUP INVITE", rest)
        } else if let Some(rest) = message.strip_prefix("/GLOBAL") {
            ("CHAT GLOBAL", rest)
        } else if let Some(rest) = message.strip_prefix("/GROUP") {
            ("CHAT GROUP", rest)
        } else if let Some(rest) = message.strip_prefix("/ROOM") {
            ("CHAT ROOM", rest)
        } else if let Some(rest) = message.strip_prefix("/") {
            let text = format!("Error: command '/{}' not recognised", rest);
            self.chats.push((text, Instant::now()));
            ("", "")
        } else {
            ("CHAT ROOM", message.as_str())
        };

        let text = format!("{} {}", command, message_rest.trim());
        self.send_command(&text);
    }
    pub fn key_player(&mut self) -> (Vec<(String, Instant)>, u8) {
        let mut running: u8 = CONTINUE;
        if self.player.is_chatting {
            if is_key_pressed(KeyCode::Enter) {
                if !self.current_message.is_empty() {
                    if self.current_message.starts_with('>') {
                        self.current_message.remove(0);
                    }
                    if !self.current_message.is_empty() {
                        self.send_message(self.current_message.clone());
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
        if is_key_pressed(KeyCode::J) {
            self.display_quests = !self.display_quests;
        }
        if is_key_pressed(KeyCode::Q) {
            let mut talking_to: Vec<String> = vec![];
            for x in self.entities.iter() {
                if self.dist(x.pos, self.player.pos) < 1.0 {
                    let entity_name = x.name.clone();
                    talking_to.push(entity_name);
                }
            }
            for entity_name in talking_to.iter() {
                let te = entity_name.trim_matches('"');
                self.send_command(&format!("QUEST {}", te.trim()));
            }
        }
        if is_key_pressed(KeyCode::T) {
            let mut talking_to: Vec<String> = vec![];
            for x in self.entities.iter() {
                if self.dist(x.pos, self.player.pos) < 1.0 {
                    let entity_name = x.name.clone();
                    talking_to.push(entity_name);
                }
            }
            for entity_name in talking_to.iter() {
                let te = entity_name.trim_matches('"');
                self.send_command(&format!("TALK {}", te.trim()));
            }
        }
        if is_key_pressed(KeyCode::K) {
            println!("Player {} tries to fight against someone", self.player.name);
        }
        if is_key_pressed(KeyCode::G) {
            let mut grabbing: Vec<String> = vec![];
            for item in self.items.iter() {
                // if self.dist(x.pos, self.player.pos) < 1.0 {
                // let entity_name = x.name.clone();
                grabbing.push(item.id.clone());
                // }
            }
            for item_id in grabbing.iter() {
                let te = item_id.trim_matches('"');
                self.send_command(&format!("TAKE {}", te.trim()));
            }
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
        if self.display_quests {
            draw_quests(self.player.active_quests.clone(), self.zoom);
        }
        if self.player.print_inventory {
            let commands: Vec<String> = draw_inventory(&mut self.player, self.zoom);
            for command in commands.iter() {
                self.send_command(command);
            }
        }
        (self.chats.clone(), running)
    }
}
