use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use crate::{
    game::{struct_item::ItemType, struct_world_config::ItemPos},
    protocol::struct_commands::Command,
};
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
        let (item, location_id, (player_x, player_y)) = {
            let player = self.get_entity_mut(&command.username.clone())?;
            if !player.get_inventory().check_in(item_id.clone()) {
                return Err(ProtocolError::ItemNotInInventory);
            }
            let item = player.get_inventory().get_item(item_id.clone())?;
            if let ItemType::Equipement(equipement) = item.item_type.clone() {
                if equipement.equiped {
                    return Err(ProtocolError::ItemInUse);
                }
            }
            let item_removed = player.get_mut_inventory().remove_item(item_id.clone())?;

            (item_removed, player.get_location_id(), player.get_coord())
        };
        let key_item = {
            let key = self
                .dict_items_id_key
                .get(&item.id)
                .ok_or(ProtocolError::internal(
                    "Error dict id_key, key not found by id",
                ))?;
            key.clone()
        };

        self.update_data_item(item.clone());
        let room: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&location_id)
            .unwrap();

        let item_dropped = ItemPos {
            id: key_item,
            x: player_x,
            y: player_y,
        };
        room.items.push(item_dropped);
        let room_id = self
            .map_location_name_id
            .get(&room.name)
            .ok_or(ProtocolError::internal("Err room unknow\n"))?;
        let event_update_room = self.update_room(room_id)?;
        let mut events = Vec::new();
        events.push(event_update_room);
        let event_update_inventory = self.update_inventory(&command.username.clone())?;
        events.push(event_update_inventory);
        return Ok((CommandValue::DropValue(item_id), Some(events)));
    }
}
