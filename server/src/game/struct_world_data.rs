use super::struct_item::Item;
use super::struct_player::Entity;
use super::struct_world_config::{Quest, WorldConfig};
use crate::game::struct_fight_private::FightPrivate;
use crate::game::struct_group::Group;
use crate::game::struct_item::BodyPart;
use crate::game::struct_location::Location;
use crate::game::struct_world_config::{Inventory, LocationConfig, Npc};
use crate::game::trait_view::View;
use crate::protocol::struct_commands::{Command, CommandType};
use rand::Rng;
use shared::entity_state::EntityState;
use shared::protocol::{CommandValue, InventoryView, ProtocolError, ServerEvent};
use std::collections::{HashMap, HashSet};
use std::result::Result;
use uuid::Uuid;

type FnCmdResult = fn(
    &mut WorldData,
    &mut Command,
) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError>;
pub struct WorldData {
    pub world_config: WorldConfig,
    pub players_state: HashMap<String, Entity>, // k: player name
    pub pnj_state: HashMap<Uuid, Entity>,       // k: npc id
    pub map_location_name_id: HashMap<String, String>, // k: loc.name, v: loc.id
    pub groups_state: HashMap<String, Group>,   // k: group.name
    pub dict_cmd_result: HashMap<CommandType, FnCmdResult>, // k:cmdtype, v: func
    pub items_state: HashMap<Uuid, Item>,       // k: item.id, v: item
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
        let (locations_state, pnj_states, items_states) = WorldData::init_all(&world_config)?;

