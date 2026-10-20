use serde::Serialize;
use std::collections::HashMap;
use std::result::Result;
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


// #[derive(Debug, Serialize)]
// pub enum ConnectValue {
//     Success,
//     Fail(String)
// }

#[derive(Debug, Serialize)]
pub enum CommandValue {
    GameError(String),
    ConnectValue,
    // Error(String),
    LookValue(Room),
    MoveValue(Vec<String>), //seed map
    InventoryValue(Vec<(String, u32, u32)>),
    TalkValue((String, String)),
    TakeValue(String),
    DropValue(String),
    GroupCreateValue(String),
    GroupInvitValue(String),
    GroupJoinValue(String),
    GroupLeaveValue(String),
    QuitValue,
}

#[derive(Debug, Serialize)]
pub enum CommandResult {
    Ok(CommandValue),
    Err(String),
}

// Événement qui peut être envoyé par le server
#[derive(Debug, Serialize)]
pub enum ServerEvent {
    PlayerMoved {
        name: String,
        from: (i32, i32),
        to: (i32, i32),
    },

    PlayerMoveRoom {
        name: String,
        from_room: String,
        to_room: String
    },

    PlayerAttacked {
        attacker: String,
        target: String,
    },

    GroupInvit {
        group_name: String,
        from_name: String,
        to_name: String,
    },

    GroupLeave {
        group_name: String,
        player_name: String
    },

    GroupJoin {
        group_name: String,
        player_name: String
    }
}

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
