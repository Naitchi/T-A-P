use super::super::struct_player::Entity;
use super::super::struct_world_data::WorldData;
use crate::{game::struct_item::ItemType, protocol::struct_commands::Command};
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use uuid::Uuid;

impl WorldData {
    pub fn cmd_take(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let item_id_str = command.parameters[0].clone();
        let item_id = Uuid::parse_str(&item_id_str)
        .map_err(|e|format!("Error during Uuid::parse_str: {}", e))?;
        let item = self.get_item(&item_id)?;
        let player: &mut Entity = self.get_entity_mut(&command.username)?;
        let location_id = &player.get_location_id();
        match item.item_type.clone() {
            ItemType::Special(_) => {
                let to_add = item.clone().copy();
                self.items_state.insert(to_add.id.clone(), to_add.clone());
                player.add_inventory(to_add.id.clone());
            }
            _ => {
                player.add_inventory(item.id.clone());
                let room = self
                .get_mut_location(location_id)?;
                let item_idx = room
                .items
                .iter()
                .position(|i| *i == item_id)
                .ok_or(ProtocolError::ItemNotFound)?;
                room.items.remove(item_idx);
            }
        }
        let mut events = Vec::new();
        let room_id = player.get_location_id().to_owned();
        let player_name = player.get_name();
        let event_update_room = self.update_room(&room_id)?;
        events.push(event_update_room);
        let event_update_inventory = self.update_inventory(&player_name)?;
        events.push(event_update_inventory);
        Ok((CommandValue::TakeValue(item_id.to_string()), Some(events)))
    }
}
