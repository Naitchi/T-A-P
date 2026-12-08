use crate::game::struct_item::{BodyPart, EquipementItem, Item, ItemType};
use crate::game::struct_world_config::Quest;
use crate::game::struct_world_config::{generate_uuid, Npc, SpawnConfig};
use crate::utils::logger::{log, Level};
use serde_json::json;
use shared::characters_enum::Characters;
use std::collections::HashMap;

use shared::protocol::ProtocolError;
use std::time::{Duration, Instant};
use uuid::Uuid;

use super::struct_world_config::Inventory;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    UpRight,
    UpLeft,
    DownRight,
    DownLeft,
}

#[derive(Debug, Clone)]
pub struct EntityMovement {
    pub direction: Option<Direction>,
    pub last_move: Instant,
    pub move_cooldown: Duration,
}

#[derive(Debug, Clone)]
pub struct Entity {
    id: Uuid,
    name: String,
    npc_type: String,
    is_npc: bool,
    inventory: Inventory,
    location: String,
    location_id: Uuid,
    coord: (f32, f32),
    in_fight: bool,
    dialogues: Vec<String>,
    stats: HashMap<String, i32>, // hp, hpmax, speed, attack, defense
    dialogue_following: HashMap<String, usize>,
    active_quests: HashMap<Uuid, Quest>,
    finished_quests: HashMap<Uuid, Quest>,
    group: Option<String>,
    character: Characters,
    equipement: HashMap<String, Option<Uuid>>, // k: bodypart v: item_id
    movement: Option<EntityMovement>,
    kills: Vec<String>,
    flip: bool,
}

impl Entity {
    pub fn create(
        name: String,
        // npc_type: String,
        coord: (f32, f32),
        spawn_name: String,
        spawn_id: Uuid,
        is_npc: bool,
        hp: i32,
        character: Characters,
    ) -> Entity {
        let mut stats = HashMap::new();
        stats.insert("hp".to_string(), hp);
        stats.insert("hp_max".to_string(), hp);
        stats.insert("speed".to_string(), 10);
        stats.insert("attack".to_string(), 10);
        stats.insert("defense".to_string(), 10);
        let equipement = HashMap::from([
            ("Legs".to_string(), None),
            ("Arms".to_string(), None),
            ("Chest".to_string(), None),
            ("Head".to_string(), None),
            ("Weapon".to_string(), None),
        ]);
        let move_cooldown = Duration::from_millis(200);
        let last_move = Instant::now();
        let movement = EntityMovement {
            direction: None,
            last_move: last_move,
            move_cooldown: move_cooldown,
        };
        Entity {
            id: Uuid::new_v4(),
            name,
            npc_type: "".to_string(),
            is_npc,
            inventory: Inventory::new(10),
            location: spawn_name,
            location_id: spawn_id,
            coord,
            in_fight: false,
            dialogues: vec![],
            stats,
            dialogue_following: HashMap::new(),
            active_quests: HashMap::new(),
            finished_quests: HashMap::new(),
            group: None,
            character: character,
            equipement: equipement,
            movement: Some(movement),
            kills: vec![],
            flip: false,
        }
    }

