#[derive(Debug, PartialEq, Clone, Eq, Hash)]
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
    InfoDisplay,
    TryMove,
    CheckCoord,
    Use,
    Open,
}

#[derive(Clone, Debug)]
pub struct Command {
    pub command_type: CommandType,
    pub parameters: Vec<String>,
    pub username: String,
}
