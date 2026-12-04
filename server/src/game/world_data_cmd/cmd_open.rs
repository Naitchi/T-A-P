use super::super::struct_world_data::WorldData;
use crate::game::struct_location::Location;
use crate::{
    protocol::struct_commands::Command,
    utils::logger::{log, Level},
    utils::utiles_assets::activate_tile,
};
use serde_json::json;
use shared::{
    protocol::{CommandValue, ProtocolError, ServerEvent},
    tiles_enum::Tile,
};

impl WorldData {
    pub fn cmd_open(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 2 {
            return Err(ProtocolError::InvalidArguments);
        }
        let row = match command.parameters[0].parse::<usize>() {
            Ok(n) => n,
            Err(_) => return Err(ProtocolError::InvalidArguments),
        };
        let line = match command.parameters[1].parse::<usize>() {
            Ok(n) => n,
            Err(_) => return Err(ProtocolError::InvalidArguments),
        };
        let location_id = {
            let player = self.get_entity_mut(&command.username.clone())?;
            player.get_location_id()
        };
        let location: &mut Location = self.get_mut_location(&location_id)?;
        let mut new_cell = vec![];
        if location.map.len() <= 0 || location.map.len() <= line {
            return Err(ProtocolError::InvalidArguments);
        }
        if location.map[0].len() <= 0 || location.map[0].len() <= row {
            return Err(ProtocolError::InvalidArguments);
        }
        for tile in location.map[line][row].iter() {
            let activated = activate_tile(&tile);
            if activated != Tile::Void {
                new_cell.push(activated);
            } else {
                new_cell.push(tile.clone())
            }
        }
        location.map[line][row] = new_cell;
        log(
            Level::Info,
            "tile_opened",
            json!({ "player": command.username, "room": location_id, "row": row, "line": line }),
        );
        let event_update_room = self.update_room(&location_id)?;
        let mut events = Vec::new();
        events.push(event_update_room);
        return Ok((CommandValue::OpenValue, Some(events)));
    }
}
