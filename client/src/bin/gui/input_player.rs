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
        } else if let Some(rest) = message.strip_prefix("/HELP") {
            if rest.starts_with(" DUNGEON") {
                ("", "O: Open door,\nG: Take an item,\nR: Join a fight\nH: Invite in group\nG: Join a group\nT: Talk\nQ: Quest\nK: Fight,\nI: Show inventory,\nJ: Show quests\nP: Enable/Disable the interaction buttons")
            } else if rest.starts_with(" FIGHT") {
                ("", " R: Ready\nK: Attack\nF: Flee")
            } else if rest.starts_with(" PAUSE") {
                (
                    "",
                    "C: Create a group\nL: Leave a group\nEscape/Enter: Resume game\nQ: Leave",
                )
            } else if rest.starts_with(" CHAT") {
                ("",
            "/ROOM: default send message to the room\n/GLOBAL: send message to everyone\n/GROUP: send message to the group")
            } else {
                ("","/HELP CHAT: Displays commands for chat\n/HELP DUNGEON: Displays commands in dungeon\n/HELP FIGHT: Displays commands in fight\n/HELP PAUSE: Displays commands in pause")
            }
        } else if let Some(rest) = message.strip_prefix("/") {
            let text = format!("Error: command '/{}' not recognised", rest);
            self.s_chat.chats.push((text, Instant::now()));
            ("", "")
        } else {
            ("CHAT ROOM", message.as_str())
        };

        if !command.is_empty() {
            let text = format!("{} {}", command, message_rest.trim());
            self.send_command(&text);
        } else {
            self.s_chat.logs.push(message_rest.to_string());
        }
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
            while get_char_pressed().is_some() {}
        }
        let up = is_key_pressed(KeyCode::W);
        let left = is_key_pressed(KeyCode::A);
        let down = is_key_pressed(KeyCode::S);
        let right = is_key_pressed(KeyCode::D);
        let u_up = is_key_released(KeyCode::W);
        let u_left = is_key_released(KeyCode::A);
        let u_down = is_key_released(KeyCode::S);
        let u_right = is_key_released(KeyCode::D);
        let d_up = is_key_down(KeyCode::W);
        let d_left = is_key_down(KeyCode::A);
        let d_down = is_key_down(KeyCode::S);
        let d_right = is_key_down(KeyCode::D);

        let mut is_down_any = false;
        let mut keys_down: Vec<String> = Vec::new();
        if [up, left, down, right].iter().any(|&x| x) {
            self.is_moving = true;
        }
        if [d_up, d_left, d_down, d_right].iter().any(|&x| x) {
            is_down_any = true;
        }
        if d_up {
            keys_down.push("W".to_string());
        }
        if d_down {
            keys_down.push("S".to_string());
        }
        if d_left {
            keys_down.push("A".to_string());
        }
        if d_right {
            keys_down.push("D".to_string());
        }
        if u_up {
            let idx = self.direction.iter().position(|d| *d == 'N');
            if let Some(i) = idx {
                self.direction.remove(i);
            }
        }
        if u_down {
            let idx = self.direction.iter().position(|d| *d == 'S');
            if let Some(i) = idx {
                self.direction.remove(i);
            }
        }
        if u_left {
            let idx = self.direction.iter().position(|d| *d == 'W');
            if let Some(i) = idx {
                self.direction.remove(i);
            }
        }
        if u_right {
            let idx = self.direction.iter().position(|d| *d == 'E');
            if let Some(i) = idx {
                self.direction.remove(i);
            }
        }

        if up {
            self.direction.push('N');
            if let Some(ts) = self.ts_direction.get_mut(&'N') {
                *ts = Instant::now();
            }
        }
        if down {
            self.direction.push('S');
            if let Some(ts) = self.ts_direction.get_mut(&'S') {
                *ts = Instant::now();
            }
        }
        if left {
            self.direction.push('W');
            if let Some(ts) = self.ts_direction.get_mut(&'W') {
                *ts = Instant::now();
            }
        }
        if right {
            self.direction.push('E');
            if let Some(ts) = self.ts_direction.get_mut(&'E') {
                *ts = Instant::now();
            }
        }
        let dir = self.direction.clone();
        let formated_dir = self.get_direction(dir);

        if !is_down_any {
            if self.is_moving {
                self.last_direction = "".to_string();
                self.send_command("TRY_MOVE STOP");
            }
        } else {
            if let Some(d) = formated_dir.clone() {
                if d != self.last_direction && match_keys_pressed_dir(&keys_down, d.clone()) {
                    self.send_command(&format!("TRY_MOVE START {}", d));
                    self.last_direction = d;
                }
            }
        }
        if is_key_pressed(KeyCode::P) {
            self.draw_interaction_button = !self.draw_interaction_button;
        }
        if is_key_pressed(KeyCode::I) {
            if let Some(player) = self.s_entities.player_mut() {
                player.rev_print_inventory()
            }
        }
        if is_key_pressed(KeyCode::J) {
            self.display_quests = !self.display_quests;
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.display_quests {
                self.display_quests = false
            } else if let Some(player) = self.s_entities.player_mut() {
                if player.print_inventory {
                    player.print_inventory = false
                } else {
                    running = BREAK
                }
            } else {
                running = BREAK;
            }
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

pub fn match_keys_pressed_dir(keys: &[String], dir: String) -> bool {
    let expected: &[&str] = match dir.as_ref() {
        "N" => &["W"],
        "S" => &["S"],
        "W" => &["A"],
        "E" => &["D"],
        "NW" => &["W", "A"],
        "NE" => &["W", "D"],
        "SW" => &["S", "A"],
        "SE" => &["S", "D"],
        _ => return false,
    };

    keys.len() == expected.len() && expected.iter().all(|key| keys.iter().any(|k| k == key))
}
