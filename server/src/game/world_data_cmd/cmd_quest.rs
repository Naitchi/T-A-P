use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::CommandValue;

impl WorldData {
    pub fn cmd_quest(&mut self, command: &mut Command) -> Result<CommandValue, String> {
        if command.parameters.len() != 1 {
            return Err("Error parameter for cmd QUEST: expected 1 argument\n".to_string());
        }
        let pnj_id = command.parameters[0].clone();
        let location_id = self
            .players_state
            .get(&command.username)
            .ok_or_else(|| "Error username unknown.\n".to_string())?
            .get_location_id();
        let location = self
            .world_config
            .world
            .locations
            .get(&location_id)
            .ok_or_else(|| "Error player location unknown.\n".to_string())?;
        let pnj_in_room = location.spawns.iter().any(|pnj| pnj.npc_type == pnj_id);
        if !pnj_in_room {
            return Err(format!("Error entity {} not in room\n", pnj_id));
        }
        let (_, quest_id) = self.get_pnj_quest(pnj_id.clone())?;
        let entity_player = self
            .players_state
            .get_mut(&command.username)
            .ok_or_else(|| "Error username unknown.\n".to_string())?;
        let result = entity_player.add_quest(quest_id, pnj_id.clone());
        Ok(CommandValue::TalkValue(pnj_id, result))
    }
}
