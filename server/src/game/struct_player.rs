use std::collections::HashMap;
use std::hash::Hash;
use std::os::linux::raw::stat;
use std::time::Instant;

use crate::game::struct_item::{BodyPart, ConsumableItem, EquipementItem, ItemType, reverse_stats_mod};
use crate::game::{struct_world_config::Quest, trait_view::View};
use shared::entity_state::EntityState;
use shared::protocol::ProtocolError;
use uuid::Uuid;

use super::struct_world_config::Inventory;
use super::struct_item::Item;

#[derive(Debug, Clone)]
pub struct Entity {
    id: String,
    name: String,
    is_npc: bool,
    inventory: Inventory,
    location: String,
    location_id: String,
    coord: (f32, f32),
    playable: bool,
    in_fight: bool,

    dialogues: Vec<String>,
    stats: HashMap<String, i32>, // hp, hpmax, speed, attack, defense
    // hp: i32,
    // hp_max: i32,
    dialogue_following: HashMap<String, usize>,
    // active_quests: HashMap<String, (String, String)>,
    active_quests: HashMap<String, Quest>,
    finished_quests: HashMap<String, Quest>,
    group: Option<String>,
    equipement: HashMap<String, String> // k: bodypart v: item_id
}

impl Entity {
    pub fn nouvelle(
        name: String,
        coord: (f32, f32),
        playable: bool,
        hp: i32,
        spawn_name: String,
        location_id: String,
        is_npc: bool
    ) -> Entity {
        let mut stats = HashMap::new();
        stats.insert("hp".to_string(), hp);
        stats.insert("hp_max".to_string(), hp);
        stats.insert("speed".to_string(), 10);
        stats.insert("attack".to_string(), 10);
        stats.insert("defense".to_string(), 10);
        let id = Uuid::new_v4().to_string();
        Entity {
            id: id,
            name,
            is_npc: is_npc,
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

    pub fn get_id(self) -> String {
        self.id.clone()
    }

    pub fn is_npc(&self) -> bool {
        self.is_npc.clone()
    }

    pub fn set_stats(&mut self, stats: HashMap<String, i32>) {
        for (k, v) in stats.iter() {
            self.stats.insert(k.clone(), v.clone());
        }
    }

    pub fn apply_mod_stats(
        &mut self,
        mods: &HashMap<String, i32>
    ) -> Result<(), ProtocolError> {
        for (key_mod, val_mod) in mods.iter() {
            if let Some(value) = self.stats.get_mut(key_mod) {
                *value += val_mod;
            }
            else {
                self.stats.insert(key_mod.clone(), *val_mod);
            }
        }
        let _ = self.check_hp()?;
        Ok(())
    }

    pub fn check_hp(&mut self) -> Result<(), ProtocolError> {
        let hp_max = self.stats.get("hp_max")
        .cloned()
        .ok_or(ProtocolError::internal("Error entity without hp_max stat"))?;
        if let Some(value) = self.stats.get_mut("hp") {
            if *value < 0 {
                *value = 1;
            }
            if *value > hp_max {
                *value = hp_max.clone();
            }
        }
        Ok(())
    }

    pub fn get_stats(&self) -> HashMap<String, i32> {
        let stats = self.stats.clone();
        stats
    }

    pub fn equipement_remove(
        &mut self,
        part: BodyPart
    ) -> Result<(), ProtocolError>{
        let part = match part {
            BodyPart::Weapon => "Weapon",
            BodyPart::Head => "Head",
            BodyPart::Chest => "Chest",
            BodyPart::Legs => "Legs",
            BodyPart::Arms => "Arms",
        };
        if let Some(equipement_id) = self.equipement.remove(part) {
            let item = self.inventory.get_item(equipement_id.clone())?;
            if let ItemType::Equipement(equipement) = item.item_type.clone() {
                let mod_stats = &equipement.clone().get_mod_stats();
                let new_stats = reverse_stats_mod(mod_stats);
                self.apply_mod_stats(&new_stats);
                let mut_item = self.inventory.get_mut_item(equipement_id)?;
                // if let ItemType::Equipement(equip) = &mut mut_item.item_type {
                //     equip.equiped = false;
                // }
            }
            // self.add_inventory(equipement);
        }
        Ok(())
    }

    pub fn equipement_add(
        &mut self,
        id: String,
        equipement: &EquipementItem,
    ) -> Result<(), ProtocolError>{
        let part = match equipement.body_part.clone() {
                BodyPart::Weapon => "Weapon",
                BodyPart::Head => "Head",
                BodyPart::Chest => "Chest",
                BodyPart::Legs => "Legs",
                BodyPart::Arms => "Arms",
        };
        self.equipement.insert(part.to_string(), id.clone());
        self.apply_mod_stats(&equipement.stat_mod);
        // equipement.equiped = true;
        // self.remove_inventory(item.id.clone());

        Ok(())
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

    // pub fn modif_hp(&mut self, amount: i32) -> bool {
    //     if self.hp + amount <= self.hp_max {
    //         self.hp += amount;
    //         return self.hp <= 0;
    //     }
    //     return false;
    // }

    pub fn rev_combat(&mut self) {
        self.in_fight = !self.in_fight
    }

    pub fn is_fighting(&self) -> bool {
        self.in_fight
    }

    pub fn set_fighting(&mut self, in_fight: bool) {
        self.in_fight = in_fight
    }

    pub fn respawn(&mut self, location_name: &str, location_id: &str) -> Result<(), ProtocolError>{
        let max_hp = self.stats.get("hp_max")
        .ok_or(ProtocolError::internal("Err Stats hp max not found"))?;
        let new_hp = max_hp / 2;
        self.stats.insert("hp".to_string(), new_hp);
        self.in_fight = false;
        self.set_location(location_name, location_id);
        Ok(())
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

    pub fn remove_inventory(&mut self, item_id: String) -> Result<Item, ProtocolError> {
        self.inventory.remove_item(item_id)
    }

    pub fn drop_inventory(&mut self, item_id: String) -> Result<Item, ProtocolError> {
        let item = self.inventory.get_item(item_id.clone())?;
        if let ItemType::Equipement(equipement) = item.item_type.clone() {
            if equipement.equiped {
                return Err(ProtocolError::ItemInUse);
            }
        }
        if let ItemType::Special(_) = item.item_type.clone() {
            return Err(ProtocolError::ItemInUse)
        }
        let removed = self.inventory.remove_item(item_id.clone())?;
        Ok(removed)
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

    pub fn get_hp(&self) -> Result<&i32, ProtocolError> {
        Ok(self.stats.get("hp")
        .ok_or(ProtocolError::internal("Error entity without hp stat"))?)
    }

    pub fn get_hp_max(&self) -> Result<&i32, ProtocolError> {
        Ok(self.stats.get("hp_max")
        .ok_or(ProtocolError::internal("Error entity without hp_max stat"))?)
    }

    pub fn get_inventory(&self) -> &Inventory {
        &self.inventory
    }

    pub fn get_mut_inventory(&mut self) -> &mut Inventory {
        &mut self.inventory
    }

   pub fn get_equipement(&self) -> HashMap<String, String> {
    let output = self.equipement.clone();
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

    // pub fn use_items(&mut self, name: &str) -> String {
    //     let mut text = format!("{} can't use {}", self.name, name);
    //     if self.items_behaviour(name) {
    //         let _ = self.drop_inventory(name.to_string());
    //         text = format!("{} used 1x{}", self.name, name);
    //     }
    //     text
    // }

    // fn items_behaviour(&mut self, name: &str) -> bool {
    //     match name {
    //         "Potion" => {
    //             self.modif_hp(5);
    //             true
    //         }
    //         "Poison" => {
    //             self.modif_hp(-5);
    //             true
    //         }
    //         _ => false,
    //     }
    // }

    pub fn get_state(&self) -> EntityState {
        EntityState {
            name: self.name.clone(),
            coord: self.coord,
            stats: self.get_stats(),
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
