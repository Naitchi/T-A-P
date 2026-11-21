use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use crate::game::struct_location::Location;
use crate::{game::struct_item::ItemType, protocol::struct_commands::Command};
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use yaml_serde::to_writer;

impl WorldData {
    pub fn cmd_take(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let item_id = command.parameters[0].clone();
        let item = self
            .items
            .get(&item_id)
            .ok_or(ProtocolError::internal("Error item not found "))?;

        let player: &mut Entity = self.players_state.get_mut(&command.username).unwrap();
        let location_id = &player.get_location_id();
        match item.item_type.clone() {
            ItemType::Special(_) => {
                let to_add = item.clone().copy();
                self.items.insert(to_add.id.clone(), to_add.clone());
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
        // let item_to_add = if let ItemType::Special(_) = item.item_type {
        //     &item.copy()
        // } else {
        //     let room = self.get_mut_location(&player.get_location_id())?;
        //     let item_idx_room = room
        //         .items
        //         .iter()
        //         .position(|i| *i == item_id)
        //         .ok_or(ProtocolError::ItemNotFound)?;
        //     room.items.remove(item_idx_room);
        //     item
        // };
        // let room: &mut LocationConfig = self
        //     .world_config
        //     .world
        //     .locations
        //     .get_mut(&player.get_location_id())
        //     .unwrap();

        // let item_key = self
        //     .dict_items_id_key
        //     .get(&item_id)
        //     .ok_or(ProtocolError::internal(
        //         "Error item not found in dict_item_id_key",
        //     ))?;

        // player.add_inventory(item_to_add.clone());
        // self.items.insert(item_to_add.id.clone(), item.clone());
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
