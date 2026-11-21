use serde::Deserialize;
use shared::protocol::ProtocolError;
use std::collections::HashMap;
use uuid::Uuid;

use super::struct_item::Item;

pub fn generate_uuid() -> String {
    Uuid::new_v4().to_string()
}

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
    #[serde(default = "generate_uuid")]
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub seed: Vec<String>,
    pub items: Vec<String>,
    pub spawns: Vec<SpawnConfig>,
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

#[derive(Debug, Deserialize, Clone)]
pub struct Quest {
    #[serde(default = "generate_uuid")]
    pub id: String,
    pub name: String,
    pub giver: Option<String>,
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

#[derive(Debug, Clone)]
pub struct Inventory {
    pub size: u32,
    pub items: Vec<String>, // item_id
}

impl Inventory {
    pub fn new(size: u32) -> Inventory {
        Inventory {
            size,
            items: Vec::new(),
        }
    }

    pub fn check_in(&self, item_id: String) -> bool {
        if self.items.contains(&item_id) {
            return true;
        }
        return false;
    }

    pub fn add_item(&mut self, item_id: String) {
        self.items.push(item_id);
    }

    // pub fn get_item(&self, item_id: String) -> Result<&Item, ProtocolError> {
    //     let item = self.items.iter().find(|i| i.id == item_id);
    //     if item.is_none() {
    //         return Err(ProtocolError::ItemNotInInventory);
    //     }
    //     Ok(item.unwrap())
    // }

    // pub fn get_mut_item(&mut self, item_id: String) -> Result<&mut Item, ProtocolError> {
    //     let item = self.items.iter_mut().find(|i| i.id == item_id);
    //     if item.is_none() {
    //         return Err(ProtocolError::ItemNotInInventory);
    //     }
    //     Ok(item.unwrap())
    // }

    pub fn remove_item(&mut self, item_id: String) -> Result<String, ProtocolError> {
        let item_idx = self
            .items
            .iter()
            .position(|i| *i == item_id) // Corrigé : on cherche généralement par i.id plutôt que i.name
            .ok_or(ProtocolError::ItemNotInInventory)?;
        let item_id = self.items.remove(item_idx);
        Ok(item_id)
    }
}
