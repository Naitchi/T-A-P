use serde::Deserialize;
use std::collections::HashMap;
use std::result::Result;

#[derive(Debug, Deserialize)]
pub struct WorldDefinition {
    pub locations: HashMap<String, LocationConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SpawnConfig {
    pub npc_type: String,
    pub count: usize,
}

#[derive(Debug, Deserialize)]
pub struct LocationConfig {
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub seed: Vec<String>,
    pub items: Vec<String>,
    pub spawns: Vec<SpawnConfig>,
}

#[derive(Debug, Deserialize)]
pub struct ItemDefinition {
    pub name: String,
    pub description: String,
    pub obtainable: bool,
    pub cost: u32,
}

#[derive(Debug, Deserialize)]
pub struct NpcStats {
    pub hp: i32,
}

#[derive(Debug, Deserialize)]
pub struct NpcDefinition {
    pub name: String,
    description: String,
    pub dialogue: Vec<String>,
    pub stats: NpcStats,
}
#[derive(Debug, Deserialize)]
pub struct WorldConfig {
    pub world: WorldDefinition,
    pub items: HashMap<String, ItemDefinition>,
    pub npcs: HashMap<String, NpcDefinition>,
}
