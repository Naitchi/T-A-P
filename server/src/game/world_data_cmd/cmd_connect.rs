use super::super::struct_player::Entity;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::{
    characters_enum::Characters,
    protocol::{CommandValue, ProtocolError, ServerEvent},
};
use uuid::Uuid;
impl WorldData {
    pub fn cmd_connect(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() < 1 || command.parameters.len() > 2 {
            return Err(ProtocolError::InvalidArguments);
        }
        if self.players_state.contains_key(&command.parameters[0]) {
            eprint!("{}", format!("{:?}", self.players_state));
            return Err(ProtocolError::NameInUse);
        }
        let (id_tmp, loc_tmp) = self
            .world_config
            .world
            .locations
            .iter()
            .find(|(key, _)| *key == "start")
            .ok_or(ProtocolError::internal("Location start not found"))?;
        let id = loc_tmp.id;
        let character: Characters = match command.parameters.get(1) {
            Some(raw) => serde_json::from_str(raw).map_err(|_| ProtocolError::InvalidArguments)?,
            None => Characters::PnjBlueSkull,
        };
        let spawn_coord: (f32, f32) = (3.0, 5.0);
        let loc = loc_tmp;
        let player_name: String = command.parameters[0].clone();
        let to_add: Entity = Entity::create(
            player_name.clone(),
            spawn_coord,
            loc.name.clone(),
            loc.id.clone(),
            false,
            100,
            character,
        );

        self.respawn_dead_npcs(&id);
        self.add_player(to_add);
        let evt_update_room = self.update_room(id.as_ref())?;
        let mut events = Vec::new();
        events.push(evt_update_room);
        Ok((CommandValue::ConnectValue, Some(events)))
    }
}
