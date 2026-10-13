use super::super::struct_world_data::WorldData;
use shared::protocol::CommandValue;

impl WorldData {

    pub fn cmd_move (&mut self, username: String, parameters: Vec<String>) -> Result<CommandValue, String> {
        if parameters.len() != 1 {
            return Err("Invalid argument for command MOVE".to_string())
        }
        let direction = parameters[0].clone();
        if !vec!["north","south","east","west"].contains(&direction.as_str()) {
            Err("Error, direction unknown".to_string())
        }
        else {
            let actual_room =
                self.players_state.get(&username).unwrap().get_location();
            let actual_room_id =
                self.map_location_name_id.get(&actual_room).unwrap();

            let Some(next_room) = self.world_config.world.locations
            .get(actual_room_id)
            .and_then(|room| room.exits.get(direction.as_str()))
            .cloned()
            else {
                return Err("Exit unknown".to_string())
            };
            let Some(next_room_id) = self.map_location_name_id.get(&next_room)
            else{
                return Err("Next room unknown".to_string())
            };
            self.players_state.get_mut(&username).unwrap().set_location(&next_room);
            let Some(o_next_room) =
            self.world_config.world.locations.get(next_room_id)
            else {
                return Err("Next room unknown".to_string())
            };
            let result = CommandValue::MoveValue(o_next_room.seed.clone());
            Ok(result)
        }
    } 
}