use super::super::struct_world_data::WorldData;
use crate::{protocol::struct_commands::Command};
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_inventory(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if !command.parameters.is_empty() {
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
        let inventory_view = self.get_inventory_view(player.get_inventory())?;
        Ok((
            CommandValue::InventoryValue(inventory_view),
            None,
        ))
    }
}
