use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use crate::{
    game::{struct_item::ItemType, struct_world_config::ItemPos},
    protocol::struct_commands::Command,
    utils::utiles_assets::activate_tile,
};
use shared::{
    protocol::{CommandValue, ProtocolError, ServerEvent},
    tiles_enum::Tile,
};

impl WorldData {
    pub fn cmd_open(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        println!("{:#?}", command);
        if command.parameters.len() != 2 {
            return Err(ProtocolError::InvalidArguments);
        }
        let row = match command.parameters[0].parse::<usize>() {
            Ok(n) => n,
            Err(e) => return Err(ProtocolError::InvalidArguments),
        };
        let line = match command.parameters[1].parse::<usize>() {
            Ok(n) => n,
            Err(e) => return Err(ProtocolError::InvalidArguments),
        };
        let location_id = {
            let player = self.get_entity_mut(&command.username.clone())?;
            player.get_location_id()
        };
        let location: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&location_id)
            .unwrap();
        let mut new_cell = vec![];
        println!("{}   {}", location.map.len(), location.map[0].len());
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
        let event_update_room = self.update_room(&location_id)?;
        let mut events = Vec::new();
        events.push(event_update_room);
        return Ok((CommandValue::OpenValue, Some(events)));
    }
}
