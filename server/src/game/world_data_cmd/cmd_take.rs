use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use crate::{game::struct_item::ItemType, protocol::struct_commands::Command};
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_take(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let item_id = command.parameters[0].clone();
        let player: &mut Entity = self.players_state.get_mut(&command.username).unwrap();
        let room: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&player.get_location_id())
            .unwrap();

        let item_key = self
            .dict_items_id_key
            .get(&item_id)
            .ok_or(ProtocolError::internal(
                "Error item not found in dict_item_id_key",
            ))?;
        let item_idx_room = room
            .items
            .iter()
            .position(|i| i.id == *item_key)
            .ok_or(ProtocolError::ItemNotFound)?;
        let item = self
            .items
            .get(&item_id)
            .ok_or(ProtocolError::internal("Error item not found "))?;
        let item_to_add = if let ItemType::Special(_) = item.item_type {
            &item.copy()
        } else {
            room.items.remove(item_idx_room);
            item
        };
        player.add_inventory(item_to_add.clone());
        self.items.insert(item_to_add.id.clone(), item.clone());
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
