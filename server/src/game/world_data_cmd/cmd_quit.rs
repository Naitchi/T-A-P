use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::{Command, CommandType};
use shared::protocol::{CommandValue, PlayerMoveRoom, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_quit(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let player_entity = self.get_entity(&command.username)?;
        let mut events: Vec<ServerEvent> = Vec::new();
        if !player_entity.get_group().is_none() {
            let param = vec!["LEAVE".to_string()];
            let evt_leave_room = PlayerMoveRoom {
                player_name: command.username.clone(),
                from_room: player_entity.get_location(),
                to_room: "None".to_string() // C'est moche
            };
            let se_leave_room = ServerEvent::RoomLeave(evt_leave_room);
            events.push(se_leave_room);
            let mut cmd_leave = Command {
                command_type: CommandType::Group,
                parameters: param,
                username: command.username.clone()
            };
            let (_, evt_leave_grp) = self.cmd_group_leave(&mut cmd_leave)?;
            if !evt_leave_grp.is_none() {
                for i in evt_leave_grp.unwrap() {
                    events.push(i)
                }
            }
            
        }
        if self.players_state.contains_key(&command.username) {
            self.remove_player(command.username.clone());
        }
        return Ok((CommandValue::QuitValue, Some(events)));
    }
}
