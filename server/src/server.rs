use crate::player;
use crate::commands;

use player::{Entity};
use commands::{Command, CommandResult, CommandType};

pub struct Server {
    players: Vec<String>,
}

impl Server {
    pub fn new() -> Server {
        Server {
            players: Vec::new(),
            rooms: Vec::new(),
        }
    }

    pub fn handle_command(&mut self, command: Command) -> CommandResult {
        let result = match command.command_type {
            CommandType::Connect => self.connect(command.parameters),
            CommandType::Look => self.look(command.parameters),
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
        self.players.push(parameters[0].clone());
        CommandResult::Ok("OK connect\n".to_string())
    }
    
    pub fn look(&mut self) -> CommandResult {
        CommandResult::Ok("Ok look\n".to_string())
    }
}
