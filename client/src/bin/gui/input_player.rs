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

    fn send_message(&mut self, message: String) {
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
            self.s_chat.chats.push((text, Instant::now()));
            ("", "")
        } else {
            ("CHAT ROOM", message.as_str())
        };

        let text = format!("{} {}", command, message_rest.trim());
        self.send_command(&text);
    }

    pub fn key_player_dungeon(&mut self) -> u8 {
        let mut running: u8 = CONTINUE;
        let mut is_chatting = false;
        if let Some(player) = self.s_entities.player() {
            is_chatting = player.is_chatting
        }
        if is_chatting {
            if is_key_pressed(KeyCode::Enter) {
                if !self.s_chat.current_message.is_empty() {
                    if self.s_chat.current_message.starts_with('>') {
                        self.s_chat.current_message.remove(0);
                    }
                    if !self.s_chat.current_message.is_empty() {
                        self.send_message(self.s_chat.current_message.clone());
                    }
                    self.s_chat.current_message.clear();
                }
                if let Some(player) = self.s_entities.player_mut() {
                    player.rev_chatting();
                }
            } else if is_key_pressed(KeyCode::Backspace) {
                if self.s_chat.current_message.chars().count() > 1 {
                    self.s_chat.current_message.pop();
                }
            } else if is_key_pressed(KeyCode::Escape) {
                self.s_chat.current_message.clear();
                if let Some(player) = self.s_entities.player_mut() {
                    player.rev_chatting();
                }
            } else {
                while let Some(c) = get_char_pressed() {
                    if !c.is_control() {
                        self.s_chat.current_message.push(c);
                    }
                }
            }
            return running;
        }
        if is_key_pressed(KeyCode::Enter) {
            if let Some(player) = self.s_entities.player_mut() {
                player.rev_chatting();
            }
            self.s_chat.current_message.push('>');
            while let Some(_) = get_char_pressed() {}
        }
        let up = is_key_down(KeyCode::W);
        let left = is_key_down(KeyCode::A);
        let down = is_key_down(KeyCode::S);
        let right = is_key_down(KeyCode::D);
        if let Some(_) = self.last_movement.clone() {
            if !(up || right || left || down) {
                self.last_movement = None;
                self.send_command(&format!("TRY_MOVE STOP"));
                // self.send_command("MOVE_STOP");
            }
        }
        if up && right {
            self.move_room("NE");
        } else if up && left {
            self.move_room("NW");
        } else if down && right {
            self.move_room("SE");
        } else if down && left {
            self.move_room("SW");
        } else if up {
            self.move_room("N");
        } else if left {
            self.move_room("W");
        } else if down {
            self.move_room("S");
        } else if right {
            self.move_room("E");
        } else if self.last_movement != None {
            self.last_movement = None;
            self.send_command("TRY_MOVE STOP");
        }

        if is_key_pressed(KeyCode::I) {
            if let Some(player) = self.s_entities.player_mut() {
                player.rev_print_inventory()
            }
        }
        if is_key_pressed(KeyCode::O) {
            self.send_command("OPEN");
        }
        if is_key_pressed(KeyCode::J) {
            self.display_quests = !self.display_quests;
        }
        if is_key_pressed(KeyCode::Q) {
            let mut talking_to: Vec<String> = vec![];
            for x in self.s_entities.entities.iter() {
                if let Some(player) = self.s_entities.player() {
                    if self.dist(x.pos, player.pos) < 1.0 {
                        let entity_id = x.id.clone();
                        talking_to.push(entity_id);
                    }
                }
            }
            for entity_id in talking_to.iter() {
                let te = entity_id.trim_matches('"');
                self.send_command(&format!("QUEST {}", te.trim()));
            }
        }
        if is_key_pressed(KeyCode::T) {
            let mut talking_to: Vec<String> = vec![];
            for x in self.s_entities.entities.iter() {
                if let Some(player) = self.s_entities.player() {
                    if self.dist(x.pos, player.pos) < 1.0 {
                        let entity_id = x.id.clone();
                        talking_to.push(entity_id);
                    }
                }
            }
            for entity_id in talking_to.iter() {
                let te = entity_id.trim_matches('"');
                self.send_command(&format!("TALK {}", te.trim()));
            }
        }
        if is_key_pressed(KeyCode::G) {
            let mut grabbing: Vec<String> = vec![];
            for item in self.s_world.items.iter() {
                let id_string = String::from(item.id.clone());
                grabbing.push(id_string);
            }
            for item_id in grabbing.iter() {
                let te = item_id.trim_matches('"');
                self.send_command(&format!("TAKE {}", te.trim()));
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            running = QUIT;
        }
        if let Some(player) = self.s_entities.player_mut() {
            if self.display_quests {
                draw_quests(player.active_quests.clone(), self.zoom);
            }
            if player.print_inventory {
                let commands = self.s_inventory.handle_inventory(player, self.zoom);
                for command in commands.iter() {
                    self.send_command(command);
                }
            }
        }
        running
    }
}