    pub fn create_npc(
        npc: &Npc,
        spawn_name: String,
        spawn_id: Uuid,
        coord: (f32, f32),
        spawn_conf: &SpawnConfig,
        items_conf: &HashMap<String, Item>,
        items_data: &mut HashMap<Uuid, Item>,
        npc_type: String,
        flip: bool,
    ) -> Result<Entity, ProtocolError> {
        let asset = match npc_type.as_str() {
            "old_man" => Characters::PnjOldMan,
            "merchant" => Characters::PnjHoodCharacter,
            "priest" => Characters::PnjPriest,
            "skull" => Characters::PnjBlueSkull,
            "death" => Characters::PnjSquelettonSickle,
            "zombie" => Characters::PnjZombie,
            "zombie1" => Characters::PnjZombie,
            "zombie2" => Characters::PnjZombie,
            "cat" => Characters::PnjCat,
            "knight" => Characters::PnjKnightStick,
            "orc" => Characters::PnjOrc,
            "prisoner" => Characters::PnjPrisoner,
            "rock" => Characters::PnjRockHitter,
            "vampire" => Characters::PnjVampire,
            "nacked_man" => Characters::PnjNackedGuy,
            "soldier1" => Characters::PnjKnightStick,
            "soldier2" => Characters::PnjKnightStick,
            "creator" => Characters::PnjAbsoluteGuy,
            "chief" => Characters::PnjCooker,
            _ => Characters::PnjHoodCharacter,
        };
        let mut inventory = Inventory::new(10);
        let mut items = Vec::new();
        for (key, count) in npc.stats.inventory.clone() {
            let item: &mut Item = &mut items_conf
                .get(&key)
                .ok_or(ProtocolError::internal("Error item key not found"))?
                .clone();
            if let ItemType::Consumable(consum) = &mut item.item_type {
                consum.amont = count.clone()
            } else if let ItemType::Currency(currency) = &mut item.item_type {
                currency.amont = count.clone()
            } else if let ItemType::Equipement(_) = item.item_type.clone() {
                for _ in 0..count.clone() - 1 {
                    let tmp_item = item.copy();
                    items.push(tmp_item);
                }
            } else if let ItemType::Special(_) = item.item_type.clone() {
                for _ in 0..count.clone() - 1 {
                    let tmp_item = item.copy();
                    items.push(tmp_item);
                }
            }
        }
        for i in items {
            inventory.items.push(i.id.clone());
            items_data.insert(i.id.clone(), i);
        }
        let mut stats = HashMap::new();
        stats.insert("hp".to_string(), npc.stats.hp);
        stats.insert("hp_max".to_string(), npc.stats.hp);
        stats.insert("speed".to_string(), npc.stats.speed.unwrap_or(10));
        stats.insert("attack".to_string(), 10);
        stats.insert("defense".to_string(), 10);
        let result = Entity {
            id: generate_uuid(),
            name: npc.name.clone(),
            npc_type: spawn_conf.npc_type.clone(),
            is_npc: true,
            inventory: inventory,
            location: spawn_name,
            location_id: spawn_id,
            coord: coord,
            in_fight: false,
            dialogues: npc.dialogue.clone(),
            stats: stats,
            dialogue_following: HashMap::new(),
            active_quests: HashMap::new(),
            finished_quests: HashMap::new(),
            group: None,
            character: asset,
            equipement: HashMap::new(),
            kills: vec![],
            movement: None,
            flip: flip,
        };
        Ok(result)
    }

    pub fn get_movement(&self) -> Option<&EntityMovement> {
        let mov = self.movement.as_ref();
        mov
    }

    pub fn set_movement(&mut self, mov: Option<EntityMovement>) {
        self.movement = mov
    }

    pub fn get_mut_movement(&mut self) -> Option<&mut EntityMovement> {
        let mov = self.movement.as_mut();
        mov
    }

    pub fn get_id(&self) -> Uuid {
        self.id
    }

    pub fn get_npc_type(&self) -> String {
        self.npc_type.clone()
    }

    pub fn get_flip(&self) -> bool {
        self.flip.clone()
    }

    pub fn get_character(&self) -> Characters {
        self.character.clone()
    }

    pub fn is_npc(&self) -> bool {
        self.is_npc.clone()
    }

    pub fn set_stats(&mut self, stats: HashMap<String, i32>) {
        for (k, v) in stats.iter() {
            self.stats.insert(k.clone(), v.clone());
        }
    }

    pub fn apply_mod_stats(&mut self, mods: &HashMap<String, i32>) -> Result<(), ProtocolError> {
        for (key_mod, val_mod) in mods.iter() {
            if let Some(value) = self.stats.get_mut(key_mod) {
                *value += val_mod;
            } else {
                self.stats.insert(key_mod.clone(), *val_mod);
            }
        }
        let _ = self.check_hp()?;
        Ok(())
    }

