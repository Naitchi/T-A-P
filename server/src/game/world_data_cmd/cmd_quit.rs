use super::super::struct_world_data::WorldData;
use shared::protocol::{CommandValue, ServerEvent};
use crate::protocol::struct_commands::Command;

impl WorldData {
    pub fn cmd_quit(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.username == "" {
            return Ok((CommandValue::GameError("Error missing username.".to_string()), None))
        }
        if self.players_state.contains_key(&command.username) {
            self.remove_player(command.username.clone());
        }
        return Ok((
            CommandValue::QuitValue,
            None))
    }
}