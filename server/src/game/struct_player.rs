use std::collections::{HashMap, HashSet};

use shared::entity_view::*;
use shared::protocol::{InventoryView, ItemView, ModStatView};
use serde::Serialize;


// =========================================================================
// 1. LES TRAITS (Pour le polymorphisme)
// =========================================================================

pub trait CloneBox {
    fn clone_box(&self) -> Box<dyn ItemBehavior>;
}

// Implémentation automatique du clonage de la Box pour tout type éligible
impl<T> CloneBox for T
where
    T: 'static + ItemBehavior + Clone + Send + Sync,
{
    fn clone_box(&self) -> Box<dyn ItemBehavior> {
        Box::new(self.clone())
    }
}

// On ajoute "+ CloneBox" ici pour lier les deux traits
pub trait ItemBehavior: std::fmt::Debug + CloneBox + Send + Sync {
    fn appl_effect(&self);
    fn get_details_view(&self) -> serde_json::Value;
}

// =========================================================================
// 2. LA STRUCTURE PRINCIPALE ITEM (Sans génériques et sans Enum)
// =========================================================================

// On retire "Serialize" et "Clone" du derive automatique car le Box l'empêche
#[derive(Debug)] 
pub struct Item {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub cost: i32,
    pub behavior: Box<dyn ItemBehavior + Send + Sync>, 
}

// On implémente Clone manuellement en utilisant notre sous-trait CloneBox
impl Clone for Item {
    fn clone(&self) -> Self {
        Item {
            id: self.id.clone(),
            name: self.name.clone(),
            desc: self.desc.clone(),
            cost: self.cost,
            behavior: self.behavior.clone_box(), // <-- La magie opère ici
        }
    }
}

// On implémente Serialize manuellement pour le serveur (si besoin)
impl Serialize for Item {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Si le serveur a besoin de sérialiser un Item entier, on utilise sa structure de View 
        // ou on délègue. Si le serveur n'en a pas besoin, vous pouvez même supprimer cette implémentation.
        let view = self.behavior.get_details_view();
        view.serialize(serializer)
    }
}

// =========================================================================
// 3. VOS DIFFERENTS TYPES D'ITEMS (Structures concrètes)
// =========================================================================

#[derive(Debug, Serialize, Clone)]
pub struct EquipementItem {
    pub stat_mod: HashMap<String, i32>,
}

impl ItemBehavior for EquipementItem {
    fn appl_effect(&self) {
       // Logic d'équipement
    }

