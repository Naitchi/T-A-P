use crate::struct_fight::Fight;
use serde::{Deserialize, Serialize};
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

#[derive(Debug, Serialize)]
pub enum CommandValue {
    ConnectValue,
    // Error(String),
    LookValue(Room),
    MoveValue(String), //room id
    // InventoryValue(Vec<(String, u32, u32)>),
    InventoryValue(InventoryView),
    TakeValue(String),
    DropValue(String),
    TalkValue(String, String),
    QuestValue(String, String),
    QuestsValue(Vec<(String, String, String)>), //tableau de quest de la forme (quest_id, quest_description, pnj qui a donne la quete)
    GroupCreateValue(String),
    GroupInviteValue(String),
    GroupJoinValue(String),
    GroupLeaveValue(String),
    ChatValue(String),
    WhoValue(usize),
    QuitValue,
    AttackValue(AttackResult),
    StatusValue(StatusResult),
    FightValue(Fight),
}

#[derive(Debug, Serialize)]
pub enum CommandResult {
    Ok(CommandValue),
    Err(String),
}

// Événement qui peut être envoyé par le server
#[derive(Debug, Serialize)]
pub struct PlayerMoveRoom {
    pub player_name: String,
    pub from_room: String,
    pub to_room: String,
}

#[derive(Debug, Serialize)]
pub struct PlayerInitFight {
    pub player_name: String,
    pub players_in_room: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct PlayerJoinFight {
    pub player_name: String,  // player who join the fight
    pub players: Vec<String>, // other player already in fight
}

#[derive(Debug, Serialize)]
pub struct ChatMessage {
    pub from: String,
    pub to: String,
    pub scope: String,
    pub message: String,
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
    pub player_name: String,
}

#[derive(Debug, Serialize)]
pub struct GroupJoin {
    pub group_name: String,
    pub player_name: String,
}

#[derive(Debug, Serialize)]
pub struct GroupUpdateLeader {
    pub group_name: String,
}

#[derive(Debug, Serialize)]
pub struct UpdateInventory {
    pub player_name: String,
    pub inventory_view: InventoryView,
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
    EventGroupNewLeader(GroupUpdateLeader),
    EventUpdateRoom(Room),
    EventUpdateInventory(UpdateInventory),
    EventChat(ChatMessage),
    EventInitFight(PlayerInitFight),
    EventJoinFight(PlayerJoinFight),
    EventUpdateQuests(QuestsView),
}

#[derive(Debug, Clone, Serialize)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub players: Vec<String>,
    pub items: Vec<ItemView>,
    pub npcs: Vec<String>,
    pub seed: Vec<String>,
}
// pub struct LocationView {
//     pub id: String,
//     pub name: String,
//     pub description: String,
//     pub exits: HashMap<String, String>,
//     pub seed: Vec<String>,
//     pub items: Vec<String>,
// }

