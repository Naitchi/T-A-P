use super::super::pnj_behavs::pnj_behaviour;
use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use crate::utils::logger::{log, Level};
use serde_json::json;
use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
use uuid::Uuid;

impl WorldData {
    pub fn cmd_talk(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let entity_player = self
            .players_state
            .get(&command.username)
            .ok_or(ProtocolError::PlayerNotFound)?;
        if command.parameters.len() != 1 {
            return Err(ProtocolError::InvalidArguments);
        }
        let pnj_id = Uuid::parse_str(&command.parameters[0])
            .map_err(|_| ProtocolError::NpcNotFound)?;
        let Some(pnj_entity) = self.pnj_state.get_mut(&pnj_id) else {
            return Err(ProtocolError::NpcNotFound);
        };
        if pnj_entity.get_location_id() != entity_player.get_location_id() {
            return Err(ProtocolError::NpcNotFound);
        }
        let npc_name = pnj_entity.get_name();
        let dialogue = pnj_behaviour(pnj_entity, entity_player);
        log(
            Level::Info,
            "npc_talk",
            json!({
                "player": command.username,
                "npc": pnj_id,
                "npc_name": npc_name,
                "dialogue": dialogue,
            }),
        );
        Ok((CommandValue::TalkValue(npc_name, dialogue), None))
    }
}
