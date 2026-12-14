use crate::game::Game;
use client::net::send_command_to_serv;
use macroquad::prelude::*;
use shared::protocol::QuestsView;
use shared::protocol::*;
use shared::struct_fight::Fight;
use shared::struct_fight::Status::{BLUEWIN, REDWIN};

use std::time::Instant;

impl Game {
    pub fn interpret_fight_log(&mut self, fight_log: FightLog) {
        if let FightLogAction::Fled = fight_log.action {
            self.leave_fight()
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
        if serde_json::from_str::<AttackResult>(&interaction).is_ok() {
            return;
        }
        if serde_json::from_str::<Fight>(&interaction).is_ok() {
            return;
        }
        if interaction.starts_with("Status: ") {
            return;
        }
        if interaction.strip_prefix("TRY_MOVE ").is_some() {
            return;
        }
        if interaction.strip_prefix("USE CONSUM ").is_some() {
            return;
        }
        if interaction.strip_prefix("USE EQUIP ").is_some() {
            // let texture = self.s_entities.stuff_texture.clone();
            // let Some(player) = self.s_entities.player_mut() else {
            //     return;
            // };
            // player.handle_equipement(item_id, texture);
            return;
        }
        if interaction.starts_with("[GLOBAL]")
            || interaction.starts_with("[ROOM]")
            || interaction.starts_with("[GROUP]")
        {
            self.s_chat
                .chats
                .push((interaction.clone(), Instant::now()));
            return;
        }
        if !interaction.is_empty() {
            self.s_chat.logs.push(interaction.clone());
            let len = self.s_chat.logs.len();
            if len > 20 {
                self.s_chat.logs.remove(0);
            }
        }
    }

    pub fn interpret_room(&mut self, room: Room) {
        self.send_command("WHO");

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
        self.s_entities.players = room.players;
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
        let user_name = self.s_entities.player_name.clone();
        let mut opt_cmd_move: Option<&str> = None;
        for entity in self.s_entities.entities.iter_mut() {
            if entity.name == update_move.player_name {
                if entity.name == user_name {
                    if !update_move.status {
                        entity.pos = update_move.player_coord;
                        entity.flip = update_move.player_flip;
                        self.is_moving = false;
                        self.direction = Vec::new();
                        self.last_direction = "".to_string();
                    } else {
                        if !self.is_moving {
                            self.is_moving = true;
                        }
                    }
                    entity.pos = update_move.player_coord;
                    entity.flip = update_move.player_flip;
                } else {
                    entity.update_pos(update_move.player_coord);

                    entity.flip = update_move.player_flip
                }
                if entity.name == self.s_entities.player_name {
                    let (x, y) = entity.pos;
                    if x <= 0.0 {
                        opt_cmd_move = Some("MOVE west")
                    } else if x >= self.s_world.map_objects[0].len() as f32 - 1.0 {
                        opt_cmd_move = Some("MOVE east")
                    } else if y <= 0.0 {
                        opt_cmd_move = Some("MOVE north")
                    } else if y >= self.s_world.map_objects.len() as f32 - 1.0 {
                        opt_cmd_move = Some("MOVE south")
                    }
                }
            }
        }

        if !self.loading_screen {
            if let Some(cmd_move) = opt_cmd_move {
                self.change_room(cmd_move);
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

    pub fn get_direction(&self, dir: Vec<char>) -> Option<String> {
        let mut dir_ts: Vec<(char, Option<Instant>)> = Vec::new();
        for d in dir {
            let ts = self.ts_direction.get(&d);
            dir_ts.push((d, ts.copied()));
        }
        dir_ts.sort_by_key(|a| std::cmp::Reverse(a.1));
        dir_ts.truncate(2);
        if dir_ts.len() == 2 {
            let c1 = dir_ts[0].0;
            let c2 = dir_ts[1].0;

            match (c1, c2) {
                ('N', 'W') | ('W', 'N') => Some("NW".to_string()),
                ('N', 'E') | ('E', 'N') => Some("NE".to_string()),
                ('S', 'W') | ('W', 'S') => Some("SW".to_string()),
                ('S', 'E') | ('E', 'S') => Some("SE".to_string()),
                _ => {
                    dir_ts.truncate(1);
                    let c3 = dir_ts[0].0.clone().to_string();
                    Some(c3)
                }
            }
        } else if !dir_ts.is_empty() {
            dir_ts.truncate(1);
            let c3 = dir_ts[0].0.clone().to_string();
            Some(c3)
        } else {
            None
        }
    }

    fn change_room(&mut self, command: &str) {
        self.loading_screen = true;
        self.send_command(command);
        if self.is_moving {
            self.direction = Vec::new();
            self.last_direction = "".to_string();
            self.is_moving = false;
            self.send_command("TRY_MOVE STOP");
        }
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
