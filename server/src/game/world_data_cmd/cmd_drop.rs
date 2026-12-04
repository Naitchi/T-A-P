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
        item_id: Uuid,
    ) -> Result<(&mut Entity, &mut Location, &mut Item), ProtocolError> {
        let WorldData {
            players_state,
            locations_state,
            items_state,
            ..
        } = self;
        let item_mut = items_state
            .get_mut(&item_id)
            .ok_or(ProtocolError::ItemNotFound)?;
        let player = players_state
            .get_mut(player_name)
            .ok_or(ProtocolError::PlayerNotFound)?;

        let location_id = player.get_location_id();
        let location = locations_state
            .get_mut(&location_id)
            .ok_or(ProtocolError::LocationNotFound)?;

        Ok((player, location, item_mut))
    }

    pub fn cmd_drop(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let player_name = command.username.clone();
        let item_id = Uuid::parse_str(&command.parameters[0])
            .map_err(|_| ProtocolError::InvalidArguments)?;

        let (mut_player, mut_location, item_mut) = {
            let player = self.get_entity(&player_name)?;
            if !player.get_inventory().check_in(item_id.clone()) {
                return Err(ProtocolError::ItemNotInInventory);
            };
            let item = self.get_item(&item_id)?;
            if let ItemType::Equipement(equipement) = item.item_type.clone() {
                if equipement.equiped {
                    return Err(ProtocolError::ItemInUse);
                }
            }
            let data = self.get_mut_cmd_drop(&player_name, item_id)?;
            data
        };
        let _ = mut_player
            .get_mut_inventory()
            .remove_item(item_id.clone())?;
        mut_location.items.push(item_id.clone());
        item_mut.pos = mut_player.get_coord();
        let location_id = mut_location.id.clone();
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
        return Ok((
            CommandValue::DropValue(item_id.to_string()),
            Some(events),
        ));
    }
}
