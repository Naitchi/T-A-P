use super::super::struct_player::{Direction, Entity};
use crate::game::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use crate::utils::utiles_assets::is_blocking;
use shared::const_def::PLAYER_SPEED;
use shared::protocol::UpdateMovement;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use shared::tiles_enum::Tile;
use std::collections::HashMap;
use std::time::{Duration, Instant};

fn can_moove(map: &Vec<Vec<Vec<Tile>>>, new_pos: (f32, f32)) -> bool {
    let new_col: usize = (new_pos.0.round()) as usize;
    let new_line: usize = (new_pos.1.round()) as usize;
    if new_line >= map.len() || new_col >= map[0].len() {
        return false;
    }
    for tile in map[new_line][new_col].iter() {
        // println!("tile: {:#?}", tile);
        // println!("is_blocking: {}", is_blocking(tile));
        if is_blocking(tile) {
            return false;
        }
    }
    true
}

impl WorldData {
    pub fn cmd_try_move(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        println!("{:#?}", command);
        let result = match command.parameters[0].to_uppercase().as_str() {
            "START" => self.cmd_try_move_start(command),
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
        let movement = player.get_mut_movement().ok_or(ProtocolError::internal(
            "Error try move entity movement None",
        ))?;
        match command.parameters[1].as_str() {
            "N" => movement.direction = Some(Direction::Up),
            "S" => movement.direction = Some(Direction::Down),
            "E" => movement.direction = Some(Direction::Right),
            "W" => movement.direction = Some(Direction::Left),
            "NE" => movement.direction = Some(Direction::UpRight),
            "NW" => movement.direction = Some(Direction::UpLeft),
            "SE" => movement.direction = Some(Direction::DownRight),
            "SW" => movement.direction = Some(Direction::DownLeft),
            _ => return Err(ProtocolError::InvalidArguments),
        }
        let response = "OK TRY_MOVE START".to_string();
        Ok((CommandValue::TryMoveValue(response), None))
    }

    pub fn cmd_try_move_stop(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let player = self.get_entity(&command.username)?;
        let p_in_room = self.get_players_in(&player.get_location_id());
        let player = self.get_entity_mut(&command.username)?;
        let movement = player.get_mut_movement().ok_or(ProtocolError::internal(
            "Error try move entity movement None",
        ))?;
        movement.direction = None;
        let response = "OK TRY_MOVE STOP".to_string();
        let update_mov = UpdateMovement {
            status: false,
            player_name: player.get_name(),
            player_coord: player.get_coord(),
            players_in_room: p_in_room.clone(),
            player_flip: player.get_flip()
        };
        let event = ServerEvent::UpdatePlayerMovement(update_mov);
        Ok((CommandValue::TryMoveValue(response), Some(vec![event])))
    }

    pub fn update_players_movement(
        &mut self,
        delta_time: Duration,
    ) -> Result<Vec<ServerEvent>, ProtocolError> {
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
            // let room = self.get_location(room_id)?;
            // let p_in_room = room.players_name.clone();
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
        // println!("Test debug try move: lst player move {:#?}", lst_mut_player);
        for player in lst_mut_player {
            let movement = player.get_mut_movement().ok_or(ProtocolError::internal(
                "Error trying update player movement with player.movement is None",
            ))?;

            // if movement.last_move.elapsed() < movement.move_cooldown {
            //     continue;
            // }
            movement.last_move = Instant::now();
            let direction = player
                .get_movement()
                .ok_or(ProtocolError::internal(
                    "Error try move player.movement is None",
                ))?
                .direction
                .ok_or(ProtocolError::internal(
                    "Error try move player.movement.direction is None",
                ))?;
            let loc_id = player.get_location_id();
            let loc = self
                .locations_state
                .get(&loc_id)
                .ok_or(ProtocolError::LocationNotFound)?;
            let can_move = WorldData::update_player_coord(player, direction, delta_time, &loc.map)?;
            let p_in_room = players_in
                .get(&player.get_name())
                .ok_or(ProtocolError::internal(
                    "Error during update players movemnet",
                ))?;
            let update_mov = UpdateMovement {
                status: can_move,
                player_name: player.get_name(),
                player_coord: player.get_coord(),
                players_in_room: p_in_room.clone(),
                player_flip: player.get_flip(),
            };
            let event = ServerEvent::UpdatePlayerMovement(update_mov);
            events.push(event);
        }
        Ok(events)
    }

    pub fn update_player_coord(
        player: &mut Entity,
        direction: Direction,
        delta_time: Duration,
        map: &Vec<Vec<Vec<Tile>>>,
    ) -> Result<bool, ProtocolError> {

        let d_time_sec = delta_time.as_secs_f32();
        let new_x: f32;
        let new_y: f32;
        let (x, y) = player.get_coord();
        let diag = 2.0_f32.sqrt() / 2.0;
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
                player.set_flip(false);
                new_x = x + PLAYER_SPEED * d_time_sec * 1.0;
                new_y = y;
            }
            Direction::Left => {
                player.set_flip(true);
                new_x = x + PLAYER_SPEED * d_time_sec * -1.0;
                new_y = y;
            }
            Direction::UpRight => {
                player.set_flip(false);
                new_x = x + (PLAYER_SPEED * d_time_sec * 1.0) * diag;
                new_y = y + (PLAYER_SPEED * d_time_sec * -1.0) * diag;
            }
            Direction::UpLeft => {
                player.set_flip(true);
                new_x = x + (PLAYER_SPEED * d_time_sec * -1.0) * diag;
                new_y = y + (PLAYER_SPEED * d_time_sec * -1.0) * diag;
            }
            Direction::DownRight => {
                player.set_flip(false);
                new_x = x + (PLAYER_SPEED * d_time_sec * 1.0) * diag;
                new_y = y + (PLAYER_SPEED * d_time_sec * 1.0) * diag;
            }
            Direction::DownLeft => {
                player.set_flip(true);
                new_x = x + (PLAYER_SPEED * d_time_sec * -1.0) * diag;
                new_y = y + (PLAYER_SPEED * d_time_sec * 1.0) * diag;
            }
        }
        if can_moove(map, (new_x, new_y)) {
            player.set_coord_x(new_x);
            player.set_coord_y(new_y);
        }
        else {
            let mov = player
                .get_mut_movement()
                .ok_or(ProtocolError::internal("Error player movement is None"))?;
            mov.direction = None;
            return Ok(false)
        }
        Ok(true)
        // let (_, y) = player.get_coord();
        // if can_moove(map, (new_x, y)) {
        // } else {
        //     let mov = player
        //         .get_mut_movement()
        //         .ok_or(ProtocolError::internal("Error player movement is None"))?;
        //     mov.direction = None;
        // }
        // Ok(true)
        // if can_moove(map, (x, new_y)) && can_moove(map, (new_x, y)) {
        //     player.set_coord_x(new_x);
        //     player.set_coord_y(new_y);
        //     Ok(true)
        // }
        // else {
        //     let mov = player
        //         .get_mut_movement()
        //         .ok_or(ProtocolError::internal("Error player movement is None"))?;
        //     mov.direction = None;
        //     Ok(false)
        // }
    }
}
