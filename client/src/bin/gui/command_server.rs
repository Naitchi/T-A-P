use crate::{game::Game, graphical_entity::GraphicEntity};
use client::net::ServerListener;
use client::net::{init, send_command_to_serv};
use macroquad::prelude::*;
use shared::protocol::*;
use shared::{
    characters_enum::Characters,
    entity_state::EntityState,
    protocol::{InventoryView, ItemView, QuestsView, ServerEvent},
    tiles_enum::Tile,
};

use std::sync::mpsc::Receiver;
use std::time::Instant;

pub fn str_to_tile(index: &str) -> Tile {
    // usefull for the passage from seed to map. convert a str to its corresponding enum
    match index {
        "DW" => Tile::DoubleWall,
        "W" => Tile::WWall1,
        "W2" => Tile::WWall2,
        "N1" => Tile::NWall1,
        "N2" => Tile::NWall2,
        "D" => Tile::Door,
        "Dr" => Tile::Doorrev,
        "E" => Tile::EWall1,
        "E2" => Tile::EWall2,
        "SW" => Tile::SwAngle,
        "SE" => Tile::SeAngle,
        "S" => Tile::SWall,
        "F1" => Tile::Floor1,
        "F2" => Tile::Floor2,
        "F3" => Tile::Floor3,
        "F4" => Tile::Floor4,
        "F5" => Tile::Floor5,
        "F6" => Tile::Floor6,
        "F7" => Tile::Floor7,
        "F8" => Tile::Floor8,
        "S5" => Tile::S5,
        "S4" => Tile::S4,
        "." => Tile::Void,
        "T" => Tile::NTorch,
        "Sp2" => Tile::Spider2,
        "Sk" => Tile::Skeleton,
        "DL1" => Tile::LatDoor1,
        "DL2" => Tile::LatDoor2,
        "DO1" => Tile::DoorOpen1,
        "DO2" => Tile::DoorOpen2,
        "Chest" => Tile::Chest,
        "Sp1" => Tile::Spider1,
        "Pot" => Tile::Pot,
        "K1" => Tile::Key1,
        "K2" => Tile::Key2,
        _ => Tile::Empty,
    }
}

fn fill_walls(map_objects: &mut Vec<Vec<Vec<Tile>>>, map_walls: &Vec<String>) {
    // takes map object, an empty vec and fills it of corresponding tiles readed in map_walls
    let mut line: usize = 0;
    let max_rows: usize = map_walls.len();
    let max_cols: usize = map_walls
        .iter()
        .map(|row| row.split_whitespace().count())
        .max()
        .unwrap_or(0);
    for row_str in map_walls {
        let mut col: usize = 0;
        let mut walls_row: Vec<Vec<Tile>> = vec![];
        for token in row_str.split_whitespace() {
            let mut cell_infos: Vec<Tile> = vec![];
            for index in token.split(',') {
                let tile_wall: Tile = str_to_tile(index);
                if tile_wall != Tile::Empty {
                    cell_infos.push(tile_wall)
                }
            }
            walls_row.push(cell_infos);
            col += 1;
        }
        while col < max_cols {
            walls_row.push(vec![Tile::Void]);
            col += 1;
        }

        map_objects.push(walls_row);
        line += 1;
    }
    while line < max_rows {
        map_objects.push(vec![vec![Tile::Void]; max_cols]);
        line += 1;
    }
}

impl Game {
    // pub fn interpret_response(&mut self) {
    //     let message = self.poll_server_messages();
    //     if message.is_empty() {
    //         return;
    //     }
    //     self.handle_server_line(message);
    // }

