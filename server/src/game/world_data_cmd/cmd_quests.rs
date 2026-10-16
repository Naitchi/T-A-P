use super::super::struct_player::Entity;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::CommandValue;

impl WorldData {
    pub fn cmd_quests(&mut self, command: &mut Command) -> Result<CommandValue, String> {
        if command.parameters.len() != 0 {
            return Err("Error parameter for cmd QUESTS: expected 0 argument\n".to_string());
        }
        let player_quests = self
            .players_state
            .get_mut(&command.username)
            .ok_or_else(|| "Error username unknown.".to_string())?
            .get_active_quests();
        let mut quests_display: Vec<(String, String, String)> = Vec::new();
        for (quest_id, quest_giver) in player_quests {
            let quest = self
                .world_config
                .quests
                .get(&quest_id)
                .ok_or_else(|| "Error quest not recognised.".to_string())?;
            quests_display.push((
                quest_id.clone(),
                quest.description.clone(),
                quest_giver.clone(),
            ))
        }
        Ok(CommandValue::QuestValue(quests_display))
    }
}
