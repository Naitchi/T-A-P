use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, PlayerMoveRoom, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_move(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let direction = command.parameters[0].clone();
        if !["north", "south", "east", "west"].contains(&direction.as_str()) {
            return Err(ProtocolError::NoExit);
        }
        let (actual_room_id, (x, y)) = {
            let player = self
                .players_state
                .get(&command.username)
                .ok_or(ProtocolError::internal("Err player unknown\n"))?;

            (player.get_location_id(), player.get_coord())
        };
        let next_room_id = self
            .world_config
            .world
            .locations
            .get(&actual_room_id)
            .and_then(|room| room.exits.get(direction.as_str()))
            .cloned()
            .ok_or(ProtocolError::NoExit)?;
        let actual_room = self
            .world_config
            .world
            .locations
            .get(&actual_room_id)
            .ok_or(ProtocolError::internal("Actual room not found"))?;
        let actual_room_name = actual_room.name.clone();
        let next_room = self
            .world_config
            .world
            .locations
            .get(&next_room_id)
            .ok_or(ProtocolError::internal("Next room not found"))?;
        let next_room_name = next_room.name.clone();
        let next_room_seed = next_room.seed.clone();
        let longest_line = next_room_seed
            .iter()
            .max_by_key(|line| line.split_whitespace().count())
            .ok_or(ProtocolError::NoExit)?;
        let new_pos: (f32, f32) = match direction.as_str() {
            "south" => (x, 1.0),
            "north" => (x, next_room_seed.len() as f32 - 1.0),
            "east" => (1.0, y),
            "west" => (longest_line.split_whitespace().count() as f32 - 1.0, y),
            _ => unreachable!(),
        };
        self.respawn_dead_npcs(&next_room_id);
        {
            let player = self
                .players_state
                .get_mut(&command.username)
                .ok_or(ProtocolError::internal("Err player unknown\n"))?;

            player.set_location(&next_room_name, &next_room_id);
            player.set_coord(new_pos);
            println!("{:#?}", new_pos);
        }
        let result = CommandValue::MoveValue(next_room_id.clone());
        let mut events = Vec::new();
        events.push(ServerEvent::RoomEnter(PlayerMoveRoom {
            player_name: command.username.clone(),
            from_room: actual_room_name.clone(),
            to_room: next_room_name.clone(),
        }));
        let evt_update_room = self.update_room(&next_room_id)?;
        events.push(ServerEvent::RoomLeave(PlayerMoveRoom {
            player_name: command.username.clone(),
            from_room: actual_room_name,
            to_room: next_room_name,
        }));
        events.push(evt_update_room);
        Ok((result, Some(events)))
    }
}