    pub fn interpret_quests(&mut self, update: &serde_json::Value) {
        let quest_update: QuestsView = match serde_json::from_value(update.clone()) {
            Ok(data) => data,
            Err(error) => {
                eprintln!("Error while parsing quests : {error}");
                return;
            }
        };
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

    pub fn interpret_inventory(&mut self, inventory_updt: &serde_json::Value) {
        let inventory: InventoryView =
            match serde_json::from_value(inventory_updt["inventory_view"].clone()) {
                Ok(items) => items,
                Err(error) => {
                    eprintln!("Erreur lors du parsing des items : {error}");
                    return;
                }
            };
        self.player.inventory = inventory
    }

    pub fn interpret_talk(&mut self, talking: &serde_json::Value) {
        let Some(interaction) = talking.as_array() else {
            return;
        };
        if interaction.len() == 2 {
            self.chats.push((
                format!("{}: {}", interaction[0], interaction[1]),
                Instant::now(),
            ))
        }
    }

    pub fn interpret_look(&mut self, room: &serde_json::Value) {
        let npcs = room["npcs"].as_array().unwrap();
        let players = room["players"].as_array().unwrap();
        let items: Vec<ItemView> = match serde_json::from_value(room["items"].clone()) {
            Ok(items) => items,
            Err(error) => {
                eprintln!("Erreur lors du parsing des items : {error}");
                return;
            }
        };
        self.items = items;
        let seed: Vec<String> = room["seed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|line| line.to_string())
            .collect();

        let mut map_objects: Vec<Vec<Vec<Tile>>> = Vec::new();
        fill_walls(&mut map_objects, &seed);
        self.update_map(map_objects);
        self.npcs_names = vec![];
        self.entities = vec![];
        for x in npcs {
            self.npcs_names.push(x.to_string());
        }
        self.player.pos = (1.0, 1.0)
    }

    pub fn move_room(&mut self, dir: &str) {
        self.move_timer += get_frame_time();

        let (x, y) = self.player.pos;
        let mut move_x = 0.0;
        let mut move_y = 0.0;
        match dir {
            "N" => move_y = -0.1,
            "S" => move_y = 0.1,
            "E" => move_x = 0.1,
            "W" => move_x = -0.1,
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
            if self.move_timer >= self.move_cooldown {
                self.move_timer = 0.0;
                // self.send_command(&format!("TRY_MOVE {:?}", (new_x, new_y)));
            }
            self.player.pos = (new_x, new_y);
        }
    }

    pub fn change_room(&mut self, command: &str) {
        self.send_command(command);
        // self.update_map(map_objects);
        self.get_room_infos();
    }
    pub fn get_room_infos(&mut self) {
        self.send_command("LOOK");
        self.send_command("ENTITIES");
    }

    pub fn send_command(&mut self, command: &str) {
        match send_command_to_serv(
            &mut Some(self.writer.try_clone().expect("Failed to clone stream")),
            command,
        ) {
            Ok(()) => println!("Commande envoyée : {command}"),
            Err(error) => eprintln!("Erreur d'envoi : {error}"),
        }
    }

    pub fn poll_server_messages(&mut self) -> String {
        if let Some(receiver) = &self.event_box {
            loop {
                match receiver.try_recv() {
                    Ok(line) => {
                        return line;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        // Aucun nouveau message pour le moment.
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        eprintln!("Connexion au serveur perdue.");
                        break;
                    }
                }
            }
        }
        return "".to_string();
    }
}

// impl Game {
//     pub fn interpret_response(&mut self) {
//         let message = self.poll_server_messages();
//         if message.is_empty() {
//             return;
//         }
//         println!("recu: {}", message);
// if let Some(rest) = message.strip_prefix("EVT UPDATE room=") {
//     let room: serde_json::Value = match serde_json::from_str(rest) {
//         Ok(room) => room,
//         Err(error) => {
//             eprintln!("JSON invalide : {error}");
//             return;
//         }
//     };
//     self.interpret_look(&room);
// }
// if let Some(rest) = message.strip_prefix("OK group=") {
//     let text = format!("[GROUP] You are now in group {}", rest);
//     self.chats.push((text, Instant::now()));
// }
// if let Some(rest) = message.strip_prefix("OK") {
//     let room: serde_json::Value = match serde_json::from_str(rest) {
//         Ok(room) => room,
//         Err(error) => {
//             eprintln!("JSON invalide : {error}");
//             return;
//         }
//     };
//     self.interpret_talk(&room);
// }
// if let Some(rest) = message.strip_prefix("EVT UPDATE inventory=") {
//     let room: serde_json::Value = match serde_json::from_str(rest) {
//         Ok(room) => room,
//         Err(error) => {
//             eprintln!("JSON invalide : {error}");
//             return;
//         }
//     };
//     self.interpret_inventory(&room);
// }
// if let Some(rest) = message.strip_prefix("EVT UPDATE QUESTS quests=") {
//     let room: serde_json::Value = match serde_json::from_str(rest) {
//         Ok(room) => room,
//         Err(error) => {
//             eprintln!("JSON invalide : {error}");
//             return;
//         }
//     };
//     self.interpret_quests(&room);
// }
// if let Some(rest) = message.strip_prefix("EVT ") {
//     if let Some(rest) = rest.strip_prefix("GROUP INVITE ") {
//         let player = rest.trim();
//         let text = format!(
//             "[GROUP] {} invited you to his group. '/JOIN {}' to join his group",
//             player, player
//         );
//         self.chats.push((text, Instant::now()));
//         return;
//     }
//     let (scope, rest) = if let Some(rest) = rest.strip_prefix("ROOM CHAT ") {
//         ("ROOM", rest)
//     } else if let Some(rest) = rest.strip_prefix("GLOBAL CHAT ") {
//         ("GLOBAL", rest)
//     } else if let Some(rest) = rest.strip_prefix("GROUP CHAT ") {
//         ("GROUP", rest)
//     } else {
//         return;
//     };

//     if let Some((player, message)) = rest.split_once(' ') {
//         let text = format!("[{}] {}: {}", scope, player, message);
//         self.chats.push((text, Instant::now()));
//     }
// }
// }
