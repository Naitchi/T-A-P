use crate::game::Game;
use client::net::send_command_to_serv;
use macroquad::prelude::*;
use shared::const_def::PLAYER_SPEED;
use shared::protocol::*;
use shared::protocol::{ItemView, QuestsView};
use shared::struct_fight::Fight;
use shared::struct_info_display::InfoDisplay;

use std::time::Instant;

impl Game {
    pub fn interpret_quests(&mut self, quest_update: QuestsView) {
        let mut new_quest: Vec<String> = Vec::new();
        for updt_quest in quest_update.quests.iter() {
            if self.player.active_quests.quests.is_empty() {
                new_quest = vec![updt_quest.giver.clone(), updt_quest.name.clone()]
            } else if !self
                .player
                .active_quests
                .quests
                .iter()
                .any(|quest| quest.id == updt_quest.id)
            {
                new_quest = vec![updt_quest.giver.clone(), updt_quest.name.clone()];
            }
        }
        if !new_quest.is_empty() {
            let text = format!(
                "{} added the quest '{}' to your journal",
                new_quest[0], new_quest[1],
            );
            self.chats.push((text, Instant::now()))
        }
        self.player.active_quests = quest_update;
    }

    pub fn interpret_inventory(&mut self, inventory_updt: UpdateInventory) {
        self.player.inventory = inventory_updt.inventory_view;
    }

    pub fn interpret_message(&mut self, message: ServerMessage) {
        let Some(interaction) = message.to_message() else {
            return;
        };
        if let Ok(info_display) = serde_json::from_str::<InfoDisplay>(&interaction) {
            self.entities = vec![];
            self.players = info_display.players;
            self.npcs = info_display.pnj;
            return;
        }
        if let Some(rest) = interaction.strip_prefix("try_move=") {
            if let Some((x, y)) = rest.split_once(',') {
                if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                    self.player.pos = (x, y);
                }
            }
            return;
        }
        if let Some(item_id) = interaction.strip_prefix("USE ") {
            self.player
                .handle_equipement(item_id, self.stuff_texture.clone());
            return;
        }
        if !interaction.is_empty() {
            self.chats.push((interaction, Instant::now()))
        }
    }

    pub fn interpret_room(&mut self, room: Room) {
        self.send_command("WHO");
        if self.player.location != room.name {
            self.entities.clear();
            self.players.clear();
            self.npcs.clear();
        }
        self.players_in_room = room.players_coord.len() as u32;
        if let Some((_, coord)) = room
            .players_coord
            .iter()
            .find(|(name, _)| *name == self.player.name)
        {
            self.player.pos = *coord;
        }
        self.player.location = room.name;
        self.items = room.items;
        self.update_map(room.walls);
    }

    pub fn interpret_leave(&mut self, player: PlayerMoveRoom) {
        self.players.retain(|p| p.name != player.player_name);
        self.entities.retain(|e| e.name != player.player_name);
        self.players_in_room = self.players_in_room.saturating_sub(1);
    }

    pub fn interpret_fight(&mut self, fight: Fight) {
        let mut indexes: Vec<(usize, usize)> = vec![];
        for (index_fight, red) in fight.red.iter().enumerate() {
            let red_id_string = String::from(red.id.clone());
            if self.player.id == red_id_string {
                self.player.update_from_server(red);
            } else {
                for (index_entities, entities) in self.entities.iter().enumerate() {
                    if red_id_string == entities.id {
                        indexes.push((index_fight, index_entities))
                    }
                }
            }
        }
        for (index_fight, index_entities) in indexes.iter() {
            self.entities[*index_entities].update_from_server(&fight.red[*index_fight])
        }
        indexes = vec![];
        for (index_fight, blue) in fight.blue.iter().enumerate() {
            let blue_id_string = String::from(blue.id.clone());
            if self.player.id == blue_id_string {
                self.player.update_from_server(blue);
            } else {
                for (index_entities, entities) in self.entities.iter().enumerate() {
                    if blue_id_string == entities.id {
                        indexes.push((index_fight, index_entities))
                    }
                }
            }
        }
        for (index_fight, index_entities) in indexes.iter() {
            self.entities[*index_entities].update_from_server(&fight.blue[*index_fight])
        }
        self.fight_scene = Some(fight);
    }

    pub fn move_room(&mut self, dir: &str) {
        let delta_time = get_frame_time();
        self.move_timer += get_frame_time();

        // TEST JSAM
        // let (x, y) = self.player.pos;
        // let mut move_x = 0.0;
        // let mut move_y = 0.0;
        // match dir {
        //     "N" => move_y = -0.1,
        //     "S" => move_y = 0.1,
        //     "E" => {
        //         self.player.flip = false;
        //         move_x = 0.1
        //     }
        //     "W" => {
        //         self.player.flip = true;
        //         move_x = -0.1
        //     }
        //     _ => (),
        // }
        // if self.map_objects.len() <= 0 {
        //     return;
        // }
        // let (new_x, new_y) = (move_x + x, move_y + y);
        let (x, y) = self.player.pos;
        let mut move_x = 0.0;
        let mut move_y = 0.0;
        match dir {
            "N" => move_y = -1.0,
            "S" => move_y = 1.0,
            "E" => {
                self.player.flip = false;
                move_x = 1.0
            }
            "W" => {
                self.player.flip = true;
                move_x = -1.0
            }
            _ => (),
        }
        if self.map_objects.len() <= 0 {
            return;
        }
        let (new_x, new_y) = (
            move_x * delta_time * PLAYER_SPEED + x,
            move_y * delta_time * PLAYER_SPEED + y,
        );
        self.player.pos = (new_x, new_y);
        // END TEST JSAM

        if new_x < 0.0 {
            self.change_room("MOVE west");
            self.send_command("INFO_DISPLAY");
        } else if new_x.round() >= self.map_objects[0].len() as f32 {
            self.change_room("MOVE east");
            self.send_command("INFO_DISPLAY");
        } else if new_y < 0.0 {
            self.change_room("MOVE north");
            self.send_command("INFO_DISPLAY");
        } else if new_y.round() >= self.map_objects.len() as f32 {
            self.change_room("MOVE south");
            self.send_command("INFO_DISPLAY");
        } else if let Some(ref last_dir) = self.last_movement {
            if *last_dir != dir.to_string() {
                self.send_command(&format!("TRY_MOVE START {}", dir));
            }
            // if self.move_timer >= self.move_cooldown {
            //     self.move_timer = 0.0;
            //     // self.send_command(&format!("TRY_MOVE {:?}", (new_x, new_y)));
            // }
            // self.player.pos = (new_x, new_y);
        }
    }

    fn change_room(&mut self, command: &str) {
        self.send_command(command);
    }

    pub fn send_command(&self, command: &str) {
        match send_command_to_serv(
            &mut Some(self.writer.try_clone().expect("Failed to clone stream")),
            command,
        ) {
            Ok(()) => {}
            Err(error) => eprintln!("Sending failed : {error}"),
        }
    }
}
