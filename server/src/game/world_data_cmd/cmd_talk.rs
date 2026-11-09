use super::super::pnj_behavs::pnj_behaviour;
use super::super::struct_world_data::WorldData;
use crate::game::struct_world_config::SpawnConfig;
use crate::protocol::struct_commands::Command;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_talk(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let entity_player = self.players_state.get(&command.username).unwrap();
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let pnj_id: String = command.parameters[0].clone();
        let Some(pnj_entity) = self.pnj_state.get_mut(&pnj_id) else {
            return Err(ProtocolError::NpcNotFound);
        };
        let pnj_in_room: Vec<SpawnConfig> = self
            .world_config
            .world
            .locations
            .get(&entity_player.get_location_key())
            .unwrap()
            .spawns
            .clone();
        let mut in_room: bool = false;
        for pnj in pnj_in_room {
            if pnj.npc_type == pnj_id {
                in_room = true
            }
        }
        if !in_room {
            return Err(ProtocolError::NpcNotFound);
        }
        return Ok((
            CommandValue::TalkValue(
                pnj_entity.get_name(),
                pnj_behaviour(pnj_entity, entity_player),
            ),
            None,
        ));
    }
}
