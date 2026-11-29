use std::collections::HashMap;
use std::time::{Duration, Instant};
use super::super::struct_player::{Entity, Direction};
use crate::game::struct_player::EntityMovement;
use crate::game::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use crate::utils::utiles_assets::fill_walls;
use crate::utils::utiles_assets::is_blocking;
use shared::protocol::ServerEvent::UpdatePlayerMovement;
use shared::protocol::UpdateMovement;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use shared::tiles_enum::Tile;
use shared::const_def::PLAYER_SPEED;

fn can_moove(player: &Entity, map: &Vec<Vec<Vec<Tile>>>, new_pos: (f32, f32)) -> bool {
    // checks if the player tries to moove in a blocked area
    // let deplacement: (f32, f32) = match movement {
    //     "N" => (0.0, -0.1),
    //     "S" => (0.0, 0.1),
    //     "E" => (0.1, 0.0),
    //     "W" => (-0.1, 0.0),
    //     _ => (0.0, 0.0),
    // };
    // let (x, y) = player.get_coord();
    // let (x1, y1) = deplacement;
    // let new_col: usize = ((x + x1).round()) as usize;
    // let new_line: usize = ((y + y1).round()) as usize;
    let new_col: usize = (new_pos.0.round()) as usize;
    let new_line: usize = (new_pos.1.round()) as usize;
    if new_line >= map.len() || new_col >= map[0].len() {
        return true;
    }
    for tile in map[new_line][new_col].iter() {
        if is_blocking(tile) {
            return false;
        }
    }
    true
}

impl  WorldData {
    pub fn cmd_try_move(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {

        let result = match  command.parameters[0].to_uppercase().as_str() {
            "START"  => self.cmd_try_move_start(command),
            "STOP" => self.cmd_try_move_stop(command),
            _ => return Err(ProtocolError::InvalidArguments),
        };
        result
    }

    pub fn cmd_try_move_start(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let player = self.get_entity_mut(&command.username)?;
        let movement = player.get_mut_movement()
        .ok_or(ProtocolError::internal("Error try move entity movement None"))?;
        match command.parameters[1].as_str() {
            "N" => movement.direction = Some(Direction::Up),
            "S" => movement.direction = Some(Direction::Down),
            "E" => movement.direction = Some(Direction::Right),
            "W" => movement.direction = Some(Direction::Left),
            _ => return Err(ProtocolError::InvalidArguments),
        }
        let response = "OK TRY_MOVE START".to_string();
        Ok((CommandValue::TryMoveValue(response), None))
    }

    pub fn cmd_try_move_stop(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let player = self.get_entity_mut(&command.username)?;
        let movement = player.get_mut_movement()
        .ok_or(ProtocolError::internal("Error try move entity movement None"))?;
        movement.direction = None;
        let response = "OK TRY_MOVE STOP".to_string();
        Ok((CommandValue::TryMoveValue(response), None))
    }

    pub fn update_players_movement(&mut self, delta_time: Duration) -> Result<Vec<ServerEvent>, ProtocolError>{
        let mut players_in = HashMap::new();
        let lst_player: Vec<&Entity> = self
            .players_state
            .iter()
            .filter_map(|(_, entity)| {
                let is_moving = entity
                    .get_movement()
                    .as_ref()
                    .is_some_and(|movement| movement.direction.is_some());

                if is_moving {
                    Some(entity)
                } else {
                    None
                }
            })
            .collect();
        for p in lst_player {
            let p_name = p.get_name();
            let room_id = &p.get_location_id();
            let p_in_room = self.get_players_in(room_id);
            players_in.insert(p_name, p_in_room);
        }

        let lst_mut_player: Vec<&mut Entity> = self
            .players_state
            .iter_mut()
            .filter_map(|(_, entity)| {
                let is_moving = entity
                    .get_movement()
                    .as_ref()
                    .is_some_and(|movement| movement.direction.is_some());

                if is_moving {
                    Some(entity)
                } else {
                    None
                }
            })
            .collect();
        let mut events = Vec::new();
        for player in lst_mut_player {
            let movement = player.get_mut_movement()
            .ok_or(ProtocolError::internal("Error trying update player movement with player.movement None"))?;
            // let Some(direction) = movement.direction else {
            //     return;
            // };

            if movement.last_move.elapsed() < movement.move_cooldown {
                continue;
            }
            movement.last_move = Instant::now();
            let direction = player.get_movement()
            .ok_or(ProtocolError::internal("Error try move player.movement is None"))?
            .direction.ok_or(ProtocolError::internal("Error try move player.movement.direction is None"))?;
            let loc_id = player.get_location_id();
            let loc = self.locations_state
                .get(&loc_id)
                .ok_or(ProtocolError::LocationNotFound)?;
            let map = fill_walls(&loc.seed.clone());
            let _ = WorldData::update_player_coord(player, direction, delta_time, &map);
            let p_in_room = players_in.get(&player.get_name())
            .ok_or(ProtocolError::internal("Error during update players movemnet"))?;
            let update_mov = UpdateMovement {
                player_name: player.get_name(),
                player_coord: player.get_coord(),
                players_in_room: p_in_room.clone(),
            };
            let event = ServerEvent::UpdatePlayerMovement(update_mov);
            events.push(event);
        }
        Ok(events)

    }

    pub fn update_player_coord(player: &mut Entity, direction: Direction, delta_time: Duration, map: &Vec<Vec<Vec<Tile>>>) -> Result<(), ProtocolError>{
        let d_time_sec = delta_time.as_secs_f32();
        let new_x: f32;
        let new_y: f32;
        let (x, y) = player.get_coord();
            match direction {
                Direction::Up => {
                    new_y = y + PLAYER_SPEED * d_time_sec * -1.0;
                    new_x = x;

                }
                Direction::Down => {
                    new_y = y + PLAYER_SPEED * d_time_sec * 1.0;
                    new_x = x;
                }
                Direction::Right => {
                    new_x = x + PLAYER_SPEED * d_time_sec * 1.0;
                    new_y = y;
                }
                Direction::Left => {
                    new_x = x + PLAYER_SPEED * d_time_sec * -1.0;
                    new_y = y;
                }
            }
        
        if can_moove(player, map, (new_x, new_y)) {
            player.set_coord((new_x, new_y));
        }
        else {
            let mov = player.get_mut_movement()
            .ok_or(ProtocolError::internal("Error player movement is None"))?;
            mov.direction = None;
        }
        Ok(())
    }


}

// impl WorldData {
//     pub fn cmd_try_move(
//         &mut self,
//         command: &mut Command,
//     ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
//         if command.parameters.len() != 1 {
//             return Err(ProtocolError::InvalidArguments);
//         }
//         let direction = command.parameters[0].clone();
//         let player = self.get_entity(&command.username)?;
//         let (mut move_x, mut move_y) = (0.0, 0.0);
//         let (x, y) = player.get_coord();
//         match direction.as_str() {
//             "N" => move_y = -0.1,
//             "S" => move_y = 0.1,
//             "E" => move_x = 0.1,
//             "W" => move_x = -0.1,
//             _ => (),
//         }
//         let room_id = &player.get_location_id();
//         let location = self.get_location(room_id)?;
//         let walls = fill_walls(&location.seed);
//         let (new_x, new_y) = (move_x + x, move_y + y);
//         if can_moove(&player, &walls, &direction) {
//             let player_mut = self.get_entity_mut(&command.username)?;

//             player_mut.set_coord((new_x, new_y));
//         }

//         Ok((CommandValue::TryMoveValue((new_x, new_y)), None))
//     }
// }
