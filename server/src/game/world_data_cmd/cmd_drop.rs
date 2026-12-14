use super::super::struct_world_data::WorldData;
use crate::game::struct_item::Item;
use crate::game::struct_location::Location;
use crate::game::struct_player::Entity;
use crate::{
    game::struct_item::ItemType,
    protocol::struct_commands::Command,
    utils::logger::{log, Level},
};
use serde_json::json;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use uuid::Uuid;

impl WorldData {
    pub fn get_mut_cmd_drop(
        &mut self,
        player_name: &str,
        item_id: String,
    ) -> Result<(&mut Entity, &mut Location, &mut Item), ProtocolError> {
        let WorldData {
            players_state,
            locations_state,
            items_state,
            ..
        } = self;
        let player = players_state
            .get_mut(player_name)
            .ok_or(ProtocolError::PlayerNotFound)?;
        let item_key = items_state
            .iter()
            .find(|(_, item)| {
                item.name.to_lowercase() == item_id.to_lowercase()
                    && player.get_inventory().items.contains(&item.id)
            })
            .map(|(key, _)| *key)
            .or_else(|| Uuid::parse_str(&item_id).ok())
            .ok_or(ProtocolError::ItemNotInInventory)?;

        let item = items_state
            .get_mut(&item_key)
            .ok_or(ProtocolError::ItemNotFound)?;
        let location_id = player.get_location_id();
        let location = locations_state
            .get_mut(&location_id)
            .ok_or(ProtocolError::LocationNotFound)?;

        Ok((player, location, item))
    }

    pub fn cmd_drop(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let player_name = command.username.clone();
        let item_id_str = command.parameters.join(" ");

        let (mut_player, mut_location, item_mut) = {
            let data = self.get_mut_cmd_drop(&player_name, item_id_str)?;
            data
        };
        if let ItemType::Equipement(equipement) = item_mut.item_type.clone() {
            if equipement.equiped {
                return Err(ProtocolError::ItemInUse);
            }
        }
        if let ItemType::Special(_) = item_mut.item_type.clone() {
            return Err(ProtocolError::InvalidArguments);
        }
        let item_id: Uuid = item_mut.id;
        let _ = mut_player.get_mut_inventory().remove_item(item_id)?;
        mut_location.items.push(item_id);
        item_mut.pos = mut_player.get_coord();
        let location_id = mut_location.id;
        log(
            Level::Info,
            "item_dropped",
            json!({ "player": player_name, "item": item_id, "name": item_mut.name, "room": location_id }),
        );
        let event_update_room = self.update_room(&location_id)?;
        let mut events = Vec::new();
        events.push(event_update_room);
        let event_update_inventory =
            self.update_inventory(&command.username.clone())?;
        events.push(event_update_inventory);
        Ok((CommandValue::DropValue(item_id.to_string()), Some(events)))
    }
}
