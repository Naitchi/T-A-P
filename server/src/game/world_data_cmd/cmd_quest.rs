use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ServerEvent};

impl WorldData {
    pub fn cmd_quest(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.parameters.len() != 1 {
            return Err("Error parameter for cmd QUEST: expected 1 argument".to_string());
        }
        let pnj_id = command.parameters[0].clone();
        let location_id = self
            .players_state
            .get(&command.username)
            .ok_or_else(|| "Error username unknown.".to_string())?
            .get_location_id();
        let location = self
            .world_config
            .world
            .locations
            .get(&location_id)
            .ok_or_else(|| "Error player location unknown.".to_string())?;
        if !location.spawns.iter().any(|pnj| pnj.npc_type == pnj_id) {
            return Err(format!("Error entity {} not in room", pnj_id));
        }
        let (quest, quest_id) = self.get_pnj_quest(pnj_id.clone())?;
        let quest_description = quest.description.clone();
        let result = self
            .players_state
            .get_mut(&command.username)
            .ok_or_else(|| "Error username unknown.".to_string())?
            .add_quest(quest_id.clone(), pnj_id.clone(), quest_description);
        let events = vec![];
        let event = ServerEvent::
        Ok((CommandValue::QuestValue(pnj_id, result), None))
    }
}
