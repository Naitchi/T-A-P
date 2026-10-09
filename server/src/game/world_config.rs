use std::collections::HashMap;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct WorldDefinition {
    pub locations: HashMap<String, LocationConfig>
}

#[derive(Debug, Deserialize)]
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
    name: String,
    description: String,
    obtainable: bool,
}


#[derive(Debug, Deserialize)]
pub struct NpcStats {
    pub hp: i32,
}

#[derive(Debug, Deserialize)]
pub struct NpcDefinition {
    name: String,
    description: String,
    dialogue: Vec<String>,
    stats: NpcStats,
}
#[derive(Debug, Deserialize)]
pub struct WorldConfig {
    pub world: WorldDefinition,
    pub items: HashMap<String, ItemDefinition>,
    pub npcs: HashMap<String, NpcDefinition>,
}
// impl WorldConfig {
//     pub fn new(spawn_coord: (f32, f32), spawn_location: String, starting_hp: i32) -> Self {
//         Self {
//             spawn_coord,
//             spawn_location,
//             starting_hp,
//         }
//     }
// }