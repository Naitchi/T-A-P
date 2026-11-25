use super::super::struct_player::Entity;
use super::super::struct_world_data::WorldData;
use crate::{game::struct_world_config::generate_uuid, protocol::struct_commands::Command};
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
        let (id_tmp, loc_tmp) = self.locations_state
        .iter()
        .find(|(_, loc)| loc.name == "entrance")
        .ok_or(ProtocolError::internal("Location start not found"))?;
        let id = id_tmp.clone();
        let loc = loc_tmp;
        let player_name: String = command.parameters[0].clone();
        let player_id = generate_uuid();
        let to_add: Entity = Entity::create(
            player_name.clone(),
            player_id,
            spawn_coord,
            true,
            loc.name.clone(),
            loc.id.copy(),
            false
        );

        self.add_player(to_add);
        let evt_update_room = self.update_room(id.as_ref())?;
        let mut events = Vec::new();
        events.push(evt_update_room);
        Ok((CommandValue::ConnectValue, Some(events)))
    }
}
