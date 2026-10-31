use super::super::struct_world_data::WorldData;
use crate::{game::trait_view::View, protocol::struct_commands::Command};
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_inventory(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 0 {
            return Err(ProtocolError::InvalidArguments);
        }
        let Some(player) = self.players_state.get(&command.username.clone())
        else {
            let txt: String = format!(
                "Error Player {} not recognised",
                command.username.clone()
            );
            return Err(ProtocolError::InternalError(txt));
        };
        return Ok((
            CommandValue::InventoryValue(player.get_inventory().get_view()),
            None,
        ));
    }
}
