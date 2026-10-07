pub enum CommandResult {
    Ok(String),
    Err(String)
}

#[derive(Debug)]
pub enum CommandType {
    Connect,
    Look,
    Move,
    Chat,
    Take,
    Drop,
    Inventory,
    Talk,
    Attack,
    Status,
    Quest,
    Quests,
    Who,
    Group,
    Quit,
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
