use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ProtocolError, QuestsResult, ServerEvent};

impl WorldData {
    pub fn cmd_quests(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if !command.parameters.is_empty() {
            return Err(ProtocolError::InvalidArguments);
        }
        let player_quests = self
            .players_state
            .get_mut(&command.username)
            .ok_or(ProtocolError::internal("Error username unknown."))?
            .get_active_quests();
        let mut quests_display: Vec<(String, String, String)> = Vec::new();
        for (_, quest) in player_quests {
            quests_display.push((
                quest.name.clone(),
                quest.description.clone(),
                quest.giver.clone().unwrap_or_default(),
            ))
        }
        let player_old_quests = self
            .players_state
            .get_mut(&command.username)
            .ok_or(ProtocolError::internal("Error username unknown."))?
            .get_finished_quests();
        let mut old_quests_display: Vec<(String, String, String)> = Vec::new();
        for (_, quest) in player_old_quests {
            old_quests_display.push((
                quest.name.clone(),
                quest.description.clone(),
                quest.giver.clone().unwrap_or_default(),
            ))
        }
        let questsresult = QuestsResult {
            current_quests: quests_display,
            old_quests: old_quests_display,
        };
        Ok((CommandValue::QuestsValue(questsresult), None))
    }
}
