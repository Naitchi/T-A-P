use crate::game::struct_world_data::WorldData;
use serde::{Deserialize, Serialize};
use shared::protocol::ProtocolError;
use uuid::Uuid;

use super::struct_world_config::generate_uuid;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Item {
    #[serde(default = "generate_uuid")]
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub cost: i32,
    pub item_type: ItemType,
    #[serde(default)]
    pub pos: (f32, f32),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ItemType {
    Equipement(EquipementItem),
    Consumable(ConsumableItem),
    Currency(CurrencyItem),
    Special(QuestItem),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BodyPart {
    Weapon,
    Head,
    Chest,
    Legs,
    Arms,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct QuestItem {
    pub quest_id: Vec<String>, // quests key
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EquipementItem {
    pub equiped: bool,
    pub body_part: BodyPart,
    pub stat_mod: HashMap<String, i32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CurrencyItem {
    pub amont: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ItemEffect {
    pub name: String,
    pub stat: String,
    pub amount: i32,
    pub turns: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConsumableItem {
    pub amont: u32,
    pub stat_mod: HashMap<String, i32>,
    #[serde(default)]
    pub effect: Option<ItemEffect>,
}

pub fn reverse_stats_mod(stat_mod: &HashMap<String, i32>) -> HashMap<String, i32> {
    let mut reversed: HashMap<String, i32> = HashMap::new();
    for (k, v) in stat_mod.iter() {
        reversed.insert(k.clone(), -1 * v.clone());
    }
    reversed
}

impl EquipementItem {
    pub fn get_mod_stats(&self) -> HashMap<String, i32> {
        self.stat_mod.clone()
    }
}

impl ConsumableItem {
    pub fn get_mod_stats(&self) -> HashMap<String, i32> {
        self.stat_mod.clone()
    }
}

impl Item {
    pub fn copy(&self) -> Item {
        let copy = Item {
            id: generate_uuid(),
            name: self.name.clone(),
            description: self.description.clone(),
            cost: self.cost.clone(),
            item_type: self.item_type.clone(),
            pos: self.pos.clone(),
        };
        copy
    }

    pub fn set_pos(&mut self, pos: (f32, f32)) {
        self.pos = pos
    }
}

impl WorldData {
    pub fn get_item(&self, id: &Uuid) -> Result<&Item, ProtocolError> {
        self.items_state.get(id).ok_or(ProtocolError::ItemNotFound)
    }

    pub fn get_mut_item(&mut self, item_id: &Uuid) -> Result<&mut Item, ProtocolError> {
        self.items_state
            .get_mut(item_id)
            .ok_or(ProtocolError::ItemNotFound)
    }
}
