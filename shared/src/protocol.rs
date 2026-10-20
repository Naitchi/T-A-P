use serde::Serialize;
use std::collections::HashMap;
// Messages envoyés par le client
pub enum ClientMessage {
    Connect(String),
    Look,
    Move { x: i32, y: i32 },
    Attack { target: String },
<<<<<<< HEAD
=======
    GroupInvitAnswer(EventResponse),
>>>>>>> origin/main
}

// Messages envoyés par le serveur
#[derive(Debug, Serialize)]
pub enum ServerMessage {
    Response(CommandResult),
    Event(ServerEvent),
    Err(String),
}

#[derive(Debug, Serialize)]
pub enum CommandValue {
    GameError(String),
    ConnectValue,
    // Error(String),
    LookValue(Room),
    MoveValue(Vec<String>), //seed map
    InventoryValue(Vec<(String, u32, u32)>),
<<<<<<< HEAD
    TalkValue((String, String)),
    TakeValue(String),
    DropValue(String),
=======
    TalkValue(String, String),
    QuestValue(Vec<(String, String, String)>), //tableau de quest de la forme (quest_id, quest_description, pnj qui a donne la quete)
>>>>>>> origin/main
    GroupCreateValue(String),
    GroupInviteValue(String),
    GroupJoinValue(String),
    GroupLeaveValue(String),
<<<<<<< HEAD
    QuitValue,
=======
>>>>>>> origin/main
}

#[derive(Debug, Serialize)]
pub enum CommandResult {
    Ok(CommandValue),
    Err(String),
}

<<<<<<< HEAD
=======
#[derive(Serialize)]
pub enum EventResponse {
    GroupInvit {
        group_name: String,
        from_name: String,
        to_name: String,
        accepted: bool,
    },
}
>>>>>>> origin/main
// Événement qui peut être envoyé par le server
#[derive(Debug, Serialize)]
pub struct PlayerMoveRoom {
    pub name: String,
    pub from_room: String,
    pub to_room: String
}

#[derive(Debug, Serialize)]
pub struct GroupInvite {
    pub group_name: String,
    pub from_name: String,
    pub to_name: String,
}

#[derive(Debug, Serialize)]
pub struct GroupLeave {
    pub group_name: String,
    pub player_name: String
}

#[derive(Debug, Serialize)]
pub struct GroupJoin {
    pub group_name: String,
    pub player_name: String
}

#[derive(Debug, Serialize)]
pub enum ServerEvent {
    PlayerMoved {
        name: String,
        from: (i32, i32),
        to: (i32, i32),
    },


    PlayerAttacked {
        attacker: String,
        target: String,
    },

    EventMoveRoom(PlayerMoveRoom),
    EventGroupInvite(GroupInvite),
    EventGroupLeave(GroupLeave),
    EventGroupJoin(GroupJoin),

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
