use std::collections::HashMap;
use std::hash::Hash;
use std::os::linux::raw::stat;

use crate::game::struct_item::{ConsumableItem, EquipementItem};
use crate::game::{struct_world_config::Quest, trait_view::View};
use shared::entity_state::EntityState;
use shared::protocol::ProtocolError;

use super::struct_world_config::Inventory;
use super::struct_item::Item;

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
    stats: HashMap<&str, i32>, // hp, hpmax, speed, attack, defense
    // hp: i32,
    // hp_max: i32,
    dialogue_following: HashMap<String, usize>,
    // active_quests: HashMap<String, (String, String)>,
    active_quests: HashMap<String, Quest>,
    finished_quests: HashMap<String, Quest>,
    group: Option<String>,
    equipement: HashMap<String, EquipementItem> // k: bodypart v: item_id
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
        let mut stats = HashMap::new();
        stats.insert("hp", hp);
        stats.insert("hp_max", hp);
        stats.insert("speed", 10);
        stats.insert("attack", 10);
        stats.insert("defense", 10);
        Entity {
            name,
            inventory: Inventory::new(10),
            location: spawn_name,
            location_id,
            coord,
            playable,
            in_fight: false,
            dialogues: vec![],
            stats,
            // hp,
            // hp_max: hp,
            dialogue_following: HashMap::new(),
            active_quests: HashMap::new(),
            finished_quests: HashMap::new(),
            group: None,
            equipement: HashMap::new(),
        }
    }

    // HERE TOTO
    pub fn apply_mod_stats(
        &mut self,
        mods: HashMap<&str, i32>
    ) {
        for (stat, value) in mods.iter() {

        }
    }


    pub fn equipement_remove(
        &mut self,
        part: &str
    ) -> Option<EquipementItem> {
        let item = self.equipement.remove(part);
        item
    }

    pub fn equipement_add(
        &mut self,
        item: &EquipementItem,
        part: &str
    ) {
        self.equipement.insert(part.to_string(), item.clone());
    }

    pub fn add_quest(&mut self, quest: Quest) -> Result<String, ProtocolError> {
        if self.active_quests.contains_key(&quest.id) {
            return Err(ProtocolError::NoQuestAvailable);
        }
        if self.finished_quests.contains_key(&quest.id) {
            return Err(ProtocolError::NoQuestAvailable);
        }

        self.active_quests.insert(quest.id.clone(), quest.clone());
        // TODO au lieu de renvoye ca (un string qui va jamais etre lu ici) renvoye juste Ok() ?
        Ok(format!("Quest {} is added to your quest journal", quest.id))
    }

    pub fn finish_quest(&mut self, quest: &Quest) {
        if let Some(removed) = self.active_quests.remove(&quest.id) {
            self.finished_quests.insert(removed.id.clone(), removed);
        }
    }

    pub fn get_active_quests(&self) -> HashMap<String, Quest> {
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

    pub fn set_fighting(&mut self, in_fight: bool) {
        self.in_fight = in_fight
    }

    pub fn respawn(&mut self, location_name: &str, location_id: &str) {
        self.hp = self.hp_max / 2;
        self.in_fight = false;
        self.set_location(location_name, location_id);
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

    pub fn drop_inventory(&mut self, item_id: String) -> Result<Item, ProtocolError> {
        let item = self.inventory.remove_item(item_id.clone())?;
        Ok(item)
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
            let _ = self.drop_inventory(name.to_string());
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

    pub fn get_state(&self) -> EntityState {
        EntityState {
            name: self.name.clone(),
            coord: self.coord,
            hp: self.hp,
            hp_max: self.hp_max,
            location: self.location.clone(),
            inventory: self.get_inventory().get_view(),
            is_fighting: self.is_fighting(),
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
