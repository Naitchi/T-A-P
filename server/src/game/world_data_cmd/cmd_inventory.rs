use super::super::struct_world_data::WorldData;
use shared::protocol::CommandValue;

impl WorldData {
    pub fn inventory(&self, name: String, parameters: Vec<String>) -> Result<CommandValue, String> {
        if parameters.len() == 0 {
            return Err("Invalid argument for command TAKE".to_string());
        }
        let Some(player) = self.players_state.get(&name) else {
            let txt: String = format!("Error Player {} not recognised", name);
            return Err(txt);
        };
        return Ok(CommandValue::InventoryValue(player.get_inventory()));
    }
}
