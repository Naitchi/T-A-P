use super::struct_item::Item;
use super::struct_player::Entity;
use super::struct_world_config::{Quest, WorldConfig};
use crate::game::struct_fight_private::FightPrivate;
use crate::game::struct_group::Group;
use crate::game::struct_item::{BodyPart, ItemType};
use crate::game::struct_location::Location;
use crate::game::struct_world_config::{LocationConfig, Npc, generate_uuid};
use crate::protocol::struct_commands::{Command, CommandType};
use rand::Rng;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::result::Result;
use uuid::Uuid;

type FnCmdResult =
    fn(
        &mut WorldData,
        &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError>;
pub struct WorldData {
    pub world_config: WorldConfig,
    pub players_state: HashMap<String, Entity>, // k: player name
    pub pnj_state: HashMap<Uuid, Entity>,       // k: npc id
    pub map_location_name_id: HashMap<String, String>, // k: loc.name, v: loc.id
    pub groups_state: HashMap<String, Group>,          // k: group.name
    pub dict_cmd_result: HashMap<CommandType, FnCmdResult>, // k:cmdtype, v: func
    pub items_state: HashMap<Uuid, Item>, // k: item.id, v: item
    pub dict_items_id_key: HashMap<Uuid, String>, // k: item.id, v: item key
    pub fights_state: HashMap<Uuid, FightPrivate>, //k: fight.id
    pub locations_state: HashMap<Uuid, Location>, //k: location_id v: location
}

impl WorldData {
    pub fn new(world_config: WorldConfig) -> Result<WorldData, ProtocolError> {
        let players_state = HashMap::new();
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
        let (
            locations_state,
            pnj_states,
            items_states
        ) = WorldData::init_all(w_config)?;

        let result = WorldData {
            world_config: world_config,
            players_state: players_state,
            pnj_state: pnj_state,
            map_location_name_id: map_location_name_id,
            groups_state: groups_state,
            dict_cmd_result: dict_cmd_result,
            items_state: items_states,
            dict_items_id_key: dict_items_id_key,
            fights_state: HashMap::new(),
            locations_state: locations_state,
        };
        Ok(result)
    }

    fn generate_coord(count: usize) -> Vec<(f32, f32)> {
        let mut rng = rand::thread_rng();
        let mut generated_coord: HashSet<(i32, i32)> = HashSet::new();
        while generated_coord.len() < n_pnj {
            let x: i32 = rng.gen_range(110..=440);
            let y: i32 = rng.gen_range(110..=440);
            generated_coord.insert((x, y));
        }
        let coords_f32: Vec<(f32, f32)> = generated_coord
            .iter()
            .map(|&(x, y)| (x as f32 / 100.0, y as f32 / 100.0))
            .collect();
        coords_f32
    }

    fn init_pnj_from_loc_config(
        loc_config: &LocationConfig,
        npcs_conf: HashMap<String, Npc>,
        item_conf: HashMap<String, Item>,
        item_state: &mut HashMap<Uuid, Item>,
        npcs_state: &mut HashMap<Uuid, Entity>
        ) -> Result<Vec<Uuid>, ProtocolError> {
        let mut npcs_id: Vec<Uuid> = Vec::new();
        for spawn_conf in loc_config.spawns {
            let coords = WorldData::generate_coord(spawn_conf.count.clone());
            for i in spawn_conf.count.clone() {
                let npc_config = npcs_conf.get(&spawn_conf.npc_type)
                .ok_or(ProtocolError::internal("Error npc type unknown during init npc"))?;
                let npc_id = generate_uuid();
                let coord = coords.pop()
                .ok_or(ProtocolError::internal("Error during generate coord, missing coord"))?;
                let npc = Entity::create_npc(
                    npc_config,
                    loc_config.name.clone(),
                    loc_config.id.copy(),
                    coord,
                    &spawn_conf,
                    items_conf,
                    item_state
                );
                npcs_id.push(npc.get_id());
                npcs_state.insert(npc.get_id(), npc);
           }
        }
        Ok(npcs_id)
    }

    fn init_items_from_keys(
        items_keys: Vec<String>,
        world_conf: &WorldConfig,
        items_state: &mut HashMap<Uuid, Item>
    ) -> Result<Vec<Uuid>, ProtocolError> {
        let mut items_id = Vec::new();
        for k in items_keys {
            let item = world_conf.items.get(&k)
            .ok_or(ProtocolError::internal("Error item key unknown during init items from keys"))?;
            let new_item = item.copy();
            items_id.push(new_item.id.copy());
            items_state.insert(new_item.id.copy(), new_item);
        }
        Ok(items_id)
    }

    fn init_all(
        w_config: &WorldConfig
    ) -> Result<(HashMap<Uuid, Location>, HashMap<Uuid, Entity>, HashMap<Uuid, Item>),
                ProtocolError> {
        let mut locations:HashMap<Uuid, Location> = HashMap::new();
        let mut npcs_state: HashMap<Uuid, Entity> = HashMap::new();
        let mut items_state: HashMap<Uuid, Item> = HashMap::new();
        for (_, lc) in &w_config.world.locations {
            let item_keys = lc.items.clone();
            let items_id = Self::init_items_from_keys(
                item_keys,
                w_config,
                &mut items_state)?;
            let npcs_id = Self::init_pnj_from_loc_config(
                lc, 
                w_config.npcs.clone(),
                w_config.items.clone(),
                &mut items_state,
                &mut npcs_state,
            )?;
            let exits: HashMap<String, Uuid> = HashMap::new();
            for (direction, key_exit) in lc.exits.clone() {
                let lc_exit = w_config.world.locations.get(&key_exit)
                .ok_or(ProtocolError::internal("Error location config not found with key"))?;
                exits.insert(direction.clone(), lc_exit.id.clone());
            }
            let loc = Location::new(&lc, items_id, npcs_id, exits);
            for n in npcs {
                npcs_state.insert(n.get_id(), n);
            }
            locations.insert(lc.id.copy(), loc);
        }
        Ok((locations, npcs_state, items_state))
    }

    pub fn get_item(&self, item_id: &Uuid) -> Result<&Item, ProtocolError> {
        self.items_state.get(item_id)
        .ok_or(ProtocolError::ItemNotFound)
    }

    pub fn get_mut_item(&mut self, item_id: &Uuid) -> Result<&mut Item, ProtocolError> {
        self.items.get_mut(item_id)
        .ok_or(ProtocolError::ItemNotFound)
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

    pub fn get_players_in(&self, room_id: &Uuid) -> Vec<String> {
        let lst_players = self
            .players_state
            .iter()
            .filter(|(_, v)| v.get_location_id() == room_id)
            .map(|(key, _)| key.to_string())
            .collect();
        lst_players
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

    pub fn remove_player(&mut self, to_remove: String) -> Vec<ServerEvent> {
        let mut events = Vec::new();
        if self.players_state.contains_key(&to_remove) {
            events = self.leave_current_fight(&to_remove);
            let _ = self.cmd_group_leave(&mut Command {
                command_type: CommandType::Group,
                parameters: vec!["LEAVE".to_string()],
                username: to_remove.clone(),
            });
            self.players_state.remove(&to_remove);
        }
        events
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
        if let Ok(npc_id) = Uuid::parse_str(name) {
            if let Some(pnj) = self.pnj_state.get(&npc_id) {
                return Ok(pnj);
            }
        }
        Err(ProtocolError::internal(&format!(
            "Entity {} unknown.",
            name
        )))
    }

    pub fn get_entity_mut(
        &mut self,
        name: &str,
    ) -> Result<&mut Entity, ProtocolError> {
        if let Some(player) = self.players_state.get_mut(name) {
            return Ok(player);
        }
        if let Ok(npc_id) = Uuid::parse_str(name) {
            if let Some(pnj) = self.pnj_state.get_mut(&npc_id) {
                return Ok(pnj);
            }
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
        let str_body_part = match body_part {
            BodyPart::Arms => "arms",
            BodyPart::Chest => "chest",
            BodyPart::Head => "head",
            BodyPart::Legs => "legs",
            BodyPart::Weapon => "weapon"
            
        };
        str_body_part.to_string()
    }


    pub fn fight_id_of(&self, name: &str) -> Result<Uuid, ProtocolError> {
        self.fights_state
            .values()
            .find(|fight| fight.team_of(&name.to_string()).is_some())
            .map(|fight| fight.id())
            .ok_or(ProtocolError::TargetNotInFight)
    }

    pub fn get_player_in_fight(
        &self,
        fight_id: &Uuid,
    ) -> Result<Vec<String>, ProtocolError> {
        let fight = self
            .fights_state
            .get(fight_id)
            .ok_or(ProtocolError::internal("Err fight unknown\n"))?;
        let members = fight.members();
        let players_name: Vec<String> =
            self.players_state.keys().cloned().collect();
        let mut players_in_fight: Vec<String> = Vec::new();
        for m in members {
            if players_name.contains(&m) {
                players_in_fight.push(m.clone());
            }
        }
        Ok(players_in_fight)
    }

    pub fn get_pnj_quest(
        &self,
        pnj_id: String,
    ) -> Result<(Quest, String), ProtocolError> {
        let npc = self
            .world_config
            .npcs
            .get(&pnj_id)
            .ok_or(ProtocolError::NpcNotFound)?;
        let quest_id = &npc.quest;
        if quest_id.is_empty() {
            return Err(ProtocolError::NoQuestAvailable);
        }
        let quest_infos = self.world_config.quests.get(quest_id).ok_or(
            ProtocolError::internal(&format!(
                "Error quest {} not found for pnj {}",
                quest_id, pnj_id
            )),
        )?;
        let mut test = quest_infos.clone();
        test.giver = Some(npc.name.clone());
        Ok((test, quest_id.clone()))
    }



    // pub fn update_data_item(&mut self, item: Item) {
    //     self.items.insert(item.id.clone(), item.clone());
    // }
}
