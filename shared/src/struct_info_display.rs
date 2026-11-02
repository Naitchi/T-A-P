use serde::{Deserialize, Serialize};
use crate::tiles_enum::Tile;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfoDisplay {
    pub room: Vec<Vec<Vec<Tile>>>,
    pub players_coord: Vec<(f32, f32)>,
    pub pnj_coord: Vec<(f32, f32)>
}