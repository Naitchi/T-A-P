use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use crate::{game::struct_item::ItemType, protocol::struct_commands::Command};
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

// TODO cmd => TAKE <item_id>
// move struct item from room to inventory
impl WorldData {
    pub fn cmd_take(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let item_id = command.parameters[0].clone();
        let player: &mut Entity =
            self.players_state.get_mut(&command.username).unwrap();
        let room: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&player.get_location_id())
            .unwrap();

        let item_key = self.dict_items_id_key.get(&item_id)
        .ok_or(ProtocolError::internal("Error item not found in dict_item_id_key"))?;
        let item_idx_room = room
        .items
        .iter()
        .position(|i| i == item_key)
        .ok_or(ProtocolError::ItemNotFound)?;

        // TODO ne pas remove les items de quete pour laisser les autres joueurs faire la quete
        // Creer un copie dans l'inventaire du joueur a la place avec un id different
        // let mut item = self.items.get(&item_id)
        // .ok_or(ProtocolError::ItemNotFound)?;
        let item = self.dict_items_by_id.get(&item_id).ok_or(
            ProtocolError::internal(&format!(
                "Err item not found with id: {}\n",
                item_id
            )),
        )?;
        let item_to_add = if let ItemType::Special(_) = item.item_type {
            &item.copy()
        } else {
            room.items.remove(item_idx_room);
            item
        };
        // if let ItemType::Special(_) = item.item_type.clone() {
        //     item = &item.copy();
        // }
        // else {
        //     room.items.remove(item_idx_room);
        // }


        player.add_inventory(item_to_add.clone());
        let mut events = Vec::new();
        let room_id = player.get_location_id().to_owned();
        let player_name = player.get_name();
        let event_update_room = self.update_room(&room_id)?;
        events.push(event_update_room);
        let event_update_inventory = self.update_inventory(&player_name)?;
        events.push(event_update_inventory);
        return Ok((
            CommandValue::TakeValue(item_id.to_string()),
            Some(events),
        ));
    }
}
