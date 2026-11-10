use crate::{game::Game, graphical_entity::GraphicEntity};
use client::net::ServerListener;
use client::net::{init, send_command_to_serv};
use macroquad::prelude::*;
use serde_json::ser::CharEscape::ReverseSolidus;
use shared::protocol::*;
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
        println!("{:#?}", message);
        let Some(interaction) = message.to_message() else {
            return;
        };
        if let Some(rest) = interaction.strip_prefix("try_move=") {
            if let Some((x, y)) = rest.split_once(',') {
                if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                    self.player.pos = (x, y);
                    println!("Position : {:?}", self.player.pos);
                }
            }
            return;
        }
        if !interaction.is_empty() {
            self.chats.push((interaction, Instant::now()))
        }
    }

    pub fn interpret_room(&mut self, room: Room) {
        let npcs: Vec<(String, (f32, f32))> = room.pnj_coord;
        let players: Vec<(String, (f32, f32))> = room.players_coord;
        let items: Vec<ItemView> = room.items;
        self.entities = vec![];
        self.items = items;
        self.update_map(room.walls);
        self.npcs = npcs;
        self.players = players.clone();
        for (name, coord) in players.iter() {
            if *name == self.player.name {
                self.player.pos = *coord
            }
        }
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
        let (new_x, new_y) = (move_x + x, move_y + y);
        if new_x < 0.0 {
            self.change_room("MOVE west");
        } else if new_x.round() >= self.map_objects[0].len() as f32 {
            self.change_room("MOVE east");
        } else if new_y < 0.0 {
            self.change_room("MOVE north");
        } else if new_y.round() >= self.map_objects.len() as f32 {
            self.change_room("MOVE south");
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
            Err(error) => eprintln!("Erreur d'envoi : {error}"),
        }
    }
}
