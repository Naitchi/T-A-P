

#[derive(Debug, PartialEq)]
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
    pub parameters: Vec<String>,
    pub username: Option<String>
}


