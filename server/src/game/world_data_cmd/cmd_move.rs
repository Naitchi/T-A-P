use super::super::struct_world_data::WorldData;
use shared::protocol::CommandValue;
use crate::protocol::struct_commands::Command;

impl WorldData {
    pub fn cmd_move(
        &mut self,
        command: &Command
    ) -> Result<CommandValue, String> {
        if command.parameters.len() != 1 {
            return Err("Invalid argument for command MOVE".to_string());
        }
        let direction = command.parameters[0].clone();
        if !vec!["north", "south", "east", "west"].contains(&direction.as_str()) {
            Err("Error, direction unknown".to_string())
        } else {
            let player = self.players_state.get(&command.username).unwrap();
            let actual_room = player.get_location_id();
            let Some(next_room_id) = self
                .world_config
                .world
                .locations
                .get(&actual_room)
                .and_then(|room| room.exits.get(direction.as_str()))
                .cloned()
            else {
                return Err("Exit unknown".to_string());
            };
            let Some(next_room_name) = self.map_location_name_id.get(&next_room_id) else {
                return Err("Next room unknown".to_string());
            };
            self.players_state
                .get_mut(&command.username)
                .unwrap()
                .set_location(&next_room_name, &next_room_id);
            let Some(o_next_room) = self.world_config.world.locations.get(&next_room_id) else {
                return Err("Next room unknown".to_string());
            };
            let result = CommandValue::MoveValue(o_next_room.seed.clone());
            Ok(result)
        }
    }
}
