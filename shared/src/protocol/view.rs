use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{entity_state::EntityState, tiles_enum::Tile};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
    pub players_coord: Vec<(String, (f32, f32))>, //Player_name, coord
    pub items: Vec<ItemView>,
    pub npcs: Vec<EntityState>,
    pub walls: Vec<Vec<Vec<Tile>>>,
    pub players_in_fight: Vec<String>, // liste des joueurs en combat
}

impl Room {
    pub fn get_id_by_name(&self, name: &str) -> Option<Uuid> {
        let rslt: Vec<&EntityState> =
            self.npcs.iter().filter(|npc| npc.name == name).collect();

        if rslt.is_empty() {
            return None;
        }

        return rslt[0].npc_id;
    }

    pub fn to_message(&self) -> String {
        let doors: Vec<&str> =
            self.exits.keys().map(|exit| exit.as_str()).collect();

        format!(
            "You look around you and see {}, with {} door{}{}.{}{}{}",
            self.description,
            self.exits.len(),
            if self.exits.len() > 1 { "s" } else { "" },
            if self.exits.len() < 4 {
                format!(": {}", doors.join(", ")) // TODO mettre un and au dernier separateur ? chiant de bz btw
            } else {
                String::new()
            },
            if !self.npcs.is_empty() {
                format!(
                    "\nYou also see movements, it's a {}.",
                    lst_name_npcs.join(", a ") // TODO faire un join different en fonction de la premiere lettre du npc ? (an orc, a merchand)
                )
            } else {
                String::new()
            },
            if !self.players_coord.is_empty() {
                let lst_player: Vec<String> = self
                    .players_coord
                    .iter()
                    .map(|p_coord| p_coord.0.clone())
                    .collect();
                format!("\nThere are also players: {}.", lst_player.join(", ")) // TODO faire pour que ca affiche pas le joueur lui meme ? one hundred poucent impossible
            } else {
                String::new()
            },
            if !self.items.is_empty() {
                format!(
                    "\nYou keep looking closely to the room and see on the ground: {}.",
                    self.items
                        .iter()
                        .map(|item| item.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            } else {
                String::new()
            },
        )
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
    pub quest_id: String
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub struct ItemView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost: i32,
    pub item_type: ItemTypeView,
    // TODO des champs qui pourrait etre cool, a voir avec l'equipe: use_in_fight: bool can_be_equip: bool equiped: bool (surtout ces deux la) et can_be_use: bool. et pour moi un champ avec une fonction pour ce que fait l'item
    // mais de ce que je vois y'a plein de trucs View Consumable ou pas et ca nous permettrai de juste avoir item et itemView
    // rename cost par value ou gold_value par soucis de clarete (ouais je sais pas comment ca s'ecrit aller vous faire foutre 😈)?

    // "flatten" va fusionner les champs de la structure interne directement dans le JSON de ItemView
    // #[serde(flatten)]
    // pub details: serde_json::Value, // Consommable, equipement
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
