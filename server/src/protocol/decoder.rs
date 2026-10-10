use shared::protocol::{ProtocolError};
use std::result::Result;
use super::commands::{CommandType, Command};

pub fn decode(input: &str) -> Result<Command, ProtocolError> {
    let vec_line: Vec<&str>;

    vec_line = input.split_whitespace().collect();

    if vec_line.is_empty(){
        return Err(ProtocolError::InvalidCommand);
    }

    let command_type = match vec_line[0] {
        "CONNECT" => CommandType::Connect,
        "LOOK" => CommandType::Look,
        "MOVE" => CommandType::Move,
        "CHAT" => CommandType::Chat,
        "TAKE" => CommandType::Take,
        "DROP" => CommandType::Drop,
        "INVENTORY" => CommandType::Inventory,
        "TALK" => CommandType::Talk,
        "ATTACK" => CommandType::Attack,
        "STATUS" => CommandType::Status,
        "QUEST" => CommandType::Quest,
        "QUESTS" => CommandType::Quests,
        "WHO" => CommandType::Who,
        "GROUP" => CommandType::Group,
        "QUIT" => CommandType::Quit,
        _ => return Err(ProtocolError::InvalidCommand)
    };

    let mut parameters = Vec::new();

    for param in &vec_line[1..] {
        parameters.push(String::from(*param))
    }
    parameters[1] = "".to_string();
    let command = Command {
        command_type,
        parameters,
        username: None
    };
    Ok(command)
}