    pub fn check_hp(&mut self) -> Result<(), ProtocolError> {
        let hp_max = self
            .stats
            .get("hp_max")
            .cloned()
            .ok_or(ProtocolError::internal("Error entity without hp_max stat"))?;
        if let Some(value) = self.stats.get_mut("hp") {
            if *value < 1 {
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

    pub fn equipement_remove(&mut self, part: BodyPart) -> Option<Uuid> {
        let part = match part {
            BodyPart::Weapon => "Weapon",
            BodyPart::Head => "Head",
            BodyPart::Chest => "Chest",
            BodyPart::Legs => "Legs",
            BodyPart::Arms => "Arms",
        };
        if let Some(equipement_id) = self.equipement.remove(part) {
            self.equipement.insert(part.to_string(), None);
            return equipement_id;
        }
        return None;
    }

    pub fn equipement_add(
        &mut self,
        id: Uuid,
        equipement: &EquipementItem,
    ) -> Result<(), ProtocolError> {
        let part = match equipement.body_part.clone() {
            BodyPart::Weapon => "Weapon",
            BodyPart::Head => "Head",
            BodyPart::Chest => "Chest",
            BodyPart::Legs => "Legs",
            BodyPart::Arms => "Arms",
        };
        self.equipement.insert(part.to_string(), Some(id.clone()));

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
        Ok(format!(
            "Quest {} is added to your quest journal",
            quest.name
        ))
    }

    pub fn finish_quest(&mut self, quest: &Quest) {
        if let Some(removed) = self.active_quests.remove(&quest.id) {
            log(
                Level::Info,
                "quest_completed",
                json!({ "player": self.get_name(), "quest": removed.id }),
            );
            self.finished_quests.insert(removed.id.clone(), removed);
        }
    }

    pub fn get_active_quests(&self) -> HashMap<Uuid, Quest> {
        self.active_quests.clone()
    }

    pub fn have_this_quest(&self, quest: &Quest) -> bool {
        for (_, v) in self.active_quests.iter() {
            if v.name == quest.name {
                return true;
            }
        }
        false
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

    pub fn set_flip(&mut self, flip: bool) {
        self.flip = flip
    }

    pub fn respawn(
        &mut self,
        location_name: &str,
        location_id: &Uuid,
    ) -> Result<(), ProtocolError> {
        let max_hp = self
            .stats
            .get("hp_max")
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

    pub fn get_location_id(&self) -> Uuid {
        self.location_id.clone()
    }

    pub fn get_location(&self) -> String {
        self.location.clone()
    }

    pub fn get_kills(&self) -> Vec<String> {
        self.kills.clone()
    }

    pub fn set_location(&mut self, location_name: &str, location_id: &Uuid) {
        self.location = location_name.to_string();
        self.location_id = location_id.clone()
    }

    pub fn add_dialogue(&mut self, new_dialogue: String) {
        self.dialogues.push(new_dialogue)
    }

    pub fn set_coord(&mut self, coord: (f32, f32)) {
        self.coord = coord;
    }

    pub fn set_coord_x(&mut self, new_x: f32) {
        let (_, y) = self.coord;
        self.coord = (new_x, y)
    }

    pub fn set_coord_y(&mut self, new_y: f32) {
        let (x, _) = self.coord;
        self.coord = (x, new_y)
    }

    pub fn get_coord(&self) -> (f32, f32) {
        self.coord
    }

    pub fn add_inventory(&mut self, item_id: Uuid) {
        self.inventory.add_item(item_id);
    }

    pub fn add_kill(&mut self, enemy: String) {
        self.kills.push(enemy);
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

    pub fn modif_hp(&mut self, amount: i32) -> bool {
        let hp_max = self.stats.get("hp_max").copied().unwrap_or(0);
        if let Some(hp) = self.stats.get_mut("hp") {
            if *hp + amount <= hp_max {
                *hp += amount;
                return *hp <= 0;
            }
        }
        false
    }

    pub fn get_hp(&self) -> Result<&i32, ProtocolError> {
        Ok(self
            .stats
            .get("hp")
            .ok_or(ProtocolError::internal("Error entity without hp stat"))?)
    }

    pub fn get_hp_max(&self) -> Result<&i32, ProtocolError> {
        Ok(self
            .stats
            .get("hp_max")
            .ok_or(ProtocolError::internal("Error entity without hp_max stat"))?)
    }

    pub fn get_inventory(&self) -> &Inventory {
        &self.inventory
    }

    pub fn get_mut_inventory(&mut self) -> &mut Inventory {
        &mut self.inventory
    }

    pub fn get_equipement(&self) -> HashMap<String, Option<Uuid>> {
        let output = self.equipement.clone();
        output
    }

    pub fn get_group(&self) -> Option<String> {
        self.group.clone()
    }

    pub fn set_group(&mut self, group_name: &str) {
        if group_name.is_empty() {
            self.group = None
        } else {
            self.group = Some(group_name.to_string())
        }
    }

    pub fn restore_hp(&mut self) {
        if let Some(hp_max) = self.stats.get("hp_max").copied() {
            self.stats.insert("hp".to_string(), hp_max);
        }
    }
}
