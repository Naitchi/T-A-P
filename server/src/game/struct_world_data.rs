use super::struct_item::Item;
use super::struct_player::Entity;
use super::struct_world_config::{Quest, WorldConfig};
use crate::game::struct_fight_private::FightPrivate;
use crate::game::struct_group::Group;
use crate::game::struct_item::{BodyPart, ItemType};
use crate::game::struct_location::Location;
use crate::protocol::struct_commands::{Command, CommandType};
use rand::Rng;
use shared::protocol::ItemTypeView::Equipement;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use std::collections::{HashMap, HashSet};
use std::result::Result;

type FnCmdResult = fn(
    &mut WorldData,
    &mut Command,
) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError>;
pub struct WorldData {
    pub world_config: WorldConfig,
    pub players_state: HashMap<String, Entity>, // k: player name
    pub pnj_state: HashMap<String, Entity>,
    pub map_location_name_id: HashMap<String, String>, // k: loc.name, v: loc.id
    pub groups_state: HashMap<String, Group>,          // k: group.name
    pub dict_cmd_result: HashMap<CommandType, FnCmdResult>, // k:cmdtype, v: func
    pub items: HashMap<String, Item>, // k: item.name, v: item
    pub dict_items_id_key: HashMap<String, String>, // k: item.id, v: item key
    pub fights_state: HashMap<String, FightPrivate>, //k: fight.id
    pub locations_state: HashMap<String, Location>, //k: location_id v: location
}

impl WorldData {
    pub fn new(world_config: WorldConfig) -> Result<WorldData, ProtocolError> {
        let players_state = HashMap::new();
        let mut pnj_state = HashMap::new();
        let dict_cmd_result = WorldData::init_dict_cmd_result();
        let mut map_location_name_id = HashMap::new();
        for (k, v) in world_config.world.locations.iter() {
            map_location_name_id.insert(v.name.clone(), k.clone());
        }
        let mut dict_items_id_key = HashMap::new();
        for (k, v) in world_config.items.iter() {
            dict_items_id_key.insert(v.id.clone(), k.clone());
        }

        let groups_state = HashMap::new();
        let mut rng = rand::thread_rng();
        let mut generated_coord: HashSet<(i32, i32)> = HashSet::new();
        while generated_coord.len() < world_config.npcs.iter().len() {
            let x: i32 = rng.gen_range(110..=440);
            let y: i32 = rng.gen_range(110..=440);
            generated_coord.insert((x, y));
        }
        let coords_f32: Vec<(f32, f32)> = generated_coord
            .iter()
            .map(|&(x, y)| (x as f32 / 100.0, y as f32 / 100.0))
            .collect();
        for ((pnj_type, pnj_infos), coord) in world_config.npcs.iter().zip(coords_f32) {
            let mut pnj_entity = Entity::nouvelle(
                pnj_infos.name.clone(),
                pnj_type.clone(),
                coord,
                false,
                pnj_infos.stats.hp,
                "pnj".to_string(),
                "pnj".to_string(),
                true,
            );
            for dialogues in pnj_infos.dialogue.iter() {
                pnj_entity.add_dialogue(dialogues.to_string())
            }
            pnj_state.insert(pnj_type.clone(), pnj_entity);
        }
        let mut items = HashMap::new();
        for (_, v) in world_config.items.iter() {
            items.insert(v.id.clone(), v.clone());
        }
        let locations_state = WorldData::init_locations_state(&world_config)?;

        let result = WorldData {
            world_config: world_config,
            players_state: players_state,
            pnj_state: pnj_state,
            map_location_name_id: map_location_name_id,
            groups_state: groups_state,
            dict_cmd_result: dict_cmd_result,
            items: items,
            dict_items_id_key: dict_items_id_key,
            fights_state: HashMap::new(),
            locations_state: locations_state,
        };
        Ok(result)
    }

    fn init_locations_state(w_config: &WorldConfig) -> Result<HashMap<String, Location>, ProtocolError> {
        let mut locations:HashMap<String, Location> = HashMap::new();
        for (_, lc) in &w_config.world.locations {
            let item_keys = lc.items.clone();
            let ids = Self::get_items_id(&w_config, item_keys)?;
            let loc = Location::new(&lc, ids);
            locations.insert(lc.id.clone(), loc);
        }
        Ok(locations)
    }

    fn get_items_id(world_config: &WorldConfig, item_keys: Vec<String>) -> Result<Vec<String>, ProtocolError> {
        let mut ids: Vec<String> = Vec::new();
        for k in item_keys.clone() {
            let id = world_config
            .items
            .iter()
            .find(|(key, _)| **key == k)
            .map(|(_, i)| i.id.clone())
            .ok_or(ProtocolError::internal("Error item not found"))?;
            ids.push(id.clone());
        }
        Ok(ids)
    }

