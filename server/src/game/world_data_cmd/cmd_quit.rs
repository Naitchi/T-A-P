use super::super::struct_world_data::WorldData;
use crate::protocol::struct_commands::{Command, CommandType};
use shared::protocol::{CommandValue, PlayerMoveRoom, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_quit(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let player_entity = self.get_entity(&command.username)?;
        let room_id = player_entity.get_location_id();
        let mut events: Vec<ServerEvent> = Vec::new();
        let evt_leave_room = PlayerMoveRoom {
            player_name: command.username.clone(),
            from_room: player_entity.get_location_id(),
            to_room: None,
        };
        events.push(ServerEvent::RoomLeave(evt_leave_room));
        if player_entity.get_group().is_some() {
            let param = vec!["LEAVE".to_string()];
            let mut cmd_leave = Command {
                command_type: CommandType::Group,
                parameters: param,
                username: command.username.clone(),
            };
            let (_, evt_leave_grp) = self.cmd_group_leave(&mut cmd_leave)?;
            if let Some(evt_leave_grp) = evt_leave_grp {
                events.extend(evt_leave_grp);
            }
        }
        if self.players_state.contains_key(&command.username) {
            events.extend(self.remove_player(command.username.clone())?);
        }
        if let Ok(event) = self.update_room(&room_id) {
            events.push(event);
        }
        events.push(ServerEvent::ServerQuit);
        Ok((CommandValue::QuitValue, Some(events)))
    }
}