        let result = WorldData {
            world_config: world_config,
            players_state: players_state,
            pnj_state: pnj_states,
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
        while generated_coord.len() < count {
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
        npcs_state: &mut HashMap<Uuid, Entity>,
    ) -> Result<Vec<Uuid>, ProtocolError> {
        let mut npcs_id: Vec<Uuid> = Vec::new();
        for spawn_conf in loc_config.spawns.clone() {
            let mut coords = WorldData::generate_coord(spawn_conf.count.clone());
            for _ in 0..spawn_conf.count {
                let npc_config =
                    npcs_conf
                        .get(&spawn_conf.npc_type)
                        .ok_or(ProtocolError::internal(
                            "Error npc type unknown during init npc",
                        ))?;
                let coord = coords.pop().ok_or(ProtocolError::internal(
                    "Error during generate coord, missing coord",
                ))?;
                let npc = Entity::create_npc(
                    npc_config,
                    loc_config.name.clone(),
                    loc_config.id.clone(),
                    coord,
                    &spawn_conf,
                    &item_conf,
                    item_state,
                    spawn_conf.npc_type.clone(),
                )?;
                npcs_id.push(npc.get_id());
                npcs_state.insert(npc.get_id(), npc);
            }
        }
        Ok(npcs_id)
    }

    fn init_items_from_keys(
        items_keys: Vec<String>,
        world_conf: &WorldConfig,
        items_state: &mut HashMap<Uuid, Item>,
    ) -> Result<Vec<Uuid>, ProtocolError> {
        let mut items_id = Vec::new();
        for k in items_keys {
            let item = world_conf.items.get(&k).ok_or(ProtocolError::internal(
                "Error item key unknown during init items from keys",
            ))?;
            let new_item = item.copy();
            items_id.push(new_item.id.clone());
            items_state.insert(new_item.id.clone(), new_item);
        }
        Ok(items_id)
    }

    fn init_all(
        w_config: &WorldConfig,
    ) -> Result<
        (
            HashMap<Uuid, Location>,
            HashMap<Uuid, Entity>,
            HashMap<Uuid, Item>,
        ),
        ProtocolError,
    > {
        let mut locations: HashMap<Uuid, Location> = HashMap::new();
        let mut npcs_state: HashMap<Uuid, Entity> = HashMap::new();
        let mut items_state: HashMap<Uuid, Item> = HashMap::new();
        for (_, lc) in &w_config.world.locations {
            let item_keys = lc.items.clone();
            let items_id = Self::init_items_from_keys(item_keys, w_config, &mut items_state)?;
            let npcs_id = Self::init_pnj_from_loc_config(
                lc,
                w_config.npcs.clone(),
                w_config.items.clone(),
                &mut items_state,
                &mut npcs_state,
            )?;
            let mut exits: HashMap<String, Uuid> = HashMap::new();
            for (direction, key_exit) in lc.exits.clone() {
                let lc_exit =
                    w_config
                        .world
                        .locations
                        .get(&key_exit)
                        .ok_or(ProtocolError::internal(
                            "Error location config not found with key",
                        ))?;
                exits.insert(direction.clone(), lc_exit.id.clone());
            }
            let loc = Location::new(&lc, items_id, npcs_id, exits);
            locations.insert(loc.id.clone(), loc);
        }
        Ok((locations, npcs_state, items_state))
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
            (CommandType::Talk, WorldData::cmd_talk as FnCmdResult), // TODO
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

    pub fn get_players_fight(&self, room_id: &Uuid) -> Result<Vec<String>, ProtocolError> {
        let mut players_in_fight: Vec<String> = Vec::new();
        let lst_fight: Vec<&FightPrivate> = self
            .fights_state
            .values()
            .filter(|f| f.room_id() == *room_id)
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
            .filter(|(_, v)| v.get_location_id() == *room_id)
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

    pub fn remove_player(&mut self, to_remove: String) -> Result<Vec<ServerEvent>, ProtocolError> {
        let mut events = Vec::new();
        if self.players_state.contains_key(&to_remove) {
            events = self.leave_current_fight(&to_remove)?;
            let _ = self.cmd_group_leave(&mut Command {
                command_type: CommandType::Group,
                parameters: vec!["LEAVE".to_string()],
                username: to_remove.clone(),
            });
            self.players_state.remove(&to_remove);
        }
        Ok(events)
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

    pub fn get_entity_mut(&mut self, name: &str) -> Result<&mut Entity, ProtocolError> {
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

    pub fn body_part_to_str(body_part: BodyPart) -> String {
        let str_body_part = match body_part {
            BodyPart::Arms => "Arms",
            BodyPart::Chest => "Chest",
            BodyPart::Head => "Head",
            BodyPart::Legs => "Legs",
            BodyPart::Weapon => "Weapon",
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

    pub fn get_player_in_fight(&self, fight_id: &Uuid) -> Result<Vec<String>, ProtocolError> {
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

    pub fn get_items(&self, items: Vec<Uuid>) -> Result<Vec<&Item>, ProtocolError> {
        let mut result = Vec::new();
        for id in items {
            let item = self.get_item(&id)?;
            result.push(item);
        }
        Ok(result)
    }

    pub fn get_inventory_view(
        &self,
        inventory: &Inventory,
    ) -> Result<InventoryView, ProtocolError> {
        let items = self.get_items(inventory.items.clone())?;
        let mut items_view = Vec::new();
        for i in items {
            let view = i.get_view();
            items_view.push(view);
        }
        let inv_view = InventoryView {
            size: inventory.size.clone(),
            items: items_view,
        };
        Ok(inv_view)
    }

    pub fn get_entity_state(&self, entity_name_id: &str) -> Result<EntityState, ProtocolError> {
        let entity = self.get_entity(entity_name_id)?;
        let inventory_view = self.get_inventory_view(entity.get_inventory())?;
        let entity_state = EntityState {
            name: entity.get_name(),
            id: entity.get_id(),
            coord: entity.get_coord(),
            stats: entity.get_stats(),
            location: entity.get_location(),
            inventory: inventory_view,
            is_fighting: entity.is_fighting(),
            character: entity.get_character(),
        };
        Ok(entity_state)
    }

    // pub fn update_data_item(&mut self, item: Item) {
    //     self.items.insert(item.id.clone(), item.clone());
    // }
}