    fn init_dict_cmd_result() -> HashMap<CommandType, FnCmdResult> {
        let dict: HashMap<CommandType, FnCmdResult> = HashMap::from([
            (CommandType::Connect, WorldData::cmd_connect as FnCmdResult),
            (CommandType::Look, WorldData::cmd_look as FnCmdResult),
            (CommandType::Move, WorldData::cmd_move as FnCmdResult),
            (CommandType::Chat, WorldData::cmd_chat as FnCmdResult),
            (CommandType::Take, WorldData::cmd_take as FnCmdResult),
            (CommandType::Drop, WorldData::cmd_drop as FnCmdResult),
            (
                CommandType::Inventory,
                WorldData::cmd_inventory as FnCmdResult,
            ),
            (CommandType::Talk, WorldData::cmd_talk as FnCmdResult),
            (CommandType::Attack, WorldData::cmd_connect as FnCmdResult),
            (CommandType::Status, WorldData::cmd_status as FnCmdResult),
            (CommandType::Quest, WorldData::cmd_quest as FnCmdResult),
            (CommandType::Quests, WorldData::cmd_quests as FnCmdResult),
            (CommandType::Who, WorldData::cmd_who as FnCmdResult),
            (CommandType::Group, WorldData::cmd_group as FnCmdResult),
            (CommandType::Quit, WorldData::cmd_quit as FnCmdResult),
            (CommandType::Attack, WorldData::cmd_attack as FnCmdResult),
            (
                CommandType::InfoDisplay,
                WorldData::cmd_info_display as FnCmdResult,
            ),
            (CommandType::TryMove, WorldData::cmd_try_move as FnCmdResult),
            (
                CommandType::InfoDisplay,
                WorldData::cmd_info_display as FnCmdResult,
            ),
            (CommandType::Use, WorldData::cmd_use as FnCmdResult),
        ]);
        dict
    }

    pub fn get_players_fight(&self, room_id: &str) -> Result<Vec<String>, ProtocolError> {
        let mut players_in_fight: Vec<String> = Vec::new();
        let lst_fight: Vec<&FightPrivate> = self
            .fights_state
            .values()
            .filter(|f| f.room() == room_id)
            .collect();
        for f in lst_fight {
            let players = self.get_player_in_fight(&f.id())?;
            players_in_fight = players_in_fight
                .into_iter()
                .chain(players)
                .collect::<HashSet<_>>()
                .into_iter()
                .collect();
        }
        Ok(players_in_fight)
    }

    pub fn get_room_players(&self, room_id: &str) -> Vec<String> {
        let lst_players = self
            .players_state
            .iter()
            .filter(|(_, v)| v.get_location_id() == room_id)
            .map(|(key, _)| key.to_string())
            .collect();
        lst_players
    }

    pub fn get_room_npcs(&self, room_id: &str) -> Vec<String> {
        let lst_npcs = self
            .pnj_state
            .iter()
            .filter(|(_, v)| v.get_location_id() == room_id)
            .map(|(key, _)| key.to_string())
            .collect();
        lst_npcs
    }

    pub fn add_player(&mut self, to_add: Entity) {
        if !self
            .players_state
            .keys()
            .any(|player| *player == to_add.get_name())
        {
            self.players_state.insert(to_add.get_name(), to_add);
        }
    }

    pub fn remove_player(&mut self, to_remove: String) {
        if self.players_state.contains_key(&to_remove) {
            self.leave_current_fight(&to_remove);
            let _ = self.cmd_group_leave(&mut Command {
                command_type: CommandType::Group,
                parameters: vec!["LEAVE".to_string()],
                username: to_remove.clone(),
            });
            self.players_state.remove(&to_remove);
        }
    }

    pub fn handle_command(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let fn_cmd = self
            .dict_cmd_result
            .get(&command.command_type)
            .ok_or(ProtocolError::internal("Err command unknown\n"))?;
        let result = fn_cmd(self, command);
        match result {
            Ok((cmd_result, cmd_event)) => Ok((cmd_result, cmd_event)),
            Err(message) => Err(message),
        }
    }

    // TODO un joueur qui s'appellerai comme un pnj serait confondu avec lui
    // il faudrait l'interdire dans le connect. ou alors rajouter des ids (bcp plus solide imo)
    pub fn get_entity(&self, name: &str) -> Result<&Entity, ProtocolError> {
        if let Some(player) = self.players_state.get(name) {
            return Ok(player);
        }
        if let Some(pnj) = self.pnj_state.get(name) {
            return Ok(pnj);
        }
        Err(ProtocolError::internal(&format!(
            "Entity {} unknown.",
            name
        )))
    }

    pub fn get_entity_mut(&mut self, name: &str) -> Result<&mut Entity, ProtocolError> {
        if let Some(player) = self.players_state.get_mut(name) {
            return Ok(player);
        }
        if let Some(pnj) = self.pnj_state.get_mut(name) {
            return Ok(pnj);
        }
        Err(ProtocolError::internal(&format!(
            "Entity {} unknown.",
            name
        )))
    }

