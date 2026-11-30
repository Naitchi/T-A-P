use crate::game::struct_world_config::ItemPos;
use std::collections::HashMap;
use uuid::Uuid;

pub struct Location {
    pub key: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub seed: Vec<String>,
    pub items: Vec<ItemPos>,
    pub npcs_id: Vec<Uuid>,
}
