// use shared::protocol::Position;

use shared::protocol::{CommandResult, CommandValue};

use super::struct_player::Entity;
use super::struct_world_config::{QuestDefinition, WorldConfig};
use crate::game::struct_fight_private::FightPrivate;
use crate::game::struct_group::Group;
use crate::protocol::struct_commands::{Command, CommandType};
use std::collections::HashMap;
use std::result::Result;

pub struct WorldData {
    pub world_config: WorldConfig,
    pub players_state: HashMap<String, Entity>,
    pub pnj_state: HashMap<String, Entity>,
    pub map_location_name_id: HashMap<String, String>,
    pub groups_state: HashMap<String, Group>,
    pub fights_state: HashMap<String, FightPrivate>,
}

impl WorldData {
    pub fn new(world_config: WorldConfig) -> WorldData {
        let players_state = HashMap::new();
        let mut pnj_state = HashMap::new();
        let mut map_location_name_id = HashMap::new();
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
            fights_state: HashMap::new(),
        }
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
            self.players_state.remove(&to_remove);
        }
    }

    pub fn get_player(&self, name: &str) -> Result<&Entity, String> {
        if let Some(player) = self.players_state.get(name) {
            return Ok(player);
        }
        Err(format!("Player {} unknown.", name))
    }

    // TODO un joueur qui s'appellerai comme un pnj serait confondu avec lui
    // il faudrait l'interdire dans le connect. ou alors rajouter des ids (bcp plus solide imo)
    pub fn get_entity(&self, name: &str) -> Result<&Entity, String> {
        if let Some(player) = self.players_state.get(name) {
            return Ok(player);
        }
        if let Some(pnj) = self.pnj_state.get(name) {
            return Ok(pnj);
        }
        Err(format!("Entity {} unknown.", name))
    }

    pub fn get_entity_mut(&mut self, name: &str) -> Result<&mut Entity, String> {
        if let Some(player) = self.players_state.get_mut(name) {
            return Ok(player);
        }
        if let Some(pnj) = self.pnj_state.get_mut(name) {
            return Ok(pnj);
        }
        Err(format!("Entity {} unknown.", name))
    }

    pub fn fight_id_of(&self, name: &str) -> Option<String> {
        self.fights_state
            .values()
            .find(|fight| fight.team_of(&name.to_string()).is_some())
            .map(|fight| fight.id())
    }

    pub fn handle_command(&mut self, command: &mut Command) -> CommandResult {
        // let name = command.username.unwrap().clone();
        let result: Result<CommandValue, String> = match command.command_type {
            CommandType::Connect => self.cmd_connect(command),
            CommandType::Look => self.cmd_look(command),
            CommandType::Move => self.cmd_move(command),
            CommandType::Chat => self.cmd_connect(command),
            CommandType::Take => self.cmd_take(command),
            CommandType::Drop => self.cmd_drop(command),
            CommandType::Inventory => self.cmd_inventory(command),
            CommandType::Talk => self.cmd_talk(command),
            CommandType::Attack => self.cmd_attack(command),
            CommandType::Status => self.cmd_status(command),
            CommandType::Quest => self.cmd_quest(command), //starts the quest with a pnj
            CommandType::Quests => self.cmd_quests(command), //display all the active quests, and mayb the one player already done
            CommandType::Who => self.cmd_connect(command),
            CommandType::Group => self.cmd_group(command),
            CommandType::Quit => self.cmd_quit(command),
        };
        match result {
            Ok(value) => CommandResult::Ok(value),
            Err(message) => CommandResult::Err(message),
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
}
