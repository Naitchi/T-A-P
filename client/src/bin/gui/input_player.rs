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
        // let allowed_mov = ["NE", "NW", "SE", "SW", "N", "W", "S", "E"];
        // if let Some(_) = self.last_movement.clone() {
        //     if !(up || right || down || left) {
        //         self.last_movement = None;
        //         self.send_command(&format!("TRY_MOVE STOP"));
        //         // self.send_command("MOVE_STOP");
        //     }
        // }
        // let mut dir: Vec<char> = Vec::new();
        // let mut is_pressed_any = false;
        let mut is_down_any = false;
        if vec![up, left, down, right].iter().any(|&x| x) {
            self.is_moving = true;
            // is_pressed_any = true;
        }
        if vec![d_up, d_left, d_down, d_right].iter().any(|&x| x) {
            is_down_any = true;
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
        // if is_key_down(KeyCode::W) {
        //     dir.push('N')
        // }
        // if is_key_down(KeyCode::S) {
        //     dir.push('S')
        // }
        // if is_key_down(KeyCode::A) {
        //     dir.push('W')
        // }
        // if is_key_down(KeyCode::D) {
        //     dir.push('E')
        // }

        // if up && right {
        //     if self.last_movement.is_some() {
        //         self.send_command("TRY_MOVE STOP");
        //     }
        //     self.send_command("TRY_MOVE START NE");
        //     self.last_movement = Some("NE".to_string());
        // } else if up && left {
        //     if self.last_movement.is_some() {
        //         self.send_command("TRY_MOVE STOP");
        //     }
        //     self.send_command("TRY_MOVE START NW");
        //     self.last_movement = Some("NW".to_string());
        // } else if down && right {
        //     if self.last_movement.is_some() {
        //         self.send_command("TRY_MOVE STOP");
        //     }
        //     self.send_command("TRY_MOVE START SE");
        //     self.last_movement = Some("SE".to_string());
        // } else if down && left {
        //     if self.last_movement.is_some() {
        //         self.send_command("TRY_MOVE STOP");
        //     }
        //     self.send_command("TRY_MOVE START SW");
        //     self.last_movement = Some("SW".to_string());
        // } else if up {
        //     if self.last_movement.is_some() {
        //         self.send_command("TRY_MOVE STOP");
        //     }
        //     self.send_command("TRY_MOVE START N");
        //     self.last_movement = Some("N".to_string());
        // } else if left {
        //     if self.last_movement.is_some() {
        //         self.send_command("TRY_MOVE STOP");
        //     }
        //     self.send_command("TRY_MOVE START W");
        //     self.last_movement = Some("W".to_string());
        // } else if down {
        //     if self.last_movement.is_some() {
        //         self.send_command("TRY_MOVE STOP");
        //     }
        //     self.send_command("TRY_MOVE START S");
        //     self.last_movement = Some("S".to_string());
        // } else if right {
        //     if self.last_movement.is_some() {
        //         self.send_command("TRY_MOVE STOP");
        //     }
        //     self.send_command("TRY_MOVE START E");
        //     self.last_movement = Some("E".to_string());
        // } else {
        //     if self.last_movement != None
        //         && !is_key_down(KeyCode::W)
        //         && !is_key_down(KeyCode::A)
        //         && !is_key_down(KeyCode::S)
        //         && !is_key_down(KeyCode::D)
        //     {
        //         self.last_movement = None;
        //         self.send_command("TRY_MOVE STOP");
        //     }
        // }
        // if let Some(graph) = self.s_entities.player_mut() {
        //     println!("player pos {:#?}", graph.pos);
        // }
        let dir = self.direction.clone();
        let formated_dir = self.get_direction(dir);
        // if is_pressed_any
        // {
        // if let Some(d) = formated_dir.clone() {
        //     if d != self.last_direction {
        //         self.send_command(&format!("TRY_MOVE START {}", d));
        //         self.last_direction = d;
        //     }
        // }
        // }
        if !is_down_any {
            // if self.is_moving {
            if self.last_try_move == "START".to_string() {
                self.last_try_move = "STOP".to_string();
                self.last_direction = "".to_string();
                self.send_command("TRY_MOVE STOP");
            }
            // }
            self.is_moving = false;
        } else {
            if let Some(d) = formated_dir.clone() {
                if d != self.last_direction {
                    self.last_try_move = "START".to_string();
                    self.send_command(&format!("TRY_MOVE START {}", d));
                    self.last_direction = d;
                }
            }
            if self.is_moving {
                self.move_room(formated_dir);
            }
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
