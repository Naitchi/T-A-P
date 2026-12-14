use serde::Deserialize;
use shared::{protocol::ProtocolError, tiles_enum::Tile};
use std::collections::HashMap;
use uuid::Uuid;

use super::struct_item::Item;

pub fn generate_uuid() -> Uuid {
    Uuid::new_v4()
}

#[derive(Debug, Deserialize)]
pub struct WorldDefinition {
    pub locations: HashMap<String, LocationConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SpawnConfig {
    pub npc_type: String,
    pub x: f32,
    pub y: f32,

    #[serde(default)]
    pub flip: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ItemPos {
    pub id: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Deserialize)]
pub struct LocationConfig {
    #[serde(skip)]
    pub key: String,
    #[serde(default = "generate_uuid")]
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub seed: Vec<String>,
    pub items: Vec<ItemPos>,
    pub spawns: Vec<SpawnConfig>,

    #[serde(default)]
    pub map: Vec<Vec<Vec<Tile>>>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct NpcStats {
    pub hp: i32,
    pub hp_max: i32,
    pub speed: i32,
    pub attack: i32,
    pub defense: i32,

    // #[serde(default)]
    // pub speed: Option<i32>,

    #[serde(default)]
    pub inventory: Vec<(String, u32)>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Npc {
    #[serde(default = "generate_uuid")]
    pub id: Uuid,
    pub name: String,

    #[serde(default)]
    pub description: String,

    #[serde(default)]
    pub dialogue: Vec<String>,

    pub stats: NpcStats,
    pub enemy: bool,

    #[serde(default)]
    pub quest: String,
}

#[derive(Debug, Deserialize, Clone)]
pub enum QuestType {
    Kill(KillQuest),
    Harvest(HarvestQuest),
}

#[derive(Debug, Deserialize, Clone)]
pub struct QuestRequirements {
    pub name: String,
    pub qtt: usize,
}

#[derive(Debug, Deserialize, Clone)]
pub struct KillQuest {
    pub kill: Vec<QuestRequirements>,
}

impl KillQuest {
    pub fn complete(
        &self,
        players_kills: Vec<String>,
    ) -> (bool, String, Option<Vec<QuestRequirements>>) {
        for requirement in &self.kill {
            let kills_count = players_kills
                .iter()
                .filter(|kill| *kill == &requirement.name)
                .count();

            if kills_count < requirement.qtt {
                
                let txt: String = if requirement.qtt == 1 {
                    format!("You have to slain {}", requirement.name)
                } else {
                    format!(
                        "You need to kill {} more {}",
                        requirement.qtt - kills_count,
                        requirement.name
                    )
                };
                return (false, txt, None);
            }
        }
        (true, "Quest completed!".to_string(), None)
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct HarvestQuest {
    pub harvest: Vec<QuestRequirements>,
}

impl HarvestQuest {
    pub fn complete(
        &self,
        player_inventory: Vec<String>,
    ) -> (bool, String, Option<Vec<QuestRequirements>>) {
        for requirement in &self.harvest {
            let items_count = player_inventory
                .iter()
                .filter(|harvest| *harvest == &requirement.name)
                .count();
            if items_count < requirement.qtt {
                
                let txt: String = if requirement.qtt == 1 {
                    format!("You have to find one {}", requirement.name)
                } else {
                    format!(
                        "You need to find {} more {}",
                        requirement.qtt - items_count,
                        requirement.name
                    )
                };
                return (false, txt, None);
            }
        }
        (
            true,
            "Quest completed!".to_string(),
            Some(self.harvest.clone()),
        )
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct QuestSucess {
    pub rewards: Vec<Reward>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Reward {
    pub name: String,
    pub qtt: usize,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Quest {
    #[serde(default = "generate_uuid")]
    pub id: Uuid,
    pub name: String,
    pub giver: Option<String>,
    pub description: String,
    pub quest_type: QuestType,
    pub sucess: QuestSucess,
}

impl Quest {
    pub fn complete(&self) {}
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
    pub items: Vec<Uuid>, // item_id
}

impl Inventory {
    pub fn new(size: u32) -> Inventory {
        Inventory {
            size,
            items: Vec::new(),
        }
    }

    pub fn check_in(&self, item_id: Uuid) -> bool {
        if self.items.contains(&item_id) {
            return true;
        }
        false
    }

    pub fn add_item(&mut self, item_id: Uuid) {
        self.items.push(item_id);
    }

    pub fn remove_item(&mut self, item_id: Uuid) -> Result<Uuid, ProtocolError> {
        let item_idx = self
            .items
            .iter()
            .position(|i| *i == item_id)
            .ok_or(ProtocolError::ItemNotInInventory)?;
        let item_id = self.items.remove(item_idx);
        Ok(item_id)
    }
}
