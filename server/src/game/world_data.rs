use crate::game;
use crate::protocol;

use player::{Entity};
use commands::{Command, CommandResult, CommandType};

pub struct WorldData {
    players: Vec<String>,
}

pub enum CommandResult {
    Ok(String),
    Err(String)
}

impl WorldData {
    pub fn new() -> WorldData {
        WorldData {
            players: Vec::new(),
        }
    }

    pub fn handle_command(&mut self, command: Command) -> CommandResult {
        let result = match command.command_type {
            CommandType::Connect => self.connect(command.parameters),
            CommandType::Look => self.connect(command.parameters),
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
            return CommandResult::Err("Error parameter for cmd CONNECT: invalid argument number\n".to_string());
        }
        if self.players.contains(&parameters[0]) {
            return CommandResult::Err("Error parameter for cmd CONNECT: name already used.\n".to_string());
        }
        self.players.push(parameters[0].clone());
        CommandResult::Ok("OK connect\n".to_string())
    }
    
    // pub fn look(&mut self, parameters: Vec<String>) -> CommandResult {
    //     CommandResult::Ok("Ok look\n".to_string())
    // }
}
