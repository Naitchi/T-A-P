use std::{collections::HashMap};
use serde::{Deserialize, Serialize};
use super::struct_world_config::generate_uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Item {
    #[serde(default = "generate_uuid")]
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost: i32,
    pub item_type: ItemType
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ItemType {
    Equipement(EquipementItem),
    Consumable(ConsumableItem),
    Currency(CurrencyItem),
    Special(QuestItem)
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
    // #[serde(default = "generate_uuid")]
    // pub id: String,
    pub quest_id: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EquipementItem {
    // #[serde(default = "generate_uuid")]
    // pub id: String,
    pub equiped: bool,
    pub body_part: BodyPart,
    pub stat_mod: HashMap<String, i32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CurrencyItem {
    // #[serde(default = "generate_uuid")]
    // pub id: String,
    pub amont: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConsumableItem {
    // #[serde(default = "generate_uuid")]
    // pub id: String,
    pub amont: u32,
    pub stat_mod: HashMap<String, i32>
}

pub fn reverse_stats_mod(
    stat_mod: &HashMap<String, i32>
) -> HashMap<String, i32> {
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

impl ConsumableItem{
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
            item_type: self.item_type.clone()
        };
        copy
    }
}