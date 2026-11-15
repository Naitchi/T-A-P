use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

// TODO verifier si l'item est un equipement et si il est equiped
// a voir si on return err equipement is equiped 
// ou si on retire l'equipement puis on le drop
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
        if !player.get_inventory().check_in(item_id.clone()) {
            return  Err(ProtocolError::ItemNotInInventory);
        }
        let player_name = player.get_name();
        let room: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&player.get_location_id())
            .unwrap();

        let item = player.drop_inventory(item_id.clone())?;
        let key_item = self.dict_items_id_key.get(&item.id)
        .ok_or(ProtocolError::internal("Error dict id_key, key not found by id"))?;
        room.items.push(key_item.clone());
        let room_id = self
            .map_location_name_id
            .get(&room.name)
            .ok_or(ProtocolError::internal("Err room unknow\n"))?;
        let event_update_room = self.update_room(room_id)?;
        let mut events = Vec::new();
        events.push(event_update_room);
        let event_update_inventory = self.update_inventory(&player_name)?;
        events.push(event_update_inventory);
        return Ok((CommandValue::DropValue(item_id), Some(events)));
    }
}
