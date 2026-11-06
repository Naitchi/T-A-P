// use shared::protocol::{ProtocolError, CommandValue, ServerEvent};

// use crate::protocol::struct_commands::Command;
// use crate::game::struct_world_data::WorldData;


// impl WorldData {
//     pub fn cmd_check_coord (
//         &mut self,
//         command: &mut Command
//     ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
//         let player = self
//         .get_entity(&command.username)?;
//         let goal: (f32, f32) = serde_json::from_str(&command.parameters[0])
//         .map_err(|e| ProtocolError::internal(&e.to_string()))?;
//     }
// }