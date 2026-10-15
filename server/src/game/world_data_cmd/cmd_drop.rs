use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use shared::protocol::CommandValue;

impl WorldData {
    pub fn drop(
        &mut self,
        username: String,
        parameters: Vec<String>,
    ) -> Result<CommandValue, String> {
        if parameters.len() != 1 {
            return Err("Invalid argument for command TAKE".to_string());
        }
        let object = parameters[0].clone();
        let player: &mut Entity = self.players_state.get_mut(&username).unwrap();
        let room: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&player.get_location_id())
            .unwrap();
        player.drop_inventory(object.clone());
        room.items.push(object);
        return Ok(CommandValue::Success);
    }
}
