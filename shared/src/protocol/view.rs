use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{entity_state::EntityState, tiles_enum::Tile};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Room {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, Uuid>,
    pub players: Vec<EntityState>, //Player_name, coord
    pub items: Vec<ItemView>,
    pub npcs: Vec<EntityState>,
    pub walls: Vec<Vec<Vec<Tile>>>,
    pub players_in_fight: Vec<String>, // liste des joueurs en attente de combat
    #[serde(default)]
    pub npc_descriptions: HashMap<String, String>,
}

fn join_and(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {}", rest.join(", "), last),
    }
}

impl Room {
    pub fn get_id_by_name(&self, name: &str) -> Option<Uuid> {
        let rslt: Vec<&EntityState> = self.npcs.iter().filter(|npc| npc.name == name).collect();

        if rslt.is_empty() {
            return None;
        }

        Some(rslt[0].id.clone())
    }

    pub fn to_message(&self) -> String {
        self.to_message_for("")
    }

    pub fn to_message_for(&self, viewer: &str) -> String {
        let mut doors: Vec<&str> = self.exits.keys().map(|exit| exit.as_str()).collect();
        doors.sort();
        let mut text = format!(
            "You look around you and see {}, with {} door{}{}.",
            self.description,
            self.exits.len(),
            if self.exits.len() > 1 { "s" } else { "" },
            if !doors.is_empty() && doors.len() < 4 {
                format!(": {}", join_and(&doors))
            } else {
                String::new()
            },
        );
        if !self.npcs.is_empty() {
            text.push_str("\nYou also see:");
            for npc in &self.npcs {
                text.push_str(&format!("\n - {}", npc.name));
                let npc_id_string = String::from(npc.id);
                if let Some(description) = self.npc_descriptions.get(&npc_id_string) {
                    if !description.is_empty() {
                        text.push_str(&format!(": {}", description));
                    }
                }
            }
        }
        let others: Vec<&str> = self
            .players
            .iter()
            .map(|entity| entity.name.as_str())
            .filter(|name| *name != viewer)
            .collect();
        match others.len() {
            0 => {}
            1 => text.push_str(&format!("\nThere is also another player: {}.", others[0])),
            _ => text.push_str(&format!("\nThere are also players: {}.", join_and(&others))),
        }
        if !self.items.is_empty() {
            let items: Vec<&str> = self.items.iter().map(|item| item.name.as_str()).collect();
            text.push_str(&format!(
                "\nYou keep looking closely to the room and see on the ground: {}.",
                join_and(&items)
            ));
        }
        text
    }
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub enum BodyPartView {
    Weapon(String),
    Head(String),
    Chest(String),
    Legs(String),
    Arms(String),
}
#[derive(Debug, Serialize, Clone, Deserialize)]
pub enum ItemTypeView {
    Equipement(EquipementItemView),
    Consumable(ConsumableItemView),
    Currency(CurrencyItemView),
    Special(QuestItemView),
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct EquipementItemView {
    pub equiped: bool,
    pub body_part: BodyPartView,
    pub stat_mod: HashMap<String, i32>,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct ConsumableItemView {
    pub amont: u32,
    pub stat_mod: HashMap<String, i32>,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct CurrencyItemView {
    pub amont: u32,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct QuestItemView {
    pub quest_id: Vec<String>, // not id but key
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct ItemView {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub cost: i32,
    pub item_type: ItemTypeView,

    #[serde(default)]
    pub pos: (f32, f32),
    // "flatten" va fusionner les champs de la structure interne directement dans le JSON de ItemView
    // #[serde(flatten)]
    // pub details: serde_json::Value, // Consommable, equipement
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum QuestTypeView {
    Kill(KillQuestView),
    Harvest(HarvestQuestView),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KillQuestView {
    pub kill: Vec<QuestRequirementsView>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HarvestQuestView {
    pub harvest: Vec<QuestRequirementsView>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct QuestRequirementsView {
    pub name: String,
    pub qtt: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct QuestSucessView {
    pub rewards: Vec<RewardView>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RewardView {
    pub name: String,
    pub qtt: usize,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct QuestView {
    pub id: Uuid,
    pub name: String,
    pub giver: String,
    pub description: String,
    pub quest_type: QuestTypeView,
    pub sucess: QuestSucessView,
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct QuestsView {
    pub player_name: String,
    pub quests: Vec<QuestView>,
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
