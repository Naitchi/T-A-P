use crate::game::Game;
use client::net::send_command_to_serv;
use macroquad::prelude::*;
use shared::const_def::PLAYER_SPEED;
use shared::protocol::QuestsView;
use shared::protocol::*;
use shared::struct_fight::Fight;
use shared::struct_fight::Status::{BLUEWIN, REDWIN};
use shared::struct_info_display::InfoDisplay;

use std::time::Instant;

impl Game {
    pub fn interpret_fight_log(&mut self, fight_log: FightLog) {
        match fight_log.action {
            FightLogAction::Fled => self.leave_fight(),
            _ => {}
        }
    }

    fn leave_fight(&mut self) {
        if let Some(player) = self.s_entities.player_mut() {
            player.is_fighting = false;
        }
        self.s_fight.fight_scene = None;
        self.s_fight.target = None;
        self.s_fight.fight_consumable_scroll = 0.0;
        self.s_fight.fight_equipement_scroll = 0.0;
        self.s_fight.selected_fight_item = None;
        self.s_fight.fight_logs.clear();
    }

    pub fn interpret_quests(&mut self, quest_update: QuestsView) {
        let mut new_quest: Vec<String> = Vec::new();
        let Some(player) = self.s_entities.player_mut() else {
            return;
        };
        for updt_quest in quest_update.quests.iter() {
            if player.active_quests.quests.is_empty() {
                new_quest = vec![updt_quest.giver.clone(), updt_quest.name.clone()]
            } else if !player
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
            self.s_chat.chats.push((text, Instant::now()))
        }
        player.active_quests = quest_update;
    }

    pub fn interpret_inventory(&mut self, inventory_updt: UpdateInventory) {
        let Some(player) = self.s_entities.player_mut() else {
            return;
        };
        player.inventory = inventory_updt.inventory_view;
    }

    pub fn interpret_message(&mut self, message: ServerMessage) {
        let Some(interaction) = message.to_message() else {
            return;
        };
        if let Ok(_) = serde_json::from_str::<InfoDisplay>(&interaction) {
            return;
        }
        if let Ok(_) = serde_json::from_str::<AttackResult>(&interaction) {
            return;
        }
        if let Ok(_) = serde_json::from_str::<Fight>(&interaction) {
            return;
        }
        if interaction.starts_with("Status: ") {
            return;
        }
        if let Some(_) = interaction.strip_prefix("TRY_MOVE ") {
            return;
        }
        if let Some(item_id) = interaction.strip_prefix("USE ") {
            let texture = self.s_entities.stuff_texture.clone();
            let Some(player) = self.s_entities.player_mut() else {
                return;
            };
            player.handle_equipement(item_id, texture);
            return;
        }
        if !interaction.is_empty() {
            self.s_chat.chats.push((interaction, Instant::now()))
        }
    }

    pub fn interpret_room(&mut self, room: Room) {
        self.send_command("WHO");
        self.s_entities.players.clear();

        let name = self.s_entities.player_name.clone();
        self.s_entities.entities.retain(|e| e.name == name);
        self.s_entities.players_in_room = room.players.len() as u32;
        if let Some(entity) = room
            .players
            .iter()
            .find(|entity| entity.name == self.s_entities.player_name)
        {
            if let Some(player) = self.s_entities.player_mut() {
                player.pos = entity.coord;
            };
        }
        self.s_entities.npcs = room.npcs;
        if let Some(player) = self.s_entities.player_mut() {
            player.location = room.name;
        };
        self.s_world.items = room.items;
        self.update_map(room.walls);
        self.loading_screen = false;
    }

    pub fn interpret_leave(&mut self, player: PlayerMoveRoom) {
        self.s_entities
            .players
            .retain(|p| p.name != player.player_name);
        self.s_entities
            .entities
            .retain(|e| e.name != player.player_name);
        self.s_entities.players_in_room = self.s_entities.players_in_room.saturating_sub(1);
    }

    pub fn interpret_movement(&mut self, update_move: UpdateMovement) {
        if update_move.player_name == self.s_entities.player_name {
            if let Some(player) = self.s_entities.player_mut() {
                player.pos = update_move.player_coord
            }
        }
        for entity in self.s_entities.entities.iter_mut() {
            if entity.name == update_move.player_name {
                entity.update_pos(update_move.player_coord);
            }
        }
    }

    pub fn interpret_fight(&mut self, fight: Fight) {
        let mut indexes: Vec<(usize, usize)> = vec![];
        for (index_fight, red) in fight.red.iter().enumerate() {
            if let Some(player) = self.s_entities.player_mut() {
                if player.id == String::from(red.id) {
                    player.update_from_server(red);
                }
            } else {
                for (index_entities, entities) in self.s_entities.entities.iter().enumerate() {
                    if String::from(red.id) == entities.id {
                        indexes.push((index_fight, index_entities))
                    }
                }
            }
        }
        for (index_fight, index_entities) in indexes.iter() {
            self.s_entities.entities[*index_entities].update_from_server(&fight.red[*index_fight])
        }
        indexes = vec![];
        for (index_fight, blue) in fight.blue.iter().enumerate() {
            if let Some(player) = self.s_entities.player_mut() {
                if player.id == String::from(blue.id) {
                    player.update_from_server(blue);
                }
            } else {
                for (index_entities, entities) in self.s_entities.entities.iter().enumerate() {
                    if String::from(blue.id) == entities.id {
                        indexes.push((index_fight, index_entities))
                    }
                }
            }
        }
        for (index_fight, index_entities) in indexes.iter() {
            self.s_entities.entities[*index_entities].update_from_server(&fight.blue[*index_fight])
        }
        if fight.status == REDWIN || fight.status == BLUEWIN {
            self.leave_fight();
            return;
        }
        self.s_fight.fight_scene = Some(fight);
    }

    pub fn move_room(&mut self, dir: &str) {
        println!("{dir}");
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
        let Some(player) = self.s_entities.player_mut() else {
            return;
        };
        let (x, y) = player.pos;
        if self.s_world.map_objects.len() <= 0 {
            return;
        }
        if x < 0.0 {
            self.change_room("MOVE west");
            self.send_command("INFO_DISPLAY");
        } else if x.round() >= self.s_world.map_objects[0].len() as f32 {
            self.change_room("MOVE east");
            self.send_command("INFO_DISPLAY");
        } else if y < 0.0 {
            self.change_room("MOVE north");
            self.send_command("INFO_DISPLAY");
        } else if y.round() >= self.s_world.map_objects.len() as f32 {
            self.change_room("MOVE south");
            self.send_command("INFO_DISPLAY");
        } else {
            if let Some(ref last_dir) = self.last_movement {
                if *last_dir != dir.to_string() {
                    self.send_command(&format!("TRY_MOVE STOP"));
                    self.send_command(&format!("TRY_MOVE START {}", dir));
                    self.last_movement = Some(dir.to_string());
                }
            } else {
                self.last_movement = Some(dir.to_string());
                self.send_command(&format!("TRY_MOVE START {}", dir));
            }
        }
    }

    fn change_room(&mut self, command: &str) {
        self.loading_screen = true;
        self.send_command(command);
    }

    pub fn send_command(&self, command: &str) {
        println!("{command}");
        match send_command_to_serv(
            &mut Some(self.writer.try_clone().expect("Failed to clone stream")),
            command,
        ) {
            Ok(()) => {}
            Err(error) => eprintln!("Sending failed : {error}"),
        }
    }
}
