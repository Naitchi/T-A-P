// use shared::protocol::Position;

use shared::protocol::{CommandResult, CommandValue, ServerEvent};

use super::struct_player::Entity;
use super::struct_world_config::WorldConfig;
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
            (CommandType::Quest, WorldData::cmd_connect as FnCmdResult),
            (CommandType::Quests, WorldData::cmd_connect as FnCmdResult),
            (CommandType::Who, WorldData::cmd_connect as FnCmdResult),
            (CommandType::Group, WorldData::cmd_group as FnCmdResult),
            (CommandType::Quit, WorldData::cmd_quit as FnCmdResult),
        ]);
        dict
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

    // pub fn get_player(self, name: &str) -> Option<&Entity> {
    //     if self.players_state.keys().any(|player| player == name) {
    //         return Ok(&self.players_state.get(name).unwrap());
    //     }
    //     return Err("Player unknown.".to_string())
    //     self.players_state.get(name)
    // }

    // return (CommandResult, Vec<Evt>)
    pub fn handle_command(&mut self, command: &mut Command) -> Result<(CommandResult, Option<ServerEvent>), String> {
        // let name = command.username.unwrap().clone();
        // let result: Result<(CommandValue, Option<ServerEvent>), String> = match command.command_type {
        //     CommandType::Connect => self.cmd_connect(command),
        //     CommandType::Look => self.cmd_look(command),
        //     CommandType::Move => self.cmd_move(command),
        //     CommandType::Chat => self.cmd_connect(command),
        //     CommandType::Take => self.cmd_take(command),
        //     CommandType::Drop => self.cmd_drop(command),
        //     CommandType::Inventory => self.cmd_inventory(command),
        //     CommandType::Talk => self.cmd_talk(command),
        //     CommandType::Attack => self.cmd_connect(command),
        //     CommandType::Status => self.cmd_connect(command),
        //     CommandType::Quest => self.cmd_connect(command),
        //     CommandType::Quests => self.cmd_connect(command),
        //     CommandType::Who => self.cmd_connect(command),
        //     CommandType::Group => self.cmd_group(command),
        //     CommandType::Quit => self.cmd_quit(command),
        // };
        let fn_cmd = self.dict_cmd_result
        .get(&command.command_type)
        .ok_or("Err command unknown\n")?;
        let result = fn_cmd(self, command);
        match result {
            Ok((cmd_result, cmd_event)) => Ok((CommandResult::Ok(cmd_result), cmd_event)),
            Err(message) => Err(message),
        }
    }
}
