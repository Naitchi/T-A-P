use super::super::struct_player::Entity;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_connect(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        if self.players_state.contains_key(&command.parameters[0]) {
            eprint!("{}", format!("{:?}", self.players_state));
            return Err(ProtocolError::NameInUse);
        }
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
        let to_add: Entity = Entity::create(
            player_name.clone(),
            player_name,
            spawn_coord,
            true,
            100,
            spawn_name,
            "start".to_string(),
            false,
        );

        self.respawn_dead_npcs("start");
        self.add_player(to_add);
        let evt_update_room = self.update_room("start")?;
        let mut events = Vec::new();
        events.push(evt_update_room);
        Ok((CommandValue::ConnectValue, Some(events)))
    }
}
