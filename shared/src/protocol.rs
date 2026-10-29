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
    GameError(String),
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

#[derive(Debug, Serialize, Deserialize)]
pub struct AttackResult {
    pub attacker_hp: i32,
    pub target_hp: i32,
    pub damage: i32,
    pub status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StatusResult {
    pub hp: i32,
    pub max_hp: i32,
    pub status: String,
}

#[derive(Debug)]
pub enum ProtocolError {
    InvalidCommand,
    InvalidArguments,
    InvalidUtf8,
}
