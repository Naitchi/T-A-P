use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{
    CommandValue, PlayerMoveRoom, ProtocolError, ServerEvent,
};

impl WorldData {
    pub fn cmd_move(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let direction = command.parameters[0].clone();
        if !vec!["north", "south", "east", "west"]
            .contains(&direction.as_str())
        {
            Err(ProtocolError::NoExit)
        } else {
            let player = self
                .players_state
                .get(&command.username)
                .ok_or(ProtocolError::internal("Err player unknown\n"))?;
            let actual_room_id = player.get_location_key();
            let Some(next_room_id) = self
                .world_config
                .world
                .locations
                .get(&actual_room_id)
                .and_then(|room| room.exits.get(direction.as_str()))
                .cloned()
            else {
                return Err(ProtocolError::NoExit);
            };
            let actual_room_name = &self
                .world_config
                .world
                .locations
                .get(&actual_room_id)
                .ok_or(ProtocolError::internal(&format!(
                    "Err actual room not found id={}\n",
                    actual_room_id
                )))?
                .name;
            let next_room_name = &self
                .world_config
                .world
                .locations
                .get(&next_room_id)
                .ok_or(ProtocolError::internal(&format!(
                    "Err next room not found id={}",
                    next_room_id
                )))?
                .name;

            // let actual_room_name = self.map_location_name_id
            // .get(&actual_room_id)
            // .ok_or("Err actual room name unknown".to_string())?;
            // let next_room_name = self.map_location_name_id
            // .get(&next_room_id)
            // .ok_or("Next room unknown".to_string())?;
            self.players_state
                .get_mut(&command.username)
                .unwrap()
                .set_location(&next_room_name, &next_room_id);
            // let Some(o_next_room) = self.world_config.world.locations.get(&next_room_id) else {
            //     return Err("Next room unknown".to_string());
            // };
            let result = CommandValue::MoveValue(next_room_id.clone());
            let mut events = Vec::new();
            events.push(ServerEvent::RoomEnter(PlayerMoveRoom {
                player_name: command.username.clone(),
                from_room: actual_room_name.clone(),
                to_room: next_room_name.to_string(),
            }));
            let evt_update_room = self.update_room(&next_room_id)?;
            events.push(ServerEvent::RoomLeave(PlayerMoveRoom {
                player_name: command.username.clone(),
                from_room: actual_room_name.clone(),
                to_room: next_room_name.to_string(),
            }));
            events.push(evt_update_room);
            Ok((result, Some(events)))
        }
    }
}
