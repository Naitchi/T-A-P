use super::super::struct_player::Entity;
use super::super::struct_world_data::WorldData;
use shared::protocol::CommandValue;
use crate::protocol::struct_commands::Command;

impl WorldData {
    pub fn cmd_quit(&mut self, command: &Command) -> Result<CommandValue, String> {
        if command.username == "" {
            return Err("Error missing username.".to_string())
        }
        if self.players_state.contains_key(&command.username) {
            self.remove_player(command.username.clone());
        }
        return Ok(CommandValue::Success)
    }
}