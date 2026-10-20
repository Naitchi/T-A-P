use crate::protocol::struct_commands::Command;
use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use shared::protocol::{CommandValue, ServerEvent};

impl WorldData {
    pub fn cmd_take(
        &mut self,
        command: &mut Command
    ) -> Result<(CommandValue, Option<ServerEvent>), String> {
        if command.parameters.len() != 1 {
            return Err("Invalid argument for command TAKE".to_string());
        }
        let object = command.parameters[0].clone();
        let player: &mut Entity = self.players_state.get_mut(&command.username).unwrap();
        let room: &mut LocationConfig = self
            .world_config
            .world
            .locations
            .get_mut(&player.get_location_id())
            .unwrap();
        let mut index_item = -1;
        for (index, item) in room.items.iter().enumerate() {
            if *item == object {
                index_item = index as i32;
            }
        }
        if index_item == -1 {
            let text = format!("{} not available in room", object);
            return Err(text);
        }
        let Some(item_definition) = self.world_config.items.get(&object) else {
            let text = format!("{} not a valid item", object);
            return Err(text);
        };
        if !item_definition.obtainable {
            let text = format!("{} is not obtainable", object);
            return Err(text);
        };
        player.add_inventory(item_definition.cost, object.clone());
        room.items.remove(index_item as usize);
        return Ok((CommandValue::TakeValue(object), None));
    }
}
