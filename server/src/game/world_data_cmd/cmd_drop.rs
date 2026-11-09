use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_drop(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let item_id = command.parameters[0].clone();
        let player: &mut Entity =
            self.players_state.get_mut(&command.username).unwrap();
        let player_name = player.get_name();
        let room: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&player.get_location_key())
            .unwrap();

        let _ = player.drop_inventory(item_id.clone())?;
        let key_item = self
            .items
            .iter()
            .find(|(_, item)| item_id == item.id)
            .map(|(key, _)| key)
            .ok_or(ProtocolError::internal(&format!(
                "Err key not found for item_id={}",
                item_id
            )))?;
        room.items.push(key_item.clone());
        let room_id = self
            .map_location_name_id
            .get(&room.name)
            .ok_or(ProtocolError::internal("Err room unknow\n"))?;
        let event_update_room = self.update_room(room_id);
        let mut events = Vec::new();
        if event_update_room.is_ok() {
            events.push(event_update_room.unwrap());
        }
        let event_update_inventory = self.update_inventory(&player_name);
        if event_update_inventory.is_ok() {
            events.push(event_update_inventory.unwrap());
        }
        return Ok((CommandValue::DropValue(item_id), Some(events)));
    }
}
