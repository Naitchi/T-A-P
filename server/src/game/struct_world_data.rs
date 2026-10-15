// use shared::protocol::Position;

use shared::protocol::{CommandResult, CommandValue};

use super::struct_player::Entity;
use super::struct_world_config::WorldConfig;
use crate::protocol::struct_commands::{Command, CommandType};
use std::collections::HashMap;
use std::result::Result;

pub struct WorldData {
    pub world_config: WorldConfig,
    pub players_state: HashMap<String, Entity>,
    pub map_location_name_id: HashMap<String, String>,
    pub lst_group: HashMap<String, Vec<String>>
}

impl WorldData {
    pub fn new(world_config: WorldConfig) -> WorldData {
        let players_state = HashMap::new();
        let mut map_location_name_id = HashMap::new();
        for (k, v) in world_config.world.locations.iter() {
            map_location_name_id.insert(k.clone(), v.name.clone());
        }
        let lst_group = HashMap::new();
        WorldData {
            world_config,
            players_state,
            map_location_name_id,
            lst_group
        }
    }

    pub fn add_player(&mut self, to_add: Entity) {
        if !self
            .players_state
            .keys()
            .any(|player| *player == to_add.get_name())
        {
            self.players_state.insert(to_add.get_name(), to_add);
        }
    }

    pub fn remove_player(&mut self, to_remove: String) {
        if self.players_state.contains_key(&to_remove) {
            self.players_state.remove(&to_remove);
        }
    }

    pub fn get_player(self, name: &str) -> Result<&Entity, String> {
        if self.players_state.keys().any(|player| player == name) {
            return Ok(&self.players_state.get(name).unwrap());
        }
        if let Some(player) = self.players_state.get(name) {
            match player {
                Ok => 
            }
        }
        return Err("Player unknown.".to_string())
    }

    pub fn handle_command(&mut self, command: &mut Command) -> CommandResult {
        // let name = command.username.unwrap().clone();
        let result: Result<CommandValue, String> = match command.command_type {
            CommandType::Connect => self.cmd_connect(command),
            CommandType::Look => self.cmd_look(command),
            CommandType::Move => self.cmd_move(command),
            CommandType::Chat => self.cmd_connect(command),
            CommandType::Take => self.cmd_take(command),
            CommandType::Drop => self.cmd_drop(command),
            CommandType::Inventory => self.cmd_inventory(command),
            CommandType::Talk => self.cmd_connect(command),
            CommandType::Attack => self.cmd_connect(command),
            CommandType::Status => self.cmd_connect(command),
            CommandType::Quest => self.cmd_connect(command),
            CommandType::Quests => self.cmd_connect(command),
            CommandType::Who => self.cmd_connect(command),
            CommandType::Group => self.cmd_group(command),
            CommandType::Quit => self.cmd_quit(command),
        };
        match result {
            Ok(value) => CommandResult::Ok(value),
            Err(message) => CommandResult::Err(message),
        }
    }
}
