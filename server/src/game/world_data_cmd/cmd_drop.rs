use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use shared::protocol::CommandValue;
use crate::protocol::struct_commands::Command;

impl WorldData {
    pub fn cmd_drop(
        &mut self,
        command: &Command
    ) -> Result<CommandValue, String> {
        if command.parameters.len() != 1 {
            return Ok(CommandValue::GameError("Invalid argument for command TAKE".to_string()));
        }
        let object = command.parameters[0].clone();
        let player: &mut Entity = self.players_state.get_mut(&command.username).unwrap();
        let room: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&player.get_location_id())
            .unwrap();
        player.drop_inventory(object.clone());
        room.items.push(object.clone());
        return Ok(CommandValue::DropValue(object));
    }
}
