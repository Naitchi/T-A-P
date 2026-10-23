use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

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

#[derive(Debug, Deserialize, Serialize)]
pub struct Item {
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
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
pub struct Npc {
    pub name: String,
    pub description: String,

    #[serde(default)]
    pub dialogue: Vec<String>,

    pub stats: NpcStats,
    pub enemy: bool,

    #[serde(default)]
    pub quest: String,
}

#[derive(Debug, Deserialize)]
pub struct Quest {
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
    pub items: HashMap<String, Item>,
    pub npcs: HashMap<String, Npc>,
    pub quests: HashMap<String, Quest>,
}
