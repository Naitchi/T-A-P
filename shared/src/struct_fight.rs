use crate::entity_state::EntityState;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Status {
    BLUEWIN,
    REDWIN,
    RUNNING,
    WAITING4START,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub enum Team {
    Red,
    #[default]
    Blue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FightEffect {
    pub target: String,
    pub name: String,
    pub stat: String,
    pub amount: i32,
    pub turns: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fight {
    pub id: Uuid,
    pub turn_nb: u32,
    pub player_turn: Option<String>,
    pub red: Vec<EntityState>,
    pub blue: Vec<EntityState>,
    pub status: Status,
    #[serde(default)]
    pub effects: Vec<FightEffect>,
}
