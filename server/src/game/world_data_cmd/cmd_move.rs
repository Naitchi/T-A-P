use super::super::struct_world_data::WorldData;
use crate::game::world_data_cmd::cmd_try_move::can_moove;
use crate::protocol::struct_commands::Command;
use crate::utils::logger::{log, Level};
use rand::Rng;
use serde_json::json;
use shared::protocol::{
    CommandValue, PlayerMoveRoom, ProtocolError, ServerEvent,
};
use shared::tiles_enum::Tile;

impl WorldData {
    pub fn cmd_move(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let direction = command.parameters[0].clone().to_lowercase();
        let (actual_room_id, (x, y)) = {
            let player = self
                .players_state
                .get(&command.username)
                .ok_or(ProtocolError::internal("Err player unknown\n"))?;

            (player.get_location_id(), player.get_coord())
        };

        let actual_room = self.get_location(&actual_room_id)?;
        let next_room_id = actual_room
            .exits
            .get(&direction)
            .ok_or(ProtocolError::NoExit)?;
        let next_room = self.get_location(next_room_id)?;
        let next_room_name = next_room.name.clone();
        let next_room_seed = next_room.seed.clone();
        let longest_line = next_room_seed
            .iter()
            .max_by_key(|line| line.split_whitespace().count())
            .ok_or(ProtocolError::NoExit)?;
        let new_pos: (f32, f32) = match direction.as_str() {
            "south" => (x, 1.0),
            "north" => (x, next_room_seed.len() as f32 - 2.0),
            "east" => (1.0, y),
            "west" => {
                (longest_line.split_whitespace().count() as f32 - 2.0, y)
            }
            _ => unreachable!(),
        };
        let new_pos = avoid_oob(&next_room.map, new_pos);
        let next_room_id_str = String::from(*next_room_id);
        let result = CommandValue::MoveValue(next_room_id_str);
        let mut events = Vec::new();
        events.push(ServerEvent::RoomEnter(PlayerMoveRoom {
            player_name: command.username.clone(),
            from_room: actual_room_id,
            to_room: Some(*next_room_id),
        }));
        events.push(ServerEvent::RoomLeave(PlayerMoveRoom {
            player_name: command.username.clone(),
            from_room: actual_room_id,
            to_room: Some(*next_room_id),
        }));
        let tmp = *next_room_id;
        self.respawn_dead_npcs(&tmp)?;
        let player = self.get_entity_mut(&command.username)?;

        player.set_location(&next_room_name, &tmp);
        player.set_coord(new_pos);
        log(
            Level::Info,
            "player_moved",
            json!({
                "player": command.username,
                "from": actual_room_id,
                "to": tmp,
                "to_name": next_room_name,
            }),
        );
        let evt_update_room = self.update_room(&tmp)?;
        events.push(evt_update_room);

        Ok((result, Some(events)))
    }
}

pub fn avoid_oob(map: &[Vec<Vec<Tile>>], (x, y): (f32, f32)) -> (f32, f32) {
    let mut rng = rand::thread_rng();
    let mut col: f32 = x;
    let mut row: f32 = y;
    while !can_moove(map, (col, row)) {
        col = rng.gen_range(0..map[0].len()) as f32;
        row = rng.gen_range(0..map.len()) as f32;
    }
    (col, row)
}
