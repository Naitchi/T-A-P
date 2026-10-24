use std::f32::consts::E;

use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use shared::protocol::{CommandValue, ServerEvent};
use crate::protocol::struct_commands::Command;

impl WorldData {
    pub fn cmd_drop(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), String> {
        if command.parameters.len() != 1 {
            return Ok((CommandValue::GameError("Invalid argument for command TAKE".to_string()), None));
        }
        let object = command.parameters[0].clone();
        let player: &mut Entity = self.players_state.get_mut(&command.username).unwrap();
        let player_name = player.get_name();
        let room: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&player.get_location_id())
            .unwrap();
        let droped_item = player.drop_inventory(object.clone())?;
        room.items.push(droped_item.id);
        let room_id = self.map_location_name_id.get(&room.name).ok_or("Err room unknow\n")?;
        let event_update_room = self.update_room(room_id);
        let mut events = Vec::new();
        if event_update_room.is_ok() {
            events.push(event_update_room.unwrap());
        }
        let event_update_inventory = self.update_inventory(&player_name);
        if event_update_inventory.is_ok() {
            events.push(event_update_inventory.unwrap());
        }
        return Ok((CommandValue::DropValue(object), Some(events)));
    }
}
