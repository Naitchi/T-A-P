use crate::game::struct_world_data::WorldData;
use crate::protocol::struct_commands::Command;
use shared::protocol::{ChatMessage, CommandValue, ProtocolError, ServerEvent};

impl WorldData {
    pub fn cmd_chat(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        if command.parameters.len() != 2 {
            return Err(ProtocolError::InvalidArguments);
        }
        let result = match command.parameters[0].to_uppercase().as_str() {
            "GLOBAL" => self.cmd_chat_global(command),
            "ROOM" => self.cmd_chat_room(command),
            "GROUP" => self.cmd_chat_group(command),
            _ => return Err(ProtocolError::InvalidArguments),
        };
        match result {
            Ok(result) => Ok(result),
            Err(message) => Err(message),
        }
    }

    pub fn cmd_chat_group(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let scope = command.parameters[0].clone();
        let message = command.parameters[1].clone();
        let from = command.username.clone();

        let cmd_value = CommandValue::ChatValue;
        let mut events = Vec::new();
        let player = self
            .players_state
            .get(&from)
            .ok_or(ProtocolError::internal("Err player unknown\n"))?;
        let group_name = player.get_group().ok_or(ProtocolError::NotInGroup)?;
        let group = self
            .groups_state
            .get(&group_name)
            .ok_or(ProtocolError::NotInGroup)?;
        for name in group.members.clone() {
            println!("{}", name);
            let chat_msg = ChatMessage {
                from: from.clone(),
                to: name.clone(),
                scope: scope.to_uppercase().clone(),
                message: message.clone(),
            };
            let event = ServerEvent::Chat(chat_msg);
            events.push(event);
        }
        Ok((cmd_value, Some(events)))
    }

    pub fn cmd_chat_room(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let scope = command.parameters[0].clone();
        let message = command.parameters[1].clone();
        let from = command.username.clone();

        let cmd_value = CommandValue::ChatValue;
        let mut events = Vec::new();
        let player = self
            .players_state
            .get(&from)
            .ok_or(ProtocolError::internal("Err player unknown"))?;
        // let players_name = self.get_players_in(&player.get_location_id());
        let player_loc_id = player.get_location_id();
        let loc = self.get_location(&player_loc_id)?;
        let players_name = loc.players_name.clone();
        for name in players_name {
            let chat_msg = ChatMessage {
                from: from.clone(),
                to: name.clone(),
                scope: scope.clone(),
                message: message.clone(),
            };
            let event = ServerEvent::Chat(chat_msg);
            events.push(event);
        }
        Ok((cmd_value, Some(events)))
    }

    pub fn cmd_chat_global(
        &mut self,
        command: &mut Command,
    ) -> Result<(CommandValue, Option<Vec<ServerEvent>>), ProtocolError> {
        let scope = command.parameters[0].clone();
        let message = command.parameters[1].clone();
        let from = command.username.clone();

        let cmd_value = CommandValue::ChatValue;
        let mut events = Vec::new();
        let players_name: Vec<String> = self.players_state.keys().cloned().collect();
        for name in players_name {
            let chat_msg = ChatMessage {
                from: from.clone(),
                to: name.clone(),
                scope: scope.clone(),
                message: message.clone(),
            };
            let event = ServerEvent::Chat(chat_msg);
            events.push(event)
        }
        Ok((cmd_value, Some(events)))
    }
}
