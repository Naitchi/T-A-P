use super::super::struct_player::Entity;
use super::super::struct_world_data::WorldData;
use shared::protocol::{CommandValue, ServerEvent, Room};
use crate::{game::trait_view::View, protocol::struct_commands::Command};

impl WorldData {
    pub fn cmd_connect(&mut self, command: &mut Command) -> Result<(CommandValue, Option<Vec<ServerEvent>>) , String> {

        if command.parameters.len() != 1 {
            return Err("Error parameter for cmd CONNECT: missing arg\n".to_string());
        }
        if self.players_state.contains_key(&command.parameters[0]) {
            eprint!("{}", format!("{:?}", self.players_state));
            return Ok((CommandValue::GameError("ERR 201 NAME_IN_USE\n".to_string()), None))

        }
        println!("{:#?}", self.players_state.keys());
        // modif coord from self.world_config
        let spawn_coord: (f32, f32) = (1.0, 4.0);
        let spawn_name: String = self
            .world_config
            .world
            .locations
            .get("start")
            .unwrap()
            .name
            .clone();
        let player_name: String = command.parameters[0].clone();
        command.username = player_name.clone();
        let to_add: Entity = Entity::nouvelle(
            player_name,
            spawn_coord,
            true,
            100,
            spawn_name,
            "start".to_string(),
        );
        self.add_player(to_add);
        let evt_update_room = self.update_room("start")?;
        let mut events = Vec::new();
        events.push(evt_update_room);
        return Ok((CommandValue::ConnectValue, Some(events)));
    }
}
