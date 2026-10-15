use super::super::struct_player::Entity;
use super::super::struct_world_config::LocationConfig;
use super::super::struct_world_data::WorldData;
use shared::protocol::CommandValue::{self, Success};
use crate::protocol::struct_commands::Command;

impl WorldData {
    pub fn cmd_group(
        &mut self,
        command: &Command
    ) -> Result<CommandValue, String> {
        if command.parameters.len() < 2 || command.parameters.len() > 3 {
            return Err("Invalid argument for command GROUP".to_string());
        }
        let result = match command.parameters[1].as_str() {
            "CREATE" => self.cmd_group_create(command),
            _ => Err("Error command unknown ".to_string())
        };
        return Ok(CommandValue::Success)
        // let object = command.parameters[0].clone();
        // let player: &mut Entity = self.players_state.get_mut(&command.username).unwrap();
        // let room: &mut LocationConfig = self
        //     .world_config
        //     .world
        //     .locations
        //     .get_mut(&player.get_location_id())
        //     .unwrap();
        // player.drop_inventory(object.clone());
        // room.items.push(object);
        // return Ok(CommandValue::Success);
    }

    fn cmd_group_create(
        &mut self,
        command: &Command
    ) -> Result<CommandValue, String> {
        if command.parameters.len() != 3 {
            return Err("Invalid argument for command GROUP CREATE".to_string());
        }
        let group_name = command.parameters[2].clone();
        if self.lst_group.keys().any(|k|*k == group_name) {
            return Err("Err groupe name already exist.".to_string())
        }
        return Ok(Success);
    }
}
