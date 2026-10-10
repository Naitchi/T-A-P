use std::collections::HashMap;

use shared::protocol::Position;

use crate::protocol::commands::{Command, CommandType};
use super::player::Entity;
use super::world_config::{WorldConfig, LocationConfig};

pub struct WorldData {
    world_config: WorldConfig,
    players: Vec<Entity>,
    locations: HashMap<String, LocationConfig>
}

pub enum CommandResult {
    Ok(String),
    Err(String)
}

impl WorldData {
    pub fn new(world_config: WorldConfig) -> WorldData {
        let mut locations = world_config.world.locations.iter().clone().collect();
        WorldData {
            world_config,
            players: Vec::new(),
            locations
        }
    }

    pub fn add_player(&mut self, to_add: Entity) {
        if !self.players.iter().any(|player| player.get_name() == to_add.get_name()) {
            self.players.push(to_add);
        }
    }

    pub fn remove_player(&mut self, to_remove: String) {
        if let Some(index) = self.players.iter().position(|player| player.get_name() == to_remove) {
            self.players.remove(index);
        }
    }

    pub fn handle_command(&mut self, command: Command) -> CommandResult {
        let result = match command.command_type {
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
        result

    }

    pub fn connect(&mut self, parameters: Vec<String>) -> CommandResult {
        if parameters.len() != 1 {
            return CommandResult::Err("Error parameter for cmd CONNECT: missing arg\n".to_string());
        }
        if self.players.iter().any(|player| player.get_name() == parameters[0]) {
            return CommandResult::Err("Error parameter for cmd CONNECT: name already used.\n".to_string());
        }
        // modif coord from self.world_config
        let spawn_coord: (f32, f32) = (1.0, 4.0);
        println!("world.locations {:?}", self.world_config.world.locations.keys());
        let spawn_name: String = self.world_config.world.locations.get("start").unwrap().name.clone();
        let player_name: String = parameters[0].clone();
        let to_add: Entity  = Entity::nouvelle(player_name, spawn_coord, true, 100, spawn_name);
        self.add_player(to_add);
        CommandResult::Ok("OK connect\n".to_string())
    }
    
    pub fn look(&mut self, username: String, parameters: Vec<String>) -> CommandResult {
        if parameters.len() != 0 {
            return CommandResult::Err("Error parameter for cmd LOOK: expected 0 argument\n".to_string());
        }
        if username == "" {
            return CommandResult::Err("Error username unknown.\n".to_string());
        }
        if let Some(index) = self.players.iter().position(|player| player.get_name() == username) {
            let room_name = self.players.get(index).unwrap().get_location();
            let location = self.locations.get(&room_name).clone();
            let test: String = format!("{:?}, location")
        }

    }
}
