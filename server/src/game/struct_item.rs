use std::collections::HashMap;
use serde::{Deserialize, Serialize};

// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub struct Item {
//     pub id: String,
//     pub name: String,
//     pub description: String,
//     pub cost: i32,
//     pub item_type: ItemType
//     // pub behavior: Option<Box<dyn ItemBehavior + Send + Sync>>,
// }

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Item {
    Equipement(EquipementItem),
    Consumable(ConsumableItem),
}


// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub enum ItemType {
//     Equipement(EquipementItem),
//     Consumable(ConsumableItem)
// }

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
    pub name: String,
    pub description: String,
    pub cost: i32,
    // pub equiped: bool,
    pub body_part: BodyPart,
    pub stat_mod: HashMap<String, i32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConsumableItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost: i32,
    pub stat_mod: HashMap<String, i32>
}