    pub fn body_part_to_str(
        body_part: BodyPart
    ) -> String
    {
        let str_body_part = match equip.body_part.clone() {
            BodyPart::Arms => "arms",
            BodyPart::Chest => "chest",
            BodyPart::Head => "head",
            BodyPart::Legs => "legs",
            BodyPart::Weapon => "weapon"
            
        };
        str_body_part.to_string()
    }


    pub fn get_entities_use_equip(
        &mut self,
        player_name: &str,
        item_id: &str
    ) -> Result<(&mut Entity, &mut Item, Option<&mut Item>), ProtocolError> {
        let WorldData {
            players_state,
            items,
            ..
        } = self;

        let player = players_state.get(player_name)
        .ok_or(ProtocolError::PlayerNotFound)?;
        let item = items.get(item_id)
        .ok_or(ProtocolError::ItemNotFound)?;
        let equipements = player.get_equipement();
        let mut str_body_part = "".to_string();
        if let ItemType::Equipement(equip) = item.item_type.clone() {
            str_body_part = Self::body_part_to_str(equip.body_part);
        }
        let old_item = equipements.get(&str_body_part)
        .ok_or(ProtocolError::internal("Error body part unknown"))?;
        if let Some(old_item_id) = old_item {
            let [item, old_item] = items.get_disjoint_mut([item_id, old_item_id]);
            if let Some(i) = item {
                let mut_player = players_state.get_mut(player_name)
                .ok_or(ProtocolError::PlayerNotFound)?;
                return Ok((mut_player, i, old_item))
            }
            else {
                return Err(ProtocolError::ItemNotFound);
            }
        }
        else {
            let mut_player = players_state.get_mut(player_name)
            .ok_or(ProtocolError::PlayerNotFound)?;
            let mut_item = items.get_mut(item_id)
            .ok_or(ProtocolError::ItemNotFound)?;
            return Ok((mut_player, mut_item, None))
        }
    }

    pub fn get_entities_use_consum(
        &mut self,
        player_name: &str,
        target_name: &str,
        item_id: &str
    ) -> Result<(&mut Entity, Option<&mut Entity>, &mut Item), ProtocolError> {
        let WorldData {
            players_state,
            pnj_state,
            items,
            ..
        } = self;
        let item = items.get_mut(item_id)
        .ok_or(ProtocolError::ItemNotFound)?;
        if player_name == target_name {
            let player = players_state
                .get_mut(player_name)
                .ok_or(ProtocolError::PlayerNotFound)?;
            return Ok((player, None, item));
        }
        if pnj_state.contains_key(target_name) {
            let player = players_state
                .get_mut(player_name)
                .ok_or(ProtocolError::internal("Player not found"))?;

            let target = pnj_state
                .get_mut(target_name)
                .ok_or(ProtocolError::TargetNotFound)?;

            return Ok((player, Some(target), item));
        }

        let [Some(player), Some(target)] =
            players_state.get_disjoint_mut([player_name, target_name])
        else {
            return Err(ProtocolError::TargetNotFound);
        };

        Ok((player, Some(target), item))
    }

    pub fn fight_id_of(&self, name: &str) -> Option<String> {
        self.fights_state
            .values()
            .find(|fight| fight.team_of(&name.to_string()).is_some())
            .map(|fight| fight.id())
    }

    pub fn get_player_in_fight(&self, fight_id: &str) -> Result<Vec<String>, ProtocolError> {
        let fight = self
            .fights_state
            .get(fight_id)
            .ok_or(ProtocolError::internal("Err fight unknown\n"))?;
        let members = fight.members();
        let players_name: Vec<String> = self.players_state.keys().cloned().collect();
        let mut players_in_fight: Vec<String> = Vec::new();
        for m in members {
            if players_name.contains(&m) {
                players_in_fight.push(m.clone());
            }
        }
        Ok(players_in_fight)
    }

    pub fn get_pnj_quest(&self, pnj_id: String) -> Result<(Quest, String), ProtocolError> {
        let npc = self
            .world_config
            .npcs
            .get(&pnj_id)
            .ok_or(ProtocolError::NpcNotFound)?;
        let quest_id = &npc.quest;
        if quest_id.is_empty() {
            return Err(ProtocolError::NoQuestAvailable);
        }
        let quest_infos = self
            .world_config
            .quests
            .get(quest_id)
            .ok_or(ProtocolError::internal(&format!(
                "Error quest {} not found for pnj {}",
                quest_id, pnj_id
            )))?;
        let mut test = quest_infos.clone();
        test.giver = Some(npc.name.clone());
        Ok((test, quest_id.clone()))
    }

    pub fn update_data_item(&mut self, item: Item) {
        self.items.insert(item.id.clone(), item.clone());
    }
}