    fn get_details_view(&self) -> serde_json::Value {
        serde_json::json!({
            "stat_mod": self.stat_mod
        })
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct ConsumableItem {
    pub stat_mod: HashMap<String, i32>,
}

impl ItemBehavior for ConsumableItem {
    fn appl_effect(&self) {
       // Logic d'utilisation de potion
    }

    fn get_details_view(&self) -> serde_json::Value {
        serde_json::json!({
            "stat_mod": self.stat_mod
        })
    }
}

// NOTE : L'enum ItemType a été supprimé car il est remplacé par Box<dyn ItemBehavior>

// =========================================================================
// 4. L'INVENTAIRE (Reste simple, propre, sans aucun <T>)
// =========================================================================

#[derive(Debug, Clone)] // On peut dériver Clone car Item implémente désormais Clone !
pub struct Inventory {
    pub size: u32,
    pub items: Vec<Item>,
}

impl Inventory {
    pub fn new(size: u32) -> Inventory {
        Inventory {
            size,
            items: Vec::new(),
        }
    }

    pub fn add_item(&mut self, item: Item) {
        self.items.push(item);
    }

    pub fn remove_item(&mut self, item_id: String) -> Result<(), String> {
        let item_idx = self.items
            .iter()
            .position(|i| i.id == item_id) // Corrigé : on cherche généralement par i.id plutôt que i.name
            .ok_or("Err item not found\n".to_string())?;
        self.items.remove(item_idx);
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Entity {
    name: String,
    inventory: Inventory,
    location: String,
    location_id: String,
    coord: (f32, f32),
    playable: bool,
    in_fight: bool,
    dialogues: Vec<String>,
    hp: i32,
    hp_max: i32,
    dialogue_following: HashMap<String, usize>,
    active_quests: HashMap<String, (String, String)>,
    finished_quests: HashMap<String, String>,
    group: Option<String>,
}

impl Entity {
    pub fn nouvelle(
        name: String,
        coord: (f32, f32),
        playable: bool,
        hp: i32,
        spawn_name: String,
        location_id: String,
    ) -> Entity {
        Entity {
            name,
            inventory: Inventory::new(10),
            location: spawn_name,
            location_id,
            coord,
            playable,
            in_fight: false,
            dialogues: vec![],
            hp,
            hp_max: hp,
            dialogue_following: HashMap::new(),
            active_quests: HashMap::new(),
            finished_quests: HashMap::new(),
            group: None,
        }
    }

    pub fn add_quest(
        &mut self,
        quest_id: String,
        quest_giver: String,
        quest_description: String,
    ) -> String {
        if self.active_quests.contains_key(&quest_id) {
            return format!("You already have the quest {}", quest_id);
        }
        if self.finished_quests.contains_key(&quest_id) {
            return format!("You already finished the quest {}", quest_id);
        }

        self.active_quests
            .insert(quest_id.clone(), (quest_giver.clone(), quest_description));
        format!("Quest {} is added to your quest journal", quest_id)
    }

    pub fn finish_quest(&mut self, quest_id: &str) {
        if let Some((quest_name, _)) = self.active_quests.remove(quest_id) {
            self.finished_quests
                .insert(quest_id.to_string(), quest_name);
        }
    }

    pub fn get_active_quests(&self) -> HashMap<String, (String, String)> {
        self.active_quests.clone()
    }

    pub fn modif_hp(&mut self, amount: i32) -> bool {
        if self.hp + amount <= self.hp_max {
            self.hp += amount;
            return self.hp <= 0;
        }
        return false;
    }

    pub fn rev_combat(&mut self) {
        self.in_fight = !self.in_fight
    }

    pub fn is_fighting(&self) -> bool {
        self.in_fight
    }

    pub fn get_name(&self) -> String {
        self.name.clone()
    }

    pub fn get_location_id(&self) -> String {
        self.location_id.clone()
    }

    pub fn get_location(&self) -> String {
        self.location.clone()
    }

    pub fn set_location(&mut self, location_name: &str, location_id: &str) {
        self.location = location_name.to_string();
        self.location_id = location_id.to_string()
    }

    pub fn add_dialogue(&mut self, new_dialogue: String) {
        self.dialogues.push(new_dialogue)
    }

    pub fn is_playable(&self) -> bool {
        self.playable
    }

    pub fn set_coord(&mut self, coord: (f32, f32)) {
        self.coord = coord;
    }

    pub fn get_coord(&self) -> (f32, f32) {
        self.coord
    }

    pub fn add_inventory(&mut self, item: Item) {
        self.inventory.add_item(item);
    }

    pub fn drop_inventory(&mut self, item_id: String) -> String {
        self.inventory.remove_item(item_id.clone());
        item_id
    }

    pub fn talk(&mut self, player_name: String) -> String {
        if self.dialogues.is_empty() {
            return "I have nothing to tell you".to_string();
        }
        let text: &Vec<String> = &self.dialogues;
        let index: &mut usize = self
            .dialogue_following
            .entry(player_name.clone())
            .or_insert(0);

        let dialogue: String = text[*index % text.len()].clone();
        *index = (*index + 1) % text.len();

        dialogue
    }

    pub fn get_hp(&self) -> i32 {
        self.hp
    }

    pub fn get_hp_max(&self) -> i32 {
        self.hp_max
    }

    pub fn get_inventory(&self) -> Inventory {
        let output: Inventory = self.inventory.clone();
        output
    }

    pub fn moove(&mut self, movement: &str) {
        let (x2, y2) = match movement {
            "N" => (0.0, -0.1),
            "S" => (0.0, 0.1),
            "E" => (0.1, 0.0),
            "W" => (-0.1, 0.0),
            _ => (0.0, 0.0),
        };
        self.coord.0 += x2;
        self.coord.1 += y2;
    }

    pub fn use_items(&mut self, name: &str) -> String {
        let mut text = format!("{} can't use {}", self.name, name);
        if self.items_behaviour(name) {
            self.drop_inventory(name.to_string());
            text = format!("{} used 1x{}", self.name, name);
        }
        text
    }

    fn items_behaviour(&mut self, name: &str) -> bool {
        match name {
            "Potion" => {
                self.modif_hp(5);
                true
            }
            "Poison" => {
                self.modif_hp(-5);
                true
            }
            _ => false,
        }
    }



    pub fn get_group(&self) -> Option<&String> {
        self.group.as_ref()
    }

    pub fn set_group(&mut self, group_name: &str) {
        if group_name == "" {
            self.group = None
        } else {
            self.group = Some(group_name.to_string())
        }
    }
}
