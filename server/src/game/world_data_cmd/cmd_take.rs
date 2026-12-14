use std::collections::HashMap;

use super::super::struct_player::Entity;
use super::super::struct_world_data::WorldData;
use crate::{
    game::{
        struct_item::{Item, ItemType},
        struct_location::Location,
    },
    protocol::struct_commands::Command,
    utils::logger::{log, Level},
};
use serde_json::json;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use uuid::Uuid;

impl WorldData {
    pub fn cmd_take(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let item_id_str = command.parameters.join(" ");
        let player: &Entity = self.get_entity(&command.username)?;
        let location_id = &player.get_location_id();
        let (player, location, items_state) =
            self.get_mut_cmd_take(&command.username, location_id)?;
        let item: &Item = items_state
            .iter()
            .find(|(_, item)| item.name.to_lowercase() == item_id_str.to_lowercase() && location.items.contains(&item.id))
            .map(|(_, item)| item)
            .or_else(|| {
                Uuid::parse_str(&item_id_str)
                    .map_err(|e| ProtocolError::internal(&format!("Error during Uuid::parse_str: {}", e)))
                    .ok()
                    .and_then(|uuid| items_state.get(&uuid))
            })
            .ok_or(ProtocolError::ItemNotFound)?;
        let item_name = item.name.clone();
        let item_id = item.id;
        if !location.items.contains(&item_id) {
            return Err(ProtocolError::ItemNotFound)
        }
        match item.item_type.clone() {
            ItemType::Special(_) => {
                let to_add = item.clone().copy();
                items_state.insert(to_add.id, to_add.clone());
                player.add_inventory(to_add.id);
            }
            _ => {
                player.add_inventory(item.id);
                let room = location;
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
        log(
            Level::Info,
            "item_taken",
            json!({ "player": player_name, "item": item_id, "name": item_name, "room": room_id }),
        );
        let event_update_room = self.update_room(&room_id)?;
        events.push(event_update_room);
        let event_update_inventory = self.update_inventory(&player_name)?;
        events.push(event_update_inventory);
        Ok((CommandValue::TakeValue(item_id.to_string()), Some(events)))
    }

    fn get_mut_cmd_take(
        &mut self,
        player_name: &str,
        location_id: &Uuid,
    ) -> Result<(&mut Entity, &mut Location, &mut HashMap<Uuid, Item>), ProtocolError> {
        let WorldData {
            players_state,
            locations_state,
            items_state,
            ..
        } = self;
        let player = players_state
            .get_mut(player_name)
            .ok_or(ProtocolError::PlayerNotFound)?;
        let location = locations_state
            .get_mut(location_id)
            .ok_or(ProtocolError::LocationNotFound)?;
        Ok((player, location, items_state))
    }
}
