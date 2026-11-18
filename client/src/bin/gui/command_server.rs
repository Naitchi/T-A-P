use crate::{game::Game, graphical_entity::GraphicEntity};
use client::net::ServerListener;
use client::net::{init, send_command_to_serv};
use macroquad::prelude::*;
use serde_json::ser::CharEscape::ReverseSolidus;
use shared::protocol::*;
use shared::struct_fight::Fight;
use shared::struct_info_display::InfoDisplay;
use shared::{
    characters_enum::Characters,
    entity_state::EntityState,
    protocol::{InventoryView, ItemView, QuestsView, ServerEvent},
    tiles_enum::Tile,
};

use std::sync::mpsc::Receiver;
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
        if !interaction.is_empty() {
            self.chats.push((interaction, Instant::now()))
        }
    }

    pub fn interpret_room(&mut self, room: Room) {
        self.send_command("WHO");
        let players: Vec<(String, (f32, f32))> = room.players_coord;
        self.players_in_room = players.len() as u32;
        let items: Vec<ItemView> = room.items;
        self.player.location = room.name;
        self.items = items;
        self.update_map(room.walls);
        for (name, coord) in players.iter() {
            if *name == self.player.name {
                self.player.pos = *coord
            }
        }
    }

    pub fn interpret_leave(&mut self, player: PlayerMoveRoom) {
        let mut index_player = None;
        for (index, in_room_player) in self.players.iter().enumerate() {
            if in_room_player.name == player.player_name {
                index_player = Some(index)
            }
        }
        if let Some(index) = index_player {
            self.players.remove(index);
        }
        self.players_in_room = self.players_in_room.saturating_sub(1);
    }

    pub fn interpret_fight(&mut self, fight: Fight) {
        let mut indexes: Vec<(usize, usize)> = vec![];
        for (index_fight, red) in fight.red.iter().enumerate() {
            if self.player.id == red.id {
                self.player.update_from_server(red);
            } else {
                for (index_entities, entities) in self.entities.iter().enumerate() {
                    if red.id == entities.id {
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
            if self.player.id == blue.id {
                self.player.update_from_server(blue);
            } else {
                for (index_entities, entities) in self.entities.iter().enumerate() {
                    if blue.id == entities.id {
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
        self.move_timer += get_frame_time();

        let (x, y) = self.player.pos;
        let mut move_x = 0.0;
        let mut move_y = 0.0;
        match dir {
            "N" => move_y = -0.1,
            "S" => move_y = 0.1,
            "E" => {
                self.player.flip = false;
                move_x = 0.1
            }
            "W" => {
                self.player.flip = true;
                move_x = -0.1
            }
            _ => (),
        }
        if self.map_objects.len() <= 0 {
            return;
        }
        let (new_x, new_y) = (move_x + x, move_y + y);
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
        } else {
            self.send_command(&format!("TRY_MOVE {}", dir));
            // if self.move_timer >= self.move_cooldown {
            //     self.move_timer = 0.0;
            //     // self.send_command(&format!("TRY_MOVE {:?}", (new_x, new_y)));
            // }
            // self.player.pos = (new_x, new_y);
        }
    }

    pub fn change_room(&mut self, command: &str) {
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
