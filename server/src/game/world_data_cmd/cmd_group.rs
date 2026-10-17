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
        println!("{}", format!("{:?}", command.parameters));
        let result = match command.parameters[0].as_str() {
            "CREATE" => self.cmd_group_create(command),
            _ => Err("Error command unknown ".to_string())
        };
        match result {
            Ok(result) => Ok(result),
            Err(message) => Err(message)
        }

    }

    fn cmd_group_create(
        &mut self,
        command: &Command
    ) -> Result<CommandValue, String> {
        if command.parameters.len() != 2 {
            return Err("Invalid argument for command GROUP CREATE".to_string());
        }
        let mut lst_members = Vec::new();
        lst_members.push(command.username.clone());
        let group_name = command.parameters[1].clone();
        if self.lst_group.keys().any(|k|*k == group_name) {
            return Err("Err groupe name already exist.".to_string())
        }
        if let Some(player) = self.players_state.get_mut(&command.username) {
            println!("Groupe avant : {:?}", player.get_group());
            if let Some(group) = player.get_group().as_ref() {
                return Err(format!("Err player already in a group {}", group))
            }
            else {
                player.set_group(group_name.as_ref());
                println!("Groupe après : {:?}", player.get_group());
                self.lst_group.insert(group_name, lst_members);
            }
        }
        return Ok(Success);
    }
}
