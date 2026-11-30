use super::struct_commands::{Command, CommandType};
use shared::protocol::ProtocolError;
use std::result::Result;

pub fn decode(input: &str) -> Result<Command, ProtocolError> {
    let vec_line: Vec<&str> = input.split_whitespace().collect();

    if vec_line.is_empty() {
        return Err(ProtocolError::InvalidCommand);
    }

    let command_type = match vec_line[0].to_uppercase().as_str() {
        "CONNECT" => CommandType::Connect, // connect <name>
        "LOOK" => CommandType::Look, // look
        "MOVE" => CommandType::Move, // move <north|south|east|west>
        "CHAT" => CommandType::Chat, // chat <scope> <msg>
        "TAKE" => CommandType::Take, // take <item_id>
        "DROP" => CommandType::Drop, // drop <item_id>
        "INVENTORY" => CommandType::Inventory, // inventory
        "TALK" => CommandType::Talk, // talk <npc_id>
        "ATTACK" => CommandType::Attack, // attack <npc_id>
        "STATUS" => CommandType::Status, // status
        "QUEST" => CommandType::Quest, // wip
        "QUESTS" => CommandType::Quests, // wip
        "WHO" => CommandType::Who, // who
        "GROUP" => CommandType::Group, // group [create|leave] || group [join|invite] [group_name|player_id]
        "QUIT" => CommandType::Quit, // quit
        "INFO_DISPLAY" => CommandType::InfoDisplay, // info_display
        "TRY_MOVE" => CommandType::TryMove, // try_move [N|S|E|W]
        "CHECK_COORD" => CommandType::CheckCoord, // not used
        "USE" => CommandType::Use, // use [consum|equip] [target_id]
        _ => return Err(ProtocolError::InvalidCommand),
    };


    let mut parameters = Vec::new();
    // TODO centraliser toutes les verifications nb argument ici 
    // WIP command.check_param() -> Result<(), ProtocolError>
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
