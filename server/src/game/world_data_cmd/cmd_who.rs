use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

use super::super::struct_world_data::WorldData;

impl WorldData {
    pub fn cmd_who(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if !command.parameters.is_empty() {
            return Err(ProtocolError::InvalidArguments);
        }
        let n_players = self.players_state.len();
        Ok((CommandValue::WhoValue(n_players), None))
    }
}
