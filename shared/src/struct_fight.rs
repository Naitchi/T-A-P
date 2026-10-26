use serde::{Deserialize, Serialize};
use crate::entity_state::{EntityState};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Status {
    BLUEWIN,
    REDWIN,
    RUNNING,
    WAITING4START,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Team {
    Red,
    Blue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fight {
    pub id: String,
    pub turn_nb: u32,
    pub player_turn: Option<String>,
    pub red: Vec<EntityState>,
    pub blue: Vec<EntityState>,
    pub status: Status,
}
