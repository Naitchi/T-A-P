use std::{collections::HashMap};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost: i32,
    pub item_type: ItemType
    // pub behavior: Option<Box<dyn ItemBehavior + Send + Sync>>,
}

// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub enum Item {
//     Equipement(EquipementItem),
//     Consumable(ConsumableItem),
// }


#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ItemType {
    Equipement(EquipementItem),
    Consumable(ConsumableItem)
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
pub struct EquipementItem {
    pub id: String,
    // pub name: String,
    // pub description: String,
    // pub cost: i32,
    // pub equiped: bool,
    pub body_part: BodyPart,
    pub stat_mod: HashMap<String, i32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConsumableItem {
    pub id: String,
    // pub name: String,
    // pub description: String,
    // pub cost: i32,
    pub stat_mod: HashMap<String, i32>
}

pub fn reverse_stats_mod(
    stat_mod: &HashMap<String, i32>
) -> HashMap<String, i32> {
    let mut reversed: HashMap<String, i32> = HashMap::new();
    for (k, v) in stat_mod.iter() {
        reversed.insert(k.clone(), (-1 * v.clone()));
    }
    reversed
}

impl Item {
    pub fn get_mod_stats(self) -> HashMap<String, i32> {
        match self.item_type {
            ItemType::Consumable(item) => item.stat_mod.clone(),
            ItemType::Equipement(item) => item.stat_mod.clone(),
        }
    }
}