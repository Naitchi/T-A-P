

#[derive(Debug)]
pub enum CommandType {
    CONNECT,
    LOOK,
    MOVE,
    CHAT,
    TAKE,
    DROP,
    INVENTORY,
    TALK,
    ATTACK,
    STATUS,
    QUEST,
    QUESTS,
    WHO,
    GROUP,
    QUIT,
}

pub struct Command {
    pub command_type: CommandType,
    pub parameters: Vec<String>
}

pub fn parse_command(line: &str) -> Result<Command, String> {

    let vec_line: Vec<&str>;

    vec_line = line.split_whitespace().collect();

    if vec_line.is_empty(){
        return Err(String::from("Empty command"));
    }

    let command_type = match vec_line[0] {
        "CONNECT" => CommandType::CONNECT,
        "LOOK" => CommandType::LOOK,
        "MOVE" => CommandType::MOVE,
        "CHAT" => CommandType::CHAT,
        "TAKE" => CommandType::TAKE,
        "DROP" => CommandType::DROP,
        "INVENTORY" => CommandType::INVENTORY,
        "TALK" => CommandType::TALK,
        "ATTACK" => CommandType::ATTACK,
        "STATUS" => CommandType::STATUS,
        "QUEST" => CommandType::QUEST,
        "QUESTS" => CommandType::QUESTS,
        "WHO" => CommandType::WHO,
        "GROUP" => CommandType::GROUP,
        "QUIT" => CommandType::QUIT,
        _ => return Err(String::from("Unknown command"))
    };

    let mut parameters = Vec::new();

    for param in &vec_line[1..] {
        parameters.push(String::from(*param))
    }

    let command = Command {
        command_type,
        parameters
    };
    Ok(command)
}

// fn parse_command(line: &str) -> Result<Command, String> {
//     let parts: Vec<&str> = line.split_whitespace().collect();

//     if parts.is_empty() {
//         return Err(String::from("Empty command"));
//     }

//     let command_type = match parts[0] {
//         "CONNECT" => CommandType::Connect,
//         "LOOK" => CommandType::Look,
//         "MOVE" => CommandType::Move,
//         _ => return Err(String::from("Unknown command")),
//     };

//     let parameters = parts[1..]
//         .iter()
//         .map(|param| String::from(*param))
//         .collect();

//     let command = Command {
//         command_type,
//         parameters,
//     };

//     Ok(command)
// }
// let command = parse_command(&line)?;
