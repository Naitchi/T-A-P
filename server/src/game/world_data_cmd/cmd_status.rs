use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{
    CommandValue, ProtocolError, ServerEvent, StatusResult,
};

impl WorldData {

    pub fn cmd_status(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if !command.parameters.is_empty() {
            return Err(ProtocolError::InvalidArguments);
        }
        // let player = self
        //     .players_state
        //     .get(&command.username)
        //     .ok_or(ProtocolError::internal("Err username unknown"))?;
        let player = self
            .get_entity(&command.username)?;
        let status = if player.is_fighting() {
            "combat"
        } else {
            "healthy"
        };
        let p_state = self.get_entity_state(&command.username)?;
        let events = vec![ServerEvent::UpdatePlayerState(p_state)];
        Ok((
            CommandValue::StatusValue(StatusResult {
                stats: player.get_stats(),
                status: status.to_string(),
            }),
            Some(events),
        ))
    }
}