pub trait ModStatView {
    fn get_mod(&self) -> &HashMap<String, i32>;
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct EquipementItemView {
    pub stat_mod: HashMap<String, i32>,
}

impl ModStatView for EquipementItemView {
    fn get_mod(&self) -> &HashMap<String, i32> {
        &self.stat_mod
    }
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct ConsumableItemView {
    pub stat_mod: HashMap<String, i32>,
}

impl ModStatView for ConsumableItemView {
    fn get_mod(&self) -> &HashMap<String, i32> {
        &self.stat_mod
    }
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct ItemView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost: i32,
    // "flatten" va fusionner les champs de la structure interne directement dans le JSON de ItemView
    #[serde(flatten)]
    pub details: serde_json::Value, // Consommable, equipement
}

#[derive(Debug, Serialize, Clone, Deserialize)]

pub struct QuestView {
    pub id: String,
    pub name: String,
    pub giver: String,
    pub description: String,
    pub needs: Vec<(String, u32)>,
    pub succes: Vec<(String, u32)>,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct QuestsView {
    pub player_name: String,
    pub quests: Vec<QuestView>,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub enum ItemTypeView {
    Equipement(EquipementItemView),
    Consumable(ConsumableItemView),
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct InventoryView {
    pub size: u32,
    pub items: Vec<ItemView>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct EntityView {
    pub name: String,
    pub coord: (f32, f32),
    pub hp: i32,
    pub hp_max: i32,
    pub location: String,
    pub inventory: InventoryView,
    pub is_fighting: bool,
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
    pub attacker_hp: i32,
    pub target_hp: i32,
    pub damage: i32,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct StatusResult {
    pub hp: i32,
    pub max_hp: i32,
    pub status: String,
}

#[derive(Debug)]
pub enum ProtocolError {
    // Err response needed from the protocol
    NameInUse,
    NoExit,
    NotInGroup,
    AlreadyInGroup,
    ItemNotFound,
    ItemNotInInventory,
    NpcNotFound,
    NpcNotHostile,
    NoQuestAvailable,
    ConnectionFailed,
    SendFailed,
    // Custom err response for the protocol
    AlreadyConnected,
    NotConnected,
    InvalidCommand,
    InvalidArguments,
    InvalidUtf8,
    NotInvited,
    PlayerNotFound,
    GroupNotFound,
    NotInFight,
    TargetNotInFight,
    AlreadyInFight,
    NpcAlreadyInFight,
    NotYourTurn,
    FightAlreadyStarted,
    FightNotStarted,
    NpcNotOpponent,
    InternalError(String),
}

impl ProtocolError {
    // Internal error we print the error in the logs, clients get ERR 902
    pub fn internal(detail: &str) -> ProtocolError {
        ProtocolError::InternalError(detail.to_string())
    }

    pub fn to_response(&self) -> &'static str {
        match self {
            ProtocolError::NameInUse => "ERR 201 NAME_IN_USE",
            ProtocolError::NoExit => "ERR 301 NO_EXIT",
            ProtocolError::NotInGroup => "ERR 401 NOT_IN_GROUP",
            ProtocolError::AlreadyInGroup => "ERR 402 ALREADY_IN_GROUP",
            ProtocolError::ItemNotFound => "ERR 404 ITEM_NOT_FOUND",
            ProtocolError::ItemNotInInventory => {
                "ERR 404 ITEM_NOT_IN_INVENTORY"
            }
            ProtocolError::NpcNotFound => "ERR 404 NPC_NOT_FOUND",
            ProtocolError::NpcNotHostile => "ERR 405 NPC_NOT_HOSTILE",
            ProtocolError::NoQuestAvailable => "ERR 406 NO_QUEST_AVAILABLE",
            ProtocolError::ConnectionFailed => "ERR 900 CONNECTION_FAILED",
            ProtocolError::SendFailed => "ERR 901 SEND_FAILED",
            ProtocolError::AlreadyConnected => "ERR 202 ALREADY_CONNECTED",
            ProtocolError::NotConnected => "ERR 203 NOT_CONNECTED",
            ProtocolError::InvalidCommand => "ERR 400 INVALID_COMMAND",
            ProtocolError::InvalidArguments => "ERR 400 INVALID_ARGUMENTS",
            ProtocolError::InvalidUtf8 => "ERR 400 INVALID_UTF8",
            ProtocolError::NotInvited => "ERR 403 NOT_INVITED",
            ProtocolError::PlayerNotFound => "ERR 404 PLAYER_NOT_FOUND",
            ProtocolError::GroupNotFound => "ERR 404 GROUP_NOT_FOUND",
            ProtocolError::NotInFight => "ERR 407 NOT_IN_FIGHT",
            ProtocolError::TargetNotInFight => "ERR 407 TARGET_NOT_IN_FIGHT",
            ProtocolError::AlreadyInFight => "ERR 408 ALREADY_IN_FIGHT",
            ProtocolError::NpcAlreadyInFight => "ERR 408 NPC_ALREADY_IN_FIGHT",
            ProtocolError::NotYourTurn => "ERR 409 NOT_YOUR_TURN",
            ProtocolError::FightAlreadyStarted => {
                "ERR 410 FIGHT_ALREADY_STARTED"
            }
            ProtocolError::FightNotStarted => "ERR 411 FIGHT_NOT_STARTED",
            ProtocolError::NpcNotOpponent => "ERR 412 NPC_NOT_OPPONENT",
            ProtocolError::InternalError(_) => "ERR 902 INTERNAL_ERROR",
        }
    }

    pub fn from_response(line: &str) -> Option<ProtocolError> {
        match line {
            "ERR 201 NAME_IN_USE" => Some(ProtocolError::NameInUse),
            "ERR 301 NO_EXIT" => Some(ProtocolError::NoExit),
            "ERR 401 NOT_IN_GROUP" => Some(ProtocolError::NotInGroup),
            "ERR 402 ALREADY_IN_GROUP" => Some(ProtocolError::AlreadyInGroup),
            "ERR 404 ITEM_NOT_FOUND" => Some(ProtocolError::ItemNotFound),
            "ERR 404 ITEM_NOT_IN_INVENTORY" => {
                Some(ProtocolError::ItemNotInInventory)
            }
            "ERR 404 NPC_NOT_FOUND" => Some(ProtocolError::NpcNotFound),
            "ERR 405 NPC_NOT_HOSTILE" => Some(ProtocolError::NpcNotHostile),
            "ERR 406 NO_QUEST_AVAILABLE" => {
                Some(ProtocolError::NoQuestAvailable)
            }
            "ERR 900 CONNECTION_FAILED" => {
                Some(ProtocolError::ConnectionFailed)
            }
            "ERR 901 SEND_FAILED" => Some(ProtocolError::SendFailed),
            "ERR 202 ALREADY_CONNECTED" => {
                Some(ProtocolError::AlreadyConnected)
            }
            "ERR 203 NOT_CONNECTED" => Some(ProtocolError::NotConnected),
            "ERR 400 INVALID_COMMAND" => Some(ProtocolError::InvalidCommand),
            "ERR 400 INVALID_ARGUMENTS" => {
                Some(ProtocolError::InvalidArguments)
            }
            "ERR 400 INVALID_UTF8" => Some(ProtocolError::InvalidUtf8),
            "ERR 403 NOT_INVITED" => Some(ProtocolError::NotInvited),
            "ERR 404 PLAYER_NOT_FOUND" => Some(ProtocolError::PlayerNotFound),
            "ERR 404 GROUP_NOT_FOUND" => Some(ProtocolError::GroupNotFound),
            "ERR 407 NOT_IN_FIGHT" => Some(ProtocolError::NotInFight),
            "ERR 407 TARGET_NOT_IN_FIGHT" => {
                Some(ProtocolError::TargetNotInFight)
            }
            "ERR 408 ALREADY_IN_FIGHT" => Some(ProtocolError::AlreadyInFight),
            "ERR 408 NPC_ALREADY_IN_FIGHT" => {
                Some(ProtocolError::NpcAlreadyInFight)
            }
            "ERR 409 NOT_YOUR_TURN" => Some(ProtocolError::NotYourTurn),
            "ERR 410 FIGHT_ALREADY_STARTED" => {
                Some(ProtocolError::FightAlreadyStarted)
            }
            "ERR 411 FIGHT_NOT_STARTED" => {
                Some(ProtocolError::FightNotStarted)
            }
            "ERR 412 NPC_NOT_OPPONENT" => Some(ProtocolError::NpcNotOpponent),
            "ERR 902 INTERNAL_ERROR" => {
                Some(ProtocolError::InternalError(String::new()))
            }
            _ => None,
        }
    }

    pub fn to_message(&self) -> &'static str {
        match self {
            ProtocolError::NameInUse => "Name already taken, please retry.",
            ProtocolError::NoExit => "You can't go that way.",
            ProtocolError::NotInGroup => "You are not in a group.",
            ProtocolError::AlreadyInGroup => "Already in a group.",
            ProtocolError::ItemNotFound => "This item is not here.",
            ProtocolError::ItemNotInInventory => "You don't have this item.",
            ProtocolError::NpcNotFound => "This NPC is not here.",
            ProtocolError::NpcNotHostile => "You can't attack this NPC.",
            ProtocolError::NoQuestAvailable => {
                "This NPC has no quest for you."
            }
            ProtocolError::ConnectionFailed => {
                "Connection to the server failed."
            }
            ProtocolError::SendFailed => {
                "The server could not send its response."
            }
            ProtocolError::AlreadyConnected => "You are already connected.",
            ProtocolError::NotConnected => "You must connect first.",
            ProtocolError::InvalidCommand => "Unknown command.",
            ProtocolError::InvalidArguments => {
                "Invalid arguments for this command."
            }
            ProtocolError::InvalidUtf8 => "This message is not valid UTF-8.",
            ProtocolError::NotInvited => "You are not invited to this group.",
            ProtocolError::PlayerNotFound => "This player is not here.",
            ProtocolError::GroupNotFound => "This group does not exist.",
            ProtocolError::NotInFight => "You are not in a fight.",
            ProtocolError::TargetNotInFight => {
                "This player is not in a fight."
            }
            ProtocolError::AlreadyInFight => "You are already in a fight.",
            ProtocolError::NpcAlreadyInFight => {
                "This NPC is already fighting. Use ATTACK JOIN <player>."
            }
            ProtocolError::NotYourTurn => "It is not your turn.",
            ProtocolError::FightAlreadyStarted => {
                "The fight has already started."
            }
            ProtocolError::FightNotStarted => "The fight has not started yet.",
            ProtocolError::NpcNotOpponent => "This NPC is not in your fight.",
            ProtocolError::InternalError(_) => "Internal server error.",
        }
    }
}
