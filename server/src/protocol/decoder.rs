use super::struct_commands::{Command, CommandType};
use shared::protocol::ProtocolError;
use std::result::Result;

pub fn decode(input: &str) -> Result<Command, ProtocolError> {
    let vec_line: Vec<&str> = input.split_whitespace().collect();

    if vec_line.is_empty() {
        return Err(ProtocolError::InvalidCommand);
    }

    let command_type = match vec_line[0].to_uppercase().as_str() {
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
        "INFO_DISPLAY" => CommandType::InfoDisplay,
        "TRY_MOVE" => CommandType::TryMove,
        "CHECK_COORD" => CommandType::CheckCoord,
        "USE" => CommandType::Use,
        _ => return Err(ProtocolError::InvalidCommand),
    };

    // TODO centraliser toutes les verifications nb argument ici
    let mut parameters = Vec::new();
    if command_type == CommandType::Chat {
        if vec_line.len() < 3 {
            return Err(ProtocolError::InvalidArguments);
        }
        parameters.push(String::from(vec_line[1]));
        let message = vec_line[2..].join(" ");
        parameters.push(message);
    } else {
        for param in &vec_line[1..] {
            parameters.push(String::from(*param))
        }
    }
    let command = Command {
        command_type,
        parameters,
        username: "".to_string(),
    };
    Ok(command)
}
