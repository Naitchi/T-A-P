use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::tiles_enum::Tile;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    // pub players: Vec<String>,
    pub players_coord: Vec<(String, (f32, f32))>, //Player_name, coord
    pub items: Vec<ItemView>,
    pub npcs: Vec<String>,
    // pub seed: Vec<String>,
    pub walls: Vec<Vec<Vec<Tile>>>
}

pub trait ModStatView {
    fn get_mod(&self) -> &HashMap<String, i32>;
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct EquipementItemView {
    pub stat_mod: HashMap<String, i32>,
}

impl ModStatView for EquipementItemView {
    fn get_mod(&self) -> &HashMap<String, i32> {
        &self.stat_mod
    }
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct ConsumableItemView {
    pub stat_mod: HashMap<String, i32>,
}

impl ModStatView for ConsumableItemView {
    fn get_mod(&self) -> &HashMap<String, i32> {
        &self.stat_mod
    }
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct ItemView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost: i32,
    // "flatten" va fusionner les champs de la structure interne directement dans le JSON de ItemView
    #[serde(flatten)]
    pub details: serde_json::Value, // Consommable, equipement
}

#[derive(Debug, Serialize, Clone, Deserialize)]

pub struct QuestView {
    pub id: String,
    pub name: String,
    pub giver: String,
    pub description: String,
    pub needs: Vec<(String, u32)>,
    pub succes: Vec<(String, u32)>,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct QuestsView {
    pub player_name: String,
    pub quests: Vec<QuestView>,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub enum ItemTypeView {
    Equipement(EquipementItemView),
    Consumable(ConsumableItemView),
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct InventoryView {
    pub size: u32,
    pub items: Vec<ItemView>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct EntityView {
    pub name: String,
    pub coord: (f32, f32),
    pub hp: i32,
    pub hp_max: i32,
    pub location: String,
    pub inventory: InventoryView,
    pub is_fighting: bool,
}
