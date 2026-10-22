// use shared::protocol::Position;

use shared::protocol::{CommandResult, CommandValue, Room, ServerEvent};

use super::struct_player::Entity;
use super::struct_world_config::{QuestDefinition, WorldConfig};
use crate::game::struct_group::Group;
use crate::protocol::struct_commands::{Command, CommandType};
use std::collections::HashMap;
use std::result::Result;

type FnCmdResult = fn(&mut WorldData, &mut Command) -> Result<(CommandValue, Option<ServerEvent>), String>;
pub struct WorldData {
    pub world_config: WorldConfig,
    pub players_state: HashMap<String, Entity>,
    pub pnj_state: HashMap<String, Entity>,
    pub map_location_name_id: HashMap<String, String>,
    pub groups_state: HashMap<String, Group>,
    pub dict_cmd_result: HashMap<CommandType, FnCmdResult>
}

impl WorldData {
    pub fn new(world_config: WorldConfig) -> WorldData {
        let players_state = HashMap::new();
        let mut pnj_state = HashMap::new();
        let mut map_location_name_id = HashMap::new();
        let dict_cmd_result = WorldData::init_dict_cmd_result();
        for (k, v) in world_config.world.locations.iter() {
            map_location_name_id.insert(k.clone(), v.name.clone());
        }
        let groups_state = HashMap::new();
        for (pnj_type, pnj_infos) in world_config.npcs.iter() {
            let mut pnj_entity = Entity::nouvelle(
                pnj_infos.name.clone(),
                (0.0, 0.0),
                false,
                pnj_infos.stats.hp,
                "pnj".to_string(),
                "pnj".to_string(),
            );
            for dialogues in pnj_infos.dialogue.iter() {
                pnj_entity.add_dialogue(dialogues.to_string())
            }
            pnj_state.insert(pnj_type.clone(), pnj_entity);
        }

        WorldData {
            world_config,
            players_state,
            pnj_state,
            map_location_name_id,
            groups_state,
            dict_cmd_result
        }
    }
// TODO
    fn init_dict_cmd_result() -> HashMap<CommandType, FnCmdResult> {
        let dict: HashMap<CommandType, FnCmdResult> = HashMap::from([
            (CommandType::Connect, WorldData::cmd_connect as FnCmdResult),
            (CommandType::Look, WorldData::cmd_look as FnCmdResult),
            (CommandType::Move, WorldData::cmd_move as FnCmdResult),
            (CommandType::Take, WorldData::cmd_take as FnCmdResult),
            (CommandType::Drop, WorldData::cmd_drop as FnCmdResult),
            (CommandType::Inventory, WorldData::cmd_inventory as FnCmdResult),
            (CommandType::Talk, WorldData::cmd_talk as FnCmdResult),
            (CommandType::Attack, WorldData::cmd_connect as FnCmdResult),
            (CommandType::Status, WorldData::cmd_connect as FnCmdResult),
            (CommandType::Quest, WorldData::cmd_quest as FnCmdResult),
            (CommandType::Quests, WorldData::cmd_quests as FnCmdResult),
            (CommandType::Who, WorldData::cmd_connect as FnCmdResult),
            (CommandType::Group, WorldData::cmd_group as FnCmdResult),
            (CommandType::Quit, WorldData::cmd_quit as FnCmdResult),
        ]);
        dict
    }
    pub fn get_players_room(&self, room_name: String) -> Vec<String> {
        let lst_players = self.players_state
        .iter()
        .filter(|(_, v)| v.get_location() == room_name)
        .map(|(key, _)| key.to_string())
        .collect();
        return lst_players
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
            self.players_state.remove(&to_remove);
        }
    }

    pub fn handle_command(&mut self, command: &mut Command) -> Result<(CommandResult, Option<ServerEvent>), String> {
        let fn_cmd = self.dict_cmd_result
        .get(&command.command_type)
        .ok_or("Err command unknown\n")?;
        let result = fn_cmd(self, command);
        match result {
            Ok((cmd_result, cmd_event)) => Ok((CommandResult::Ok(cmd_result), cmd_event)),
            Err(message) => Err(message),
        }
    }

    pub fn get_pnj_quest(&self, pnj_id: String) -> Result<(&QuestDefinition, String), String> {
        let npc = self
            .world_config
            .npcs
            .get(&pnj_id)
            .ok_or_else(|| format!("Error pnj {} not found", pnj_id))?;
        let quest_id = &npc.quest;
        if quest_id.is_empty() {
            return Err(format!("Error: pnj {} has no quest", pnj_id));
        }
        let quest_infos = self
            .world_config
            .quests
            .get(quest_id)
            .ok_or_else(|| format!("Error quest {} not found for pnj {}", quest_id, pnj_id))?;
        Ok((quest_infos, quest_id.clone()))
    }
    
    pub fn update_room(&self, room_id: String) -> Result<ServerEvent, String> {
        let location = self.world_config
        .world.locations
        .get(&room_id)
        .ok_or("Err location unknown\n")?;
        let room_name = location.name.clone();
        let lst_player = self.players_state
        .iter()
        .filter(|(_, player)| player.get_location() == room_name)
        .map(|(name, _)| name.clone())
        .collect();
        let mut lst_npcs: Vec<String> = Vec::new();
        for spawn_config in location.spawns.iter() {
            // let npc: String = spawn_config.npc_type.clone();
            for _ in 0..spawn_config.count {
                lst_npcs.push(spawn_config.npc_type.clone());
            }
        }
        let room = Room {
            id:room_id.clone(),
            name: room_name,
            description: location.description.clone(),
            exits: location.exits.clone(),
            players: lst_player,
            items: location.items.clone(),
            npcs: lst_npcs,
            seed: location.seed.clone()
        };
        let event = ServerEvent::EventUpdateRoom(room);
        return Ok(event)
    }
}
