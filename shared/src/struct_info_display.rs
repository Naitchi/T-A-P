use serde::{Deserialize, Serialize};
use crate::{entity_state::EntityState, tiles_enum::Tile};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfoDisplay {
    pub room: Vec<Vec<Vec<Tile>>>,
    pub players: Vec<EntityState>,
    pub pnj: Vec<EntityState>
}