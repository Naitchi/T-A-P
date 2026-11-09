use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use crate::game::{struct_world_data::WorldData, trait_view::View};
use crate::protocol::struct_commands::{Command, CommandType};
use crate::utils::utiles_assets::fill_walls;
use crate::utils::utiles_assets::is_blocking;
use shared::protocol::{CommandValue, ProtocolError, Room, ServerEvent};
use shared::tiles_enum::Tile;
use std::vec;
fn can_moove(player: &Entity, map: &Vec<Vec<Vec<Tile>>>, movement: &str) -> bool {
    // checks if the player tries to moove in a blocked area
    let deplacement: (f32, f32) = match movement {
        "N" => (0.0, -0.1),
        "S" => (0.0, 0.1),
        "E" => (0.1, 0.0),
        "W" => (-0.1, 0.0),
        _ => (0.0, 0.0),
    };
    let (x, y) = player.get_coord();
    let (x1, y1) = deplacement;
    let new_col: usize = ((x + x1).round()) as usize;
    let new_line: usize = ((y + y1).round()) as usize;
    for tile in map[new_line][new_col].iter() {
        if !is_blocking(tile) {
            return false;
        }
        return true;
    }
    true
}
impl WorldData {
    pub fn cmd_try_move(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let direction = command.parameters[0].clone();
        println!("test {}", direction);
        let player = self
            .players_state
            .get(&command.username)
            .ok_or(ProtocolError::internal("Err player unknown\n"))?
            .clone();
        let (mut move_x, mut move_y) = (0.0, 0.0);
        let (x, y) = player.get_coord();
        match direction.as_str() {
            "N" => move_y = -0.1,
            "S" => move_y = 0.1,
            "E" => move_x = 0.1,
            "W" => move_x = -0.1,
            _ => (),
        }
        let room_id = &player.get_location_id();
        let location = self
            .world_config
            .world
            .locations
            .get(room_id)
            .ok_or(ProtocolError::internal("Err location unknown\n"))?;
        let walls = fill_walls(&location.seed);
        let (new_x, new_y) = (move_x + x, move_y + y);
        if !can_moove(&player, &walls, &direction) {
            let player_mut = self
                .players_state
                .get_mut(&command.username)
                .ok_or(ProtocolError::internal("Err player unknown\n"))?;

            player_mut.set_coord((new_x, new_y));
        }

        let player = self
            .players_state
            .get(&command.username)
            .ok_or(ProtocolError::internal("Err player unknown\n"))?;

        let (x, y) = player.get_coord();

        Ok((CommandValue::TryMoveValue((x, y)), None))
    }
}
