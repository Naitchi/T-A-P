use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ServerEvent};


// TODO cmd => TAKE <item_id>
// move struct item from room to inventory
impl WorldData {
    pub fn cmd_take(&mut self, command: &mut Command) -> Result<(CommandValue, Option<Vec<ServerEvent>>) , String> {
        if command.parameters.len() != 1 {
            return Err("Invalid argument for command TAKE".to_string());
        }
        let item_id = command.parameters[0].clone();
        let player: &mut Entity = self.players_state.get_mut(&command.username).unwrap();
        let room: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&player.get_location_id())
            .unwrap();
        let item_idx_room = room
        .items
        .iter()
        .position(|i| i.id == item_id)
        .ok_or("Err item not found in room\n".to_string())?;
        room.items.remove(item_idx_room);
        // player.add_inventory(item_id.to_string());
        let item = self
        .world_config.items
        .get(&item_id)
        .ok_or(format!("Err item not found with id: {}\n", item_id))?;
        player.add_inventory(item.clone());
        let mut events = Vec::new();
        let room_id = player.get_location_id().to_owned();
        let player_name = player.get_name();
        let event_update_room = self.update_room(&room_id)?;
        events.push(event_update_room);
        let event_update_inventory = self.update_inventory(&player_name)?;
        events.push(event_update_inventory);
        return Ok((CommandValue::TakeValue(format!("OK taken={}\n",item_id.to_string())), Some(events)));
    }
}