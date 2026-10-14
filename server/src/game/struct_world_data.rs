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
}

impl WorldData {
    pub fn new(world_config: WorldConfig) -> WorldData {
        let players_state = HashMap::new();
        let mut map_location_name_id = HashMap::new();
        for (k, v) in world_config.world.locations.iter() {
            map_location_name_id.insert(k.clone(), v.name.clone());
        }

        WorldData {
            world_config,
            players_state,
            map_location_name_id,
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

    pub fn handle_command(&mut self, command: Command) -> CommandResult {
        let name = command.username.unwrap().clone();
        let result: Result<CommandValue, String> = match command.command_type {
            CommandType::Connect => self.connect(command.parameters),
            CommandType::Look => self.look(name, command.parameters),
            CommandType::Move => self.cmd_move(name, command.parameters),
            CommandType::Chat => self.connect(command.parameters),
            CommandType::Take => self.take(name, command.parameters),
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
            Err(message) => CommandResult::Err(message),
        }
    }
}
