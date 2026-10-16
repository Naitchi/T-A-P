use serde::Serialize;
use std::collections::HashMap;

// Messages envoyés par le client
pub enum ClientMessage {
    Connect(String),
    Look,
    Move { x: i32, y: i32 },
    Attack { target: String },
}

// Messages envoyés par le serveur
#[derive(Debug, Serialize)]
pub enum ServerMessage {
    Response(CommandResult),
    Event(ServerEvent),
    Err(String),
}

// Réponse du server liée a une commande client
// #[derive(Debug, Serialize)]
// pub enum ServerResponse {
//     Connected,
//     Look(Room),
//     Moved,
//     AttackResult(AttackResult),
//     Error(String),
// }

#[derive(Debug, Serialize)]
pub enum CommandValue {
    Success,
    LookValue(Room),
    MoveValue(Vec<String>), //seed map
    InventoryValue(Vec<(String, u32, u32)>),
    TalkValue(String, String),
    QuestValue(Vec<(String, String, String)>), //tableau de quest de la forme (quest_id, quest_description, pnj qui a donne la quete)
}

#[derive(Debug, Serialize)]
pub enum CommandResult {
    Ok(CommandValue),
    Err(String),
}

// Événement qui peut être envoyé par le server
#[derive(Debug, Serialize)]
pub enum ServerEvent {
    PlayerJoined {
        name: String,
    },

    PlayerMoved {
        name: String,
        from: (i32, i32),
        to: (i32, i32),
    },

    PlayerLeft {
        name: String,
    },

    PlayerAttacked {
        attacker: String,
        target: String,
    },
}

// Données utilisées par les messages
// #[derive(Debug, Clone, Serialize)]
// pub struct LookResponse {
//     pub room: Room,
//     pub players: Vec<String>,
//     pub items: Vec<String>,
//     pub npcs: Vec<String>,
// }

#[derive(Debug, Clone, Serialize)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub players: Vec<String>,
    pub items: Vec<String>,
    pub npcs: Vec<String>,
}

pub struct PlayerInfo {
    pub name: String,
    pub position: Position,
}

pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Serialize)]
pub struct AttackResult {
    pub success: bool,
    pub damage: u32,
}

#[derive(Debug)]
pub enum ProtocolError {
    InvalidCommand,
    InvalidArguments,
    InvalidUtf8,
}

impl CommandResult {
    pub fn create_serv_message(self) -> ServerMessage {
        match self {
            CommandResult::Ok(value) => ServerMessage::Response(CommandResult::Ok(value)),
            CommandResult::Err(error) => ServerMessage::Err(error),
        }
    }
}
