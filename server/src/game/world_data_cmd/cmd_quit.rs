use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_quit(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if self.players_state.contains_key(&command.username) {
            self.remove_player(command.username.clone());
        }
        return Ok((CommandValue::QuitValue, None));
    }
}
