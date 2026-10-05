pub enum CommandResult {
    Ok(String),
    Err(String)
}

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

impl Command {
    pub fn connect(self) -> CommandResult{
        CommandResult::Ok("Ok connect\n".to_string())
    }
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

// pub fn cmd_connect(command: Command) -> String {
    
// }
