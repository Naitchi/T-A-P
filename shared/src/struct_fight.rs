use std::collections::HashMap;

use crate::{entity_state::EntityState, protocol::ItemView};
use serde::{Deserialize, Serialize};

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
pub struct Fight {
    pub id: String,
    pub turn_nb: u32,
    pub player_turn: Option<String>,
    pub red: Vec<EntityState>,
    pub blue: Vec<EntityState>,
    pub status: Status,
}
