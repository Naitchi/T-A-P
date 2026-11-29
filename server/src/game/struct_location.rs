use std::collections::HashMap;
use uuid::Uuid;

pub struct Location {
    pub key: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub seed: Vec<String>,
    pub items: Vec<String>,
    pub npcs_id: Vec<Uuid>,
    pub dead_npcs_id: Vec<Uuid>,
}
