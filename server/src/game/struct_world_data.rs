// use shared::protocol::Position;

use shared::protocol::{
    CommandResult, CommandValue, ProtocolError, ServerEvent,
};

use super::struct_player::Entity;
use super::struct_world_config::{Item, Quest, WorldConfig};
use crate::game::struct_fight_private::FightPrivate;
use crate::game::struct_group::Group;
use crate::protocol::struct_commands::{Command, CommandType};
use std::collections::HashMap;
use std::result::Result;

type FnCmdResult =
    fn(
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
    pub dict_items_by_id: HashMap<String, Item>, // k: item.id, v: item TODO check if item is unique
    pub fights_state: HashMap<String, FightPrivate>, //k: fight.id
}

impl WorldData {
    pub fn new(world_config: WorldConfig) -> WorldData {
        let players_state = HashMap::new();
        let mut pnj_state = HashMap::new();
        let dict_cmd_result = WorldData::init_dict_cmd_result();
        let mut map_location_name_id = HashMap::new();
        for (k, v) in world_config.world.locations.iter() {
            map_location_name_id.insert(v.name.clone(), k.clone());
        }
        let mut dict_items_by_id = HashMap::new();
        for (_, v) in world_config.items.iter() {
            dict_items_by_id.insert(v.id.clone(), v.clone());
        }
        let items = world_config.items.clone();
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
            world_config: world_config,
            players_state: players_state,
            pnj_state: pnj_state,
            map_location_name_id: map_location_name_id,
            groups_state: groups_state,
            dict_cmd_result: dict_cmd_result,
            items: items,
            dict_items_by_id: dict_items_by_id,
            fights_state: HashMap::new(),
        }
    }
    // TODO impl le trait T: Mod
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
        ]);
        dict
    }

    // pub fn get_player_room_name(&self, player_name: &str) -> Result<String, String> {
    //     let player = self
    //     .players_state
    //     .get(player_name)
    //     .ok_or("Err player name unknown\n".to_string())?;
    //     let room_name = player.get_location();
    //     Ok(room_name)
    // }

    pub fn get_room_players(&self, room_name: &str) -> Vec<String> {
        let lst_players = self
            .players_state
            .iter()
            .filter(|(_, v)| v.get_location() == room_name)
            .map(|(key, _)| key.to_string())
            .collect();
        return lst_players;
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

    // TODO add ATTCK and STATUS cmd
    pub fn handle_command(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandResult, Option<Vec<ServerEvent>>), ProtocolError> {
        let fn_cmd = self
            .dict_cmd_result
            .get(&command.command_type)
            .ok_or(ProtocolError::internal("Err command unknown\n"))?;
        let result = fn_cmd(self, command);
        match result {
            Ok((cmd_result, cmd_event)) => {
                Ok((CommandResult::Ok(cmd_result), cmd_event))
            }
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

    pub fn get_entity_mut(
        &mut self,
        name: &str,
    ) -> Result<&mut Entity, ProtocolError> {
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

    pub fn fight_id_of(&self, name: &str) -> Option<String> {
        self.fights_state
            .values()
            .find(|fight| fight.team_of(&name.to_string()).is_some())
            .map(|fight| fight.id())
    }

    // pub fn handle_command(&mut self, command: &mut Command) -> CommandResult {
    //     // let name = command.username.unwrap().clone();
    //     let result: Result<CommandValue, String> = match command.command_type {
    //         CommandType::Connect => self.cmd_connect(command),
    //         CommandType::Look => self.cmd_look(command),
    //         CommandType::Move => self.cmd_move(command),
    //         CommandType::Chat => self.cmd_connect(command),
    //         CommandType::Take => self.cmd_take(command),
    //         CommandType::Drop => self.cmd_drop(command),
    //         CommandType::Inventory => self.cmd_inventory(command),
    //         CommandType::Talk => self.cmd_talk(command),
    //         CommandType::Attack => self.cmd_attack(command),
    //         CommandType::Status => self.cmd_status(command),
    //         CommandType::Quest => self.cmd_quest(command), //starts the quest with a pnj
    //         CommandType::Quests => self.cmd_quests(command), //display all the active quests, and mayb the one player already done
    //         CommandType::Who => self.cmd_connect(command),
    //         CommandType::Group => self.cmd_group(command),
    //         CommandType::Quit => self.cmd_quit(command),
    //     };
    // match result {
    //     Ok((cmd_result, cmd_event)) => Ok((CommandResult::Ok(cmd_result), cmd_event)),
    //     Err(message) => Err(message),
    // }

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
}
