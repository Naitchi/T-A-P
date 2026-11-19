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
        } else if let Some(rest) = message.strip_prefix("/ATTACK JOIN") {
            ("ATTACK JOIN", rest)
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

    pub fn key_player_dungeon(&mut self) -> u8 {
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
                if self.current_message.chars().count() > 1 {
                    self.current_message.pop();
                }
            } else if is_key_pressed(KeyCode::Escape) {
                self.current_message.clear();
                self.player.rev_chatting();
            } else {
                while let Some(c) = get_char_pressed() {
                    if !c.is_control() {
                        self.current_message.push(c);
                    }
                }
            }
            return running;
        }
        if is_key_pressed(KeyCode::Enter) {
            self.player.rev_chatting();
            self.current_message.push('>');
            while let Some(_) = get_char_pressed() {}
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
                    let entity_id = x.id.clone();
                    talking_to.push(entity_id);
                }
            }
            for entity_id in talking_to.iter() {
                let te = entity_id.trim_matches('"');
                self.send_command(&format!("QUEST {}", te.trim()));
            }
        }
        if is_key_pressed(KeyCode::T) {
            let mut talking_to: Vec<String> = vec![];
            for x in self.entities.iter() {
                if self.dist(x.pos, self.player.pos) < 1.0 {
                    let entity_id = x.id.clone();
                    talking_to.push(entity_id);
                }
            }
            for entity_id in talking_to.iter() {
                let te = entity_id.trim_matches('"');
                self.send_command(&format!("TALK {}", te.trim()));
            }
        }
        if is_key_pressed(KeyCode::G) {
            let mut grabbing: Vec<String> = vec![];
            for item in self.items.iter() {
                grabbing.push(item.id.clone());
            }
            for item_id in grabbing.iter() {
                let te = item_id.trim_matches('"');
                self.send_command(&format!("TAKE {}", te.trim()));
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            running = QUIT;
        }
        if self.display_quests {
            draw_quests(self.player.active_quests.clone(), self.zoom);
        }
        if self.player.print_inventory {
            let (commands, scroll_offset) =
                draw_inventory(&mut self.player, self.zoom, &mut self.inventory_scroll);
            self.inventory_scroll = scroll_offset;
            for command in commands.iter() {
                self.send_command(command);
            }
        }
        running
    }
}
