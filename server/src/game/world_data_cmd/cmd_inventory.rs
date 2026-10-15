use super::super::struct_world_data::WorldData;
use shared::protocol::CommandValue;
use crate::protocol::struct_commands::Command;
impl WorldData {
    pub fn cmd_inventory(&self,

        command: &Command
        ) -> Result<CommandValue, String> {
        if command.parameters.len() == 0 {
            return Err("Invalid argument for command TAKE".to_string());
        }
        let Some(player) = self.players_state.get(&command.username.clone()) else {
            let txt: String = format!("Error Player {} not recognised", command.username.clone());
            return Err(txt);
        };
        return Ok(CommandValue::InventoryValue(player.get_inventory()));
    }
}
