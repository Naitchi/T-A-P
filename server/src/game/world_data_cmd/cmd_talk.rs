// use super::super::pnj_behavs::pnj_behaviour;
// use super::super::struct_world_data::WorldData;
// use crate::protocol::struct_commands::Command;
// use shared::protocol::{CommandValue, ProtocolError, ServerEvent};
// use uuid::Uuid;

// impl WorldData {
//     pub fn cmd_talk(
//         &mut self,
//         command: &mut Command,
//     ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
//         let entity_player = self.players_state.get(&command.username).unwrap();
//         if command.parameters.len() != 1 {
//             return Err(ProtocolError::InvalidArguments);
//         }
//         let pnj_id = Uuid::parse_str(&command.parameters[0])
//             .map_err(|_| ProtocolError::NpcNotFound)?;
//         let Some(pnj_entity) = self.pnj_state.get_mut(&pnj_id) else {
//             return Err(ProtocolError::NpcNotFound);
//         };
//         if pnj_entity.get_location_id() != entity_player.get_location_id() {
//             return Err(ProtocolError::NpcNotFound);
//         }
//         Ok((
//             CommandValue::TalkValue(
//                 pnj_entity.get_name(),
//                 pnj_behaviour(pnj_entity, entity_player),
//             ),
//             None,
//         ))
//     }
// }
