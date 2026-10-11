
// use shared::protocol::Position;

use serde::Serialize;
use shared::protocol::{Room, ServerMessage, CommandResult, CommandValue};

use crate::game::world_state::WorldState;
use crate::protocol::commands::{Command, CommandType};
use super::player::Entity;
use super::world_config::{WorldConfig};
use std::result::Result;

pub struct WorldData {
    pub world_config: WorldConfig,
    pub world_state: WorldState,
}



impl WorldData {
    pub fn new(world_config: WorldConfig) -> WorldData {
        let world_state = WorldState::new(&world_config);

        WorldData {
            world_config,
            world_state,
        }
    }

    pub fn add_player(&mut self, to_add: Entity) {
        if !self.world_state.players.keys().any(|player| *player == to_add.get_name()) {
            self.world_state.players.insert(to_add.get_name(), to_add);
        }
    }

    pub fn remove_player(&mut self, to_remove: String) {
        if self.world_state.players.contains_key(&to_remove) {
            self.world_state.players.remove(&to_remove);
        }
    }

    pub fn handle_command(&mut self, command: Command) -> CommandResult {
        let result: Result<CommandValue, String> = match command.command_type {
            CommandType::Connect => self.connect(command.parameters),
            CommandType::Look => self.look(command.username.unwrap_or_default(), command.parameters),
            CommandType::Move => self.connect(command.parameters),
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
        if self.world_state.players.contains_key(&parameters[0]) {
            eprint!("{}", format!("{:?}", self.world_state.players));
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
        let entity_player = self.world_state.players.get(&username).unwrap();
        if self.world_state.locations.contains_key(&entity_player.get_location()) {
            let room = self.world_state.locations.get(&entity_player.get_location()).unwrap();
            return Ok(CommandValue::LookValue(room.clone()))
        }
        else {
            return Err("Error location not found".to_string());
        }
    }
}



