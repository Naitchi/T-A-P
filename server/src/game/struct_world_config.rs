use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct WorldDefinition {
    pub locations: HashMap<String, LocationConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SpawnConfig {
    pub npc_type: String,
    pub count: usize,
    pub coord: (usize, usize),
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
    pub cost: u32,
    pub consum: bool,

    #[serde(default)]
    pub stats: HashMap<String, u32>,
}

#[derive(Debug, Deserialize)]
pub struct NpcStats {
    pub hp: i32,

    #[serde(default)]
    pub inventory: Vec<(String, u32)>,
}

#[derive(Debug, Deserialize)]
pub struct NpcDefinition {
    pub name: String,
    pub asset: String,
    pub description: String,

    #[serde(default)]
    pub dialogue: Vec<String>,

    pub stats: NpcStats,
    pub enemy: bool,

    #[serde(default)]
    pub quest: String,
}

#[derive(Debug, Deserialize)]
pub struct QuestDefinition {
    pub name: String,
    pub description: String,

    #[serde(default)]
    pub needs: Vec<(String, u32)>,

    #[serde(default)]
    pub success: Vec<(String, u32)>,
}

#[derive(Debug, Deserialize)]
pub struct WorldConfig {
    pub world: WorldDefinition,
    pub items: HashMap<String, ItemDefinition>,
    pub npcs: HashMap<String, NpcDefinition>,
    pub quests: HashMap<String, QuestDefinition>,
}
