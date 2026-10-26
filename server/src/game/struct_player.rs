use std::{collections::HashMap, fmt::format, hash::Hash};

use shared::entity_state::*;

#[derive(Debug, Clone)]
struct Item {
    cost: u32,
    name: String,
}

#[derive(Debug, Clone)]
struct ItemStack {
    item: Item,
    quantity: u32,
}

#[derive(Debug, Clone)]
struct Inventory {
    size: u32,
    items: Vec<ItemStack>,
}

impl Inventory {
    fn new(size: u32) -> Inventory {
        Inventory {
            size,
            items: Vec::new(),
        }
    }

    fn add_item(&mut self, cost: u32, name: String) {
        for stack in &mut self.items {
            if stack.item.name == name {
                stack.quantity += 1;
                return;
            }
        }
        if self.items.len() < self.size as usize {
            self.items.push(ItemStack {
                item: Item { cost, name },
                quantity: 1,
            });
        }
    }

    fn remove_item(&mut self, name: String) {
        let mut removed: i32 = -1;
        for (index, stack) in self.items.iter_mut().enumerate() {
            if stack.item.name == name {
                if stack.quantity > 0 {
                    stack.quantity -= 1;
                }
                if stack.quantity == 0 {
                    removed = index as i32;
                }
                break;
            }
        }
        if removed != -1 {
            self.items.remove(removed as usize);
        }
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

    pub fn set_fighting(&mut self, in_fight: bool) {
        self.in_fight = in_fight
    }

    pub fn respawn(&mut self, location_name: &str, location_id: &str) {
        self.hp = self.hp_max / 2; // TODO voir si on remet full life ou pas ?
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

    pub fn add_inventory(&mut self, cost: u32, name: String) {
        self.inventory.add_item(cost, name);
    }

    pub fn drop_inventory(&mut self, name: String) -> String {
        self.inventory.remove_item(name.clone());
        name.clone()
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

    pub fn get_inventory(&self) -> Vec<(String, u32, u32)> {
        let mut output = vec![];
        for x in &self.inventory.items {
            output.push((x.item.name.clone(), x.quantity, x.item.cost));
        }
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

    pub fn get_state(&self) -> EntityState {
        EntityState {
            name: self.name.clone(),
            coord: self.coord,
            hp: self.hp,
            hp_max: self.hp_max,
            location: self.location.clone(),
            inventory: self.get_inventory().clone(),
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
