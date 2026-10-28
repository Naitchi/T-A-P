use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ServerEvent};

impl WorldData {
    pub fn cmd_quests(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.parameters.len() != 0 {
            return Err("Error parameter for cmd QUESTS: expected 0 argument\n".to_string());
        }
        let player_quests = self
            .players_state
            .get_mut(&command.username)
            .ok_or_else(|| "Error username unknown.".to_string())?
            .get_active_quests();
        let mut quests_display: Vec<(String, String, String)> = Vec::new();
        for (_, (quest_giver, quest_description)) in player_quests {
            let (quest, _) = self.get_pnj_quest(quest_giver.clone())?;
            quests_display.push((
                quest.name.clone(),
                quest_description.clone(),
                quest_giver.clone(),
            ))
        }
        Ok((CommandValue::QuestsValue(quests_display), None))
    }
}
