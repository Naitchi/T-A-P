
// use shared::protocol::Position;

use shared::protocol::{Room, CommandResult, CommandValue};

use crate::protocol::commands::{Command, CommandType};
use super::player::Entity;
use super::world_config::{WorldConfig};
use std::collections::HashMap;
use std::result::Result;

pub struct WorldData {
    pub world_config: WorldConfig,
    pub players_state: HashMap<String, Entity>,
    pub map_location_name_id: HashMap<String, String>
}



impl WorldData {
    pub fn new(world_config: WorldConfig) -> WorldData {
        let players_state = HashMap::new();
        let mut map_location_name_id = HashMap::new();
        for (k, v) in world_config.world.locations.iter() {
            map_location_name_id.insert(v.name.clone(), k.clone());
        }

        WorldData {
            world_config,
            players_state,
            map_location_name_id,
        }
    }

    pub fn add_player(&mut self, to_add: Entity) {
        if !self.players_state.keys().any(|player| *player == to_add.get_name()) {
            self.players_state.insert(to_add.get_name(), to_add);
        }
    }

    pub fn remove_player(&mut self, to_remove: String) {
        if self.players_state.contains_key(&to_remove) {
            self.players_state.remove(&to_remove);
        }
    }

    pub fn handle_command(&mut self, command: Command) -> CommandResult {
        let result: Result<CommandValue, String> = match command.command_type {
            CommandType::Connect => self.connect(command.parameters),
            CommandType::Look => self.look(command.username.unwrap_or_default(), command.parameters),
            CommandType::Move => self.cmd_move(command.username.unwrap_or_default(), command.parameters),
            CommandType::Chat => self.connect(command.parameters),
            CommandType::Take => self.connect(command.parameters),
            CommandType::Drop => self.connect(command.parameters),
            CommandType::Inventory => self.connect(command.parameters),
            CommandType::Talk => self.connect(command.parameters),
            CommandType::Attack => self.connect(command.parameters),
            CommandType::Status => self.connect(command.parameters),
            CommandType::Quest => self.connect(command.parameters),
            CommandType::Quests => self.connect(command.parameters),
            CommandType::Who => self.connect(command.parameters),
            CommandType::Group => self.connect(command.parameters),
            CommandType::Quit => self.connect(command.parameters),
        };
        match result {
            Ok(value) => CommandResult::Ok(value),
            Err(message) => CommandResult::Err(message)
        }
}

    pub fn connect(&mut self, parameters: Vec<String>) -> Result<CommandValue, String> {
        if parameters.len() != 1 {
            return Err("Error parameter for cmd CONNECT: missing arg\n".to_string())
        }
        if self.players_state.contains_key(&parameters[0]) {
            eprint!("{}", format!("{:?}", self.players_state));
            return Err("Error parameter for cmd CONNECT: name already used.\n".to_string())
        }
        // modif coord from self.world_config
        let spawn_coord: (f32, f32) = (1.0, 4.0);
        println!("world.locations {:?}", self.world_config.world.locations.keys());
        let spawn_name: String = self.world_config.world.locations.get("start").unwrap().name.clone();
        let player_name: String = parameters[0].clone();
        let to_add: Entity  = Entity::nouvelle(player_name, spawn_coord, true, 100, spawn_name);
        self.add_player(to_add);
        return Ok(CommandValue::Success)
    }
    
    pub fn look(&mut self, username: String, parameters: Vec<String>) -> Result<CommandValue, String> {
        if parameters.len() != 0 {
            return Err("Error parameter for cmd LOOK: expected 0 argument\n".to_string())
        }
        if username == "" {
            return Err("Error username unknown.\n".to_string());
        }
        let entity_player = self.players_state.get(&username).unwrap();
        if self.world_config.world.locations.values().any(|location| location.name == entity_player.get_location()) {
            let room_name = self.players_state.get(&username).unwrap().get_location();
            let id_room = self.world_config.world.locations
                .iter()
                .find(|(_, loc)| loc.name == room_name)
                .map(|(key, _)| key.clone())
                .ok_or("Room not found")?;

            // let location = self.world_config.world.locations.get(&room_name).ok_or("Location not found")?;
            let location = self.world_config.world.locations.values().find(|location| location.name == room_name).clone().unwrap();

            let lst_players = self.players_state.iter().filter(|(_, player)| player.get_location() == room_name).map(|(name, _)| name.clone()).collect();
            let mut lst_npcs: Vec<String> = Vec::new();
            for spawn_config in location.spawns.clone() {
                let npc: String = self.world_config.npcs.get(&spawn_config.npc_type).unwrap().name.clone();
                for _ in 1..spawn_config.count {
                    lst_npcs.push(npc.clone());
                }
            }

            let room = Room {
                id:id_room,
                name:room_name,
                description:location.description.clone(),
                exits:location.exits.clone(),
                players:lst_players,
                items:location.items.clone(),
                npcs:lst_npcs
            };
            return Ok(CommandValue::LookValue(room))
        }
        else {
            return Err("Error location not found".to_string());
        }
    }

    pub fn cmd_move (&mut self, username: String, parameters: Vec<String>) -> Result<CommandValue, String> {
        if parameters.len() != 1 {
            return Err("Invalid argument for command MOVE".to_string())
        }
        let direction = parameters[0].clone();
        if !vec!["north","south","east","west"].contains(&direction.as_str()) {
            Err("Error, direction unknown".to_string())
        }
        else {
            let actual_room =
                self.players_state.get(&username).unwrap().get_location();
            let actual_room_id =
                self.map_location_name_id.get(&actual_room).unwrap();

            let Some(next_room) = self.world_config.world.locations
            .get(actual_room_id)
            .and_then(|room| room.exits.get(direction.as_str()))
            .cloned()
            else {
                println!("actual room id {:?}", actual_room_id);
                println!("actual room {:?}", actual_room);
                println!("{:?}", self.world_config.world.locations.get(actual_room_id));
                return Err("Exit unknown".to_string())
            };
            let Some(next_room_id) = self.map_location_name_id.get(&next_room)
            else{
                return Err("Next room unknown".to_string())
            };
            self.players_state.get_mut(&username).unwrap().set_location(&next_room);
            let Some(o_next_room) =
            self.world_config.world.locations.get(next_room_id)
            else {
                return Err("Next room unknown".to_string())
            };
            let result = CommandValue::MoveValue(o_next_room.seed.clone());
            Ok(result)
        }
    }
}