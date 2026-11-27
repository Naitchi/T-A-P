use super::struct_item::Item;
use super::struct_player::Entity;
use super::struct_world_config::{Quest, WorldConfig};
use crate::game::struct_fight_private::FightPrivate;
use crate::game::struct_group::Group;
use crate::game::struct_location::Location;
use crate::game::struct_world_config::{LocationConfig, Npc};
use crate::protocol::struct_commands::{Command, CommandType};
use rand::Rng;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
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
    pub items: HashMap<String, Item>,           // k: item.name, v: item
    pub dict_items_id_key: HashMap<String, String>, // k: item.id, v: item key
    pub fights_state: HashMap<String, FightPrivate>, //k: fight.id
    pub location_state: HashMap<String, Location>, // k: location key, v location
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
        let n_pnj: usize = world_config
            .world
            .locations
            .values()
            .map(|lc| lc.spawns.iter().count())
            .sum();
        while generated_coord.len() < n_pnj {
            let x: i32 = rng.gen_range(110..=440);
            let y: i32 = rng.gen_range(110..=440);
            generated_coord.insert((x, y));
        }
        let mut location_state = HashMap::new();
        for loc_config in world_config.world.locations.values() {
<<<<<<< Updated upstream
            let npcs_entities = WorldData::init_pnj(loc_config, &world_config.npcs, &coords_f32)?;
=======
            let npcs_entities = WorldData::init_pnj(loc_config, &world_config.npcs)?;
>>>>>>> Stashed changes
            for n in npcs_entities.clone() {
                pnj_state.insert(n.get_id(), n);
            }
            let mut npcs_id: Vec<Uuid> = Vec::new();
            for npc_entity in npcs_entities.clone() {
                npcs_id.push(npc_entity.get_id())
            }
            let o_location = Location {
                key: loc_config.key.clone(),
                name: loc_config.name.clone(),
                description: loc_config.description.clone(),
                exits: loc_config.exits.clone(),
                seed: loc_config.seed.clone(),
                items: loc_config.items.clone(),
                npcs_id: npcs_id,
            };
            location_state.insert(loc_config.key.clone(), o_location);
        }
        let mut items = HashMap::new();
        for (_, v) in world_config.items.iter() {
            items.insert(v.id.clone(), v.clone());
        }

        let world = WorldData {
            world_config: world_config,
            players_state: players_state,
            pnj_state: pnj_state,
            map_location_name_id: map_location_name_id,
            groups_state: groups_state,
            dict_cmd_result: dict_cmd_result,
            items: items,
            dict_items_id_key: dict_items_id_key,
            fights_state: HashMap::new(),
            location_state: location_state,
        };
        Ok(world)
    }

    pub fn init_pnj(
        location: &LocationConfig,
        npcs: &HashMap<String, Npc>,
    ) -> Result<Vec<Entity>, ProtocolError> {
        let mut npcs_entities: Vec<Entity> = Vec::new();
        for spawn_conf in location.spawns.clone() {
<<<<<<< Updated upstream
            for _ in [1..spawn_conf.count] {
                let o_npcs = npcs
                    .get(&spawn_conf.npc_type)
                    .ok_or(ProtocolError::internal("Err npcs type unknown"))?;
                let coord = gen_coords.next().ok_or(ProtocolError::internal(
                    "Err with coords generator, there is no coord",
                ))?;
                let mut entity_pnj = Entity::create(
                    o_npcs.name.clone(),
                    spawn_conf.npc_type.clone(),
                    coord.clone(),
                    false,
                    o_npcs.stats.hp,
                    location.name.clone(),
                    location.key.clone(),
                    true,
                );
                for dialogue in o_npcs.dialogue.iter() {
                    entity_pnj.add_dialogue(dialogue.to_string())
                }
                if let Some(speed) = o_npcs.stats.speed {
                    entity_pnj.set_stats(HashMap::from([("speed".to_string(), speed)]));
                }
                npcs_entities.push(entity_pnj)
=======
            let o_npcs = npcs
                .get(&spawn_conf.npc_type)
                .ok_or(ProtocolError::internal("Err npcs type unknown"))?;
            let coord = (spawn_conf.x, spawn_conf.y);
            let mut entity_pnj = Entity::create(
                o_npcs.name.clone(),
                spawn_conf.npc_type.clone(),
                coord.clone(),
                false,
                o_npcs.stats.hp,
                location.name.clone(),
                location.key.clone(),
                true,
            );
            for dialogue in o_npcs.dialogue.iter() {
                entity_pnj.add_dialogue(dialogue.to_string())
>>>>>>> Stashed changes
            }
            if let Some(speed) = o_npcs.stats.speed {
                entity_pnj.set_stats(HashMap::from([("speed".to_string(), speed)]));
            }
            npcs_entities.push(entity_pnj)
        }
        Ok(npcs_entities)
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
            (CommandType::Open, WorldData::cmd_open as FnCmdResult),
        ]);
        dict
    }

    pub fn get_players_fight(&self, room_name: &str) -> Result<Vec<String>, ProtocolError> {
        let mut players_in_fight: Vec<String> = Vec::new();
        let lst_fight: Vec<&FightPrivate> = self
            .fights_state
            .values()
            .filter(|f| f.room() == room_name)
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

    pub fn get_room_players(&self, room_name: &str) -> Vec<String> {
        let lst_players = self
            .players_state
            .iter()
            .filter(|(_, v)| v.get_location() == room_name)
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

    pub fn get_two_entities_mut(
        &mut self,
        player_name: &str,
        target_name: &str,
    ) -> Result<(&mut Entity, Option<&mut Entity>), ProtocolError> {
        let WorldData {
            players_state,
            pnj_state,
            ..
        } = self;
        if player_name == target_name {
            let player = players_state
                .get_mut(player_name)
                .ok_or(ProtocolError::PlayerNotFound)?;
            return Ok((player, None));
        }
        if let Ok(npc_id) = Uuid::parse_str(target_name) {
            if pnj_state.contains_key(&npc_id) {
                let player = players_state
                    .get_mut(player_name)
                    .ok_or(ProtocolError::internal("Player not found"))?;

                let target = pnj_state
                    .get_mut(&npc_id)
                    .ok_or(ProtocolError::TargetNotFound)?;

                return Ok((player, Some(target)));
            }
        }

        let [Some(player), Some(target)] =
            players_state.get_disjoint_mut([player_name, target_name])
        else {
            return Err(ProtocolError::TargetNotFound);
        };

        Ok((player, Some(target)))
